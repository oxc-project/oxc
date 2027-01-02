//! Pruning of the `Scoping` that a completed run hands back to its caller.
//!
//! The fixed-point loop never reads the scope a symbol is bound in once its declaration is gone,
//! nor the list of unresolved references, so the pass flush leaves both stale. A caller that keeps
//! the `Scoping` does read them: a stale binding looks like a live name.
//!
//! The same goes for where code is. Unwrapping a block, dropping a class around its computed keys or
//! inlining a variable moves code to another scope, but leaves the parent and the strictness of the
//! inner scopes, and the scope of each reference, as they were.

use std::cell::Cell;

use oxc_allocator::{Allocator, ArenaVec, BitSet, GetAllocator};
use oxc_ast::ast::*;
use oxc_ast_visit::{
    Visit,
    walk::{
        walk_catch_parameter, walk_function, walk_member_expression, walk_simple_assignment_target,
        walk_unary_expression,
    },
};
use oxc_semantic::Scoping;
use oxc_str::Ident;
use oxc_syntax::{
    reference::{ReferenceFlags, ReferenceId},
    scope::{ScopeFlags, ScopeId},
    symbol::{SymbolFlags, SymbolId},
};

use super::{TraverseCtx, dropped_subtree_collector::catch_parameter_symbol};
use crate::state::MinifierState;

impl<'a> TraverseCtx<'a, MinifierState<'a>> {
    /// Remove the bindings and unresolved references that are no longer in `program`, correct the
    /// position of what moved to another scope, and add what a removal exposed.
    pub(crate) fn prune_scoping(&mut self, program: &Program<'a>) {
        if !self.state.scoping_needs_prune() {
            #[cfg(debug_assertions)]
            LiveNames::collect(program, self.scoping(), self.allocator()).assert_all_live();
            return;
        }
        let LiveNames {
            symbols,
            references,
            moved_scopes,
            moved_references,
            shadowed_functions,
            changed_member_writes,
            unbound_symbols,
            ..
        } = LiveNames::collect(program, self.scoping(), self.allocator());
        let scoping = self.scoping.scoping_mut();
        scoping.retain_bindings(|symbol_id| symbols.has_bit(symbol_id.index()));
        scoping.retain_root_unresolved_references(|reference_id| {
            references.has_bit(reference_id.index())
        });

        for (scope_id, position) in moved_scopes {
            scoping.set_scope_parent_id(scope_id, position.parent_id);
            scoping.scope_flags_mut(scope_id).set(ScopeFlags::StrictMode, position.is_strict_mode);
        }
        for (reference_id, scope_id) in moved_references {
            scoping.get_reference_mut(reference_id).set_scope_id(scope_id);
        }

        for (reference_id, is_member_write) in changed_member_writes {
            scoping
                .get_reference_mut(reference_id)
                .flags_mut()
                .set(ReferenceFlags::MemberWriteTarget, is_member_write);
        }

        // The removed declaration may be the one that kept a function name out of its scope.
        // This reads scope parents, so it has to come after they are corrected.
        for (name, symbol_id) in shadowed_functions {
            let scope_id = scoping.symbol_scope_id(symbol_id);
            let var_scope_id =
                scoping.scope_ancestors(scope_id).find(|&id| scoping.scope_flags(id).is_var());
            let Some(var_scope_id) = var_scope_id else { continue };
            if scoping.scope_has_binding(var_scope_id, name) {
                continue;
            }
            if var_scope_id == scope_id {
                scoping.add_binding(scope_id, name, symbol_id);
            } else {
                // The Annex B hoisting that `Function::bind` in `oxc_semantic` does.
                scoping.move_binding_by_symbol_id(scope_id, var_scope_id, symbol_id);
            }
        }

        // This looks names up, so it has to come after every binding is in place.
        for symbol_id in unbound_symbols {
            rebind_references(scoping, symbol_id);
        }
    }
}

/// Resolve the references to `symbol_id`, whose declaration is gone, to what their name means now.
///
/// `() => v` in `h(() => v); return; let v` stays when the unreachable `let` is removed.
fn rebind_references(scoping: &mut Scoping, symbol_id: SymbolId) {
    let name = scoping.symbol_name(symbol_id).to_owned();
    let name = Ident::from(name.as_str());
    for reference_id in scoping.get_resolved_reference_ids(symbol_id).to_vec() {
        scoping.delete_resolved_reference(symbol_id, reference_id);
        let scope_id = scoping.get_reference(reference_id).scope_id();
        if let Some(outer_symbol_id) = find_value_binding(scoping, scope_id, name) {
            scoping.get_reference_mut(reference_id).set_symbol_id(outer_symbol_id);
            scoping.add_resolved_reference(outer_symbol_id, reference_id);
        } else {
            scoping.get_reference_mut(reference_id).clear_symbol_id();
            scoping.add_root_unresolved_reference(name, reference_id);
        }
    }
}

/// [`Scoping::find_binding`], but `arguments` does not resolve past the function that provides it.
fn find_value_binding(scoping: &Scoping, scope_id: ScopeId, name: Ident<'_>) -> Option<SymbolId> {
    if name != "arguments" {
        return scoping.find_binding(scope_id, name);
    }
    for scope_id in scoping.scope_ancestors(scope_id) {
        let scope_flags = scoping.scope_flags(scope_id);
        if let Some(symbol_id) = scoping.get_binding(scope_id, name)
            // The name of a function expression is outside of its `arguments`.
            && !scoping.symbol_flags(symbol_id).contains(SymbolFlags::FunctionExpression)
        {
            return Some(symbol_id);
        }
        if scope_flags.is_function() && !scope_flags.is_arrow() {
            return None;
        }
    }
    None
}

/// Where a scope is in the final program.
#[derive(Clone, Copy)]
struct ScopePosition {
    parent_id: Option<ScopeId>,
    is_strict_mode: bool,
}

/// The symbols and references that are still in the program, and the scopes they are in.
struct LiveNames<'a, 's> {
    scoping: &'s Scoping,
    is_typescript: bool,
    symbols: BitSet<'a>,
    references: BitSet<'a>,
    /// The scopes around the current node, innermost last, and whether each is in strict mode.
    scope_stack: Vec<(ScopeId, bool)>,
    /// Scopes whose parent or strictness in `scoping` is not the one in the program.
    moved_scopes: Vec<(ScopeId, ScopePosition)>,
    /// References whose scope in `scoping` is not the one in the program.
    moved_references: Vec<(ReferenceId, ScopeId)>,
    catch_parameter: Option<SymbolId>,
    /// Functions whose name another declaration keeps out of the scope it would be bound in: the
    /// name of a function expression (`(function f() { let f })`), or a function in a block of
    /// sloppy mode code (`var f; { function f() {} }`).
    shadowed_functions: Vec<(Ident<'a>, SymbolId)>,
    /// Whether the next identifier is the one that semantic analysis marks as the object of a
    /// member write. `SemanticBuilder` keeps the same state in `current_reference_flags`.
    in_member_write: bool,
    /// References whose `ReferenceFlags::MemberWriteTarget` is not up to date, and whether they
    /// should have it. Semantic analysis marks only the first operand in `(false ? a : b).c = 1`,
    /// which becomes `b.c = 1`.
    changed_member_writes: Vec<(ReferenceId, bool)>,
    /// Symbols that references still resolve to, but whose declaration is gone.
    unbound_symbols: Vec<SymbolId>,
}

impl<'a, 's> LiveNames<'a, 's> {
    fn collect(program: &Program<'a>, scoping: &'s Scoping, allocator: &'a Allocator) -> Self {
        let mut live = Self {
            scoping,
            is_typescript: program.source_type.is_typescript(),
            symbols: BitSet::new_in(scoping.symbols_len(), allocator),
            references: BitSet::new_in(scoping.references_len(), allocator),
            scope_stack: Vec::new(),
            moved_scopes: Vec::new(),
            moved_references: Vec::new(),
            catch_parameter: None,
            shadowed_functions: Vec::new(),
            in_member_write: false,
            changed_member_writes: Vec::new(),
            unbound_symbols: Vec::new(),
        };
        live.visit_program(program);
        for symbol_id in scoping.symbol_ids() {
            // The name of an enum member is not a `BindingIdentifier`.
            if scoping.symbol_flags(symbol_id).is_enum_member() {
                live.symbols.set_bit(symbol_id.index());
            } else if !live.symbols.has_bit(symbol_id.index())
                && !scoping.symbol_is_unused(symbol_id)
            {
                live.unbound_symbols.push(symbol_id);
            }
        }
        live
    }

    fn is_strict_mode(&self) -> bool {
        self.scope_stack.last().is_some_and(|&(_, is_strict_mode)| is_strict_mode)
    }

    /// Semantic analysis puts parameter decorators in the scope of the class, not of the function.
    fn visit_parameter_decorators(&mut self, decorators: &ArenaVec<'a, Decorator<'a>>) {
        if !decorators.is_empty() {
            let function_scope = self.scope_stack.pop();
            self.visit_decorators(decorators);
            self.scope_stack.extend(function_scope);
        }
    }

    #[cfg(debug_assertions)]
    fn assert_all_live(&self) {
        assert!(
            self.moved_scopes.is_empty() && self.moved_references.is_empty(),
            "code moved to another scope, but the run did not record it"
        );
        assert!(
            self.changed_member_writes.is_empty() && self.unbound_symbols.is_empty(),
            "a reference is stale, but the run did not record it"
        );
        for (_, bindings) in self.scoping.iter_bindings() {
            for (name, symbol_id) in bindings {
                assert!(
                    self.symbols.has_bit(symbol_id.index()),
                    "the declaration of `{name}` is gone, but the run did not record it"
                );
            }
        }
        for (name, reference_ids) in self.scoping.root_unresolved_references() {
            assert!(
                reference_ids.iter().all(|id| self.references.has_bit(id.index())),
                "a reference to `{name}` is gone, but the run did not record it"
            );
        }
    }
}

impl<'a> Visit<'a> for LiveNames<'a, '_> {
    fn enter_scope(&mut self, flags: ScopeFlags, scope_id: &Cell<Option<ScopeId>>) {
        let scope_id = scope_id.get().unwrap();
        let parent_id = self.scope_stack.last().map(|&(parent_id, _)| parent_id);
        // `flags` includes `StrictMode` for classes and `"use strict"` directives.
        let is_strict_mode = self.is_strict_mode() || flags.is_strict_mode();
        if self.scoping.scope_parent_id(scope_id) != parent_id
            || self.scoping.scope_flags(scope_id).is_strict_mode() != is_strict_mode
        {
            self.moved_scopes.push((scope_id, ScopePosition { parent_id, is_strict_mode }));
        }
        self.scope_stack.push((scope_id, is_strict_mode));
    }

    fn leave_scope(&mut self) {
        self.scope_stack.pop();
    }

    fn visit_function(&mut self, it: &Function<'a>, flags: ScopeFlags) {
        if let Some(id) = &it.id {
            let symbol_id = id.symbol_id();
            let scope_id = self.scoping.symbol_scope_id(symbol_id);
            let is_shadowed = if it.is_expression() {
                self.scoping.get_binding(scope_id, id.name) != Some(symbol_id)
            } else {
                !self.scoping.scope_flags(scope_id).is_var()
                    && !self.is_strict_mode()
                    && !it.r#async
                    && !it.generator
                    && !self.is_typescript
            };
            if is_shadowed {
                self.shadowed_functions.push((id.name, symbol_id));
            }
        }
        walk_function(self, it, flags);
    }

    fn visit_formal_parameter(&mut self, it: &FormalParameter<'a>) {
        self.visit_parameter_decorators(&it.decorators);
        self.visit_binding_pattern(&it.pattern);
        if let Some(type_annotation) = &it.type_annotation {
            self.visit_ts_type_annotation(type_annotation);
        }
        if let Some(initializer) = &it.initializer {
            self.visit_expression(initializer);
        }
    }

    fn visit_formal_parameter_rest(&mut self, it: &FormalParameterRest<'a>) {
        self.visit_parameter_decorators(&it.decorators);
        self.visit_binding_rest_element(&it.rest);
        if let Some(type_annotation) = &it.type_annotation {
            self.visit_ts_type_annotation(type_annotation);
        }
    }

    fn visit_binding_identifier(&mut self, it: &BindingIdentifier<'a>) {
        let symbol_id = it.symbol_id();
        self.symbols.set_bit(symbol_id.index());
        // `catch (a) { var a }` also declares the enclosing `var` binding.
        if self.catch_parameter != Some(symbol_id)
            && let Some(var_symbol_id) = self.scoping.catch_var_binding(symbol_id)
        {
            self.symbols.set_bit(var_symbol_id.index());
        }
    }

    fn visit_identifier_reference(&mut self, it: &IdentifierReference<'a>) {
        let is_member_write = std::mem::take(&mut self.in_member_write);
        if let Some(reference_id) = it.reference_id.get() {
            self.references.set_bit(reference_id.index());
            let reference = self.scoping.get_reference(reference_id);
            if let Some(&(scope_id, _)) = self.scope_stack.last()
                && reference.scope_id() != scope_id
            {
                self.moved_references.push((reference_id, scope_id));
            }
            if reference.flags().is_member_write_target() != is_member_write {
                self.changed_member_writes.push((reference_id, is_member_write));
            }
        }
    }

    fn visit_simple_assignment_target(&mut self, it: &SimpleAssignmentTarget<'a>) {
        self.in_member_write = it.is_member_expression()
            || it.get_expression().is_some_and(|expr| expr.get_member_expr().is_some());
        walk_simple_assignment_target(self, it);
    }

    fn visit_member_expression(&mut self, it: &MemberExpression<'a>) {
        walk_member_expression(self, it);
        self.in_member_write = false;
    }

    fn visit_computed_member_expression(&mut self, it: &ComputedMemberExpression<'a>) {
        self.visit_expression(&it.object);
        self.in_member_write = false;
        self.visit_expression(&it.expression);
    }

    fn visit_conditional_expression(&mut self, it: &ConditionalExpression<'a>) {
        let in_member_write = std::mem::take(&mut self.in_member_write);
        self.visit_expression(&it.test);
        self.in_member_write = in_member_write;
        self.visit_expression(&it.consequent);
        self.visit_expression(&it.alternate);
    }

    fn visit_unary_expression(&mut self, it: &UnaryExpression<'a>) {
        if it.operator == UnaryOperator::Delete && it.argument.get_member_expr().is_some() {
            self.in_member_write = true;
        }
        walk_unary_expression(self, it);
    }

    fn visit_catch_parameter(&mut self, it: &CatchParameter<'a>) {
        let previous = std::mem::replace(&mut self.catch_parameter, catch_parameter_symbol(it));
        walk_catch_parameter(self, it);
        self.catch_parameter = previous;
    }
}
