use oxc_allocator::{ArenaBox, ArenaVec};
use oxc_ast::{ast::*, builder::GetAstBuilder};
use oxc_ast_visit::VisitJs;
use oxc_ecmascript::BoundNames;
use oxc_span::{SPAN, Span};
use oxc_str::Ident;
use oxc_syntax::{
    node::NodeId,
    scope::ScopeId,
    symbol::{SymbolFlags, SymbolId},
};
use rustc_hash::FxHashMap;

use crate::traverse_context::redeclared_symbols;

pub struct KeepVar<'a> {
    vars: Vec<(Ident<'a>, Span, SymbolId)>,
    single_declaration_id: Option<NodeId>,
    /// Plain function declarations visited in the removed subtree, along with their
    /// own scope, whose parent is the scope that declares them.
    ///
    /// In sloppy-mode JavaScript, Annex B.3.2 / B.3.3 / B.3.4 hoists a `var`
    /// binding for these declarations into the enclosing var scope unless
    /// another declaration of the name blocks the hoist.
    functions: Vec<(Ident<'a>, Span, SymbolId, ScopeId)>,
}

impl<'a> VisitJs<'a> for KeepVar<'a> {
    fn visit_statement(&mut self, it: &Statement<'a>) {
        // Only visit blocks where vars could be hoisted
        match it {
            Statement::BlockStatement(it) => self.visit_block_statement(it),
            Statement::DoWhileStatement(it) => self.visit_do_while_statement(it),
            Statement::ForInStatement(it) => self.visit_for_in_statement(it),
            Statement::ForOfStatement(it) => self.visit_for_of_statement(it),
            Statement::ForStatement(it) => self.visit_for_statement(it),
            Statement::IfStatement(it) => self.visit_if_statement(it),
            Statement::LabeledStatement(it) => self.visit_labeled_statement(it),
            Statement::SwitchStatement(it) => self.visit_switch_statement(it),
            Statement::TryStatement(it) => self.visit_try_statement(it),
            Statement::WhileStatement(it) => self.visit_while_statement(it),
            Statement::WithStatement(it) => self.visit_with_statement(it),
            Statement::VariableDeclaration(decl) => self.visit_variable_declaration(decl),
            Statement::FunctionDeclaration(decl) => self.collect_function_declaration(decl),
            _ => {}
        }
    }

    /// A `var` in an expression belongs to a function in it.
    fn visit_expression(&mut self, _: &Expression<'a>) {}

    fn visit_variable_declaration(&mut self, it: &VariableDeclaration<'a>) {
        if it.kind.is_var() {
            self.single_declaration_id = self.vars.is_empty().then(|| it.node_id());
            it.bound_names(&mut |ident| {
                self.vars.push((ident.name, ident.span, ident.symbol_id()));
            });
        }
    }
}

impl<'a> KeepVar<'a> {
    pub fn new() -> Self {
        Self { vars: std::vec![], single_declaration_id: None, functions: std::vec![] }
    }

    fn collect_function_declaration(&mut self, it: &Function<'a>) {
        // Annex B hoisting only applies to plain (non-async, non-generator) function declarations.
        if !it.r#async
            && !it.generator
            && let Some(id) = &it.id
        {
            self.functions.push((id.name, id.span, id.symbol_id(), it.scope_id()));
        }
    }

    /// Forget the functions, whose names then lose their Annex B `var`.
    pub fn ignore_functions(&mut self) {
        self.functions.clear();
    }

    /// Declare the collected `var`s in the current scope.
    pub fn get_variable_declaration(
        self,
        ctx: &mut crate::TraverseCtx<'a>,
    ) -> Option<ArenaBox<'a, VariableDeclaration<'a>>> {
        let scope_id = ctx.current_scope_id();
        self.get_variable_declaration_in(scope_id, ctx)
    }

    /// Declare the collected `var`s in `scope_id`, where the declaration will be placed.
    fn get_variable_declaration_in(
        mut self,
        scope_id: ScopeId,
        ctx: &mut crate::TraverseCtx<'a>,
    ) -> Option<ArenaBox<'a, VariableDeclaration<'a>>> {
        if !self.functions.is_empty()
            && !ctx.state.source_type().is_typescript()
            && !ctx.scoping().scope_flags(scope_id).is_strict_mode()
        {
            let scoping = ctx.scoping();
            let var_scope_id =
                scoping.scope_ancestors(scope_id).find(|&id| scoping.scope_flags(id).is_var());

            let functions = std::mem::take(&mut self.functions);
            for &(name, span, symbol_id, func_scope_id) in &functions {
                if self.vars.iter().any(|(existing_name, _, _)| *existing_name == name) {
                    continue;
                }
                if Self::is_hoist_blocked(name, func_scope_id, &functions, ctx) {
                    continue;
                }
                let resolved_symbol_id = var_scope_id
                    .and_then(|var_scope| ctx.scoping().get_binding(var_scope, name))
                    .unwrap_or(symbol_id);
                self.single_declaration_id = None;
                self.vars.push((name, span, resolved_symbol_id));
            }
        }

        if self.vars.is_empty() {
            return None;
        }

        for (name, span, symbol_id) in &mut self.vars {
            let declared_symbol = Self::declared_symbol(*name, *span, *symbol_id, scope_id, ctx);
            if declared_symbol != *symbol_id {
                // Identity drops skip the drop walk. Retire the old declaration if
                // rebinding replaces it; callers can also discard a canonical regeneration.
                let declaration = (*symbol_id, *span);
                ctx.state.pass_changes.removed_declarations.insert(declaration);
                ctx.state.pass_changes.reemitted_declarations.insert(declaration);
                *symbol_id = declared_symbol;
            }
            // Tell the pass flush these declarations may still be live.
            for symbol_id in redeclared_symbols(*symbol_id, ctx.scoping.scoping(), false) {
                ctx.state.pass_changes.reemitted_declarations.insert((symbol_id, *span));
            }
        }

        let builder = ctx.builder();

        let kind = VariableDeclarationKind::Var;
        let decls = ArenaVec::from_iter_in(
            self.vars.into_iter().map(|(name, span, symbol_id)| {
                let id = BindingPattern::new_binding_identifier_with_symbol_id(
                    span, name, symbol_id, builder,
                );
                VariableDeclarator::new(span, id, None, None, false, builder)
            }),
            builder,
        );

        let declaration = VariableDeclaration::boxed(SPAN, kind, decls, false, builder);
        if let Some(id) = self.single_declaration_id {
            declaration.set_node_id(id);
        }
        Some(declaration)
    }

    /// Whether the removed function with `func_scope_id` gets no `var`: Annex B does not hoist it past
    /// another declaration of `name`, or a `var` could conflict with one.
    fn is_hoist_blocked(
        name: Ident<'a>,
        func_scope_id: ScopeId,
        removed: &[(Ident<'a>, Span, SymbolId, ScopeId)],
        ctx: &mut crate::TraverseCtx<'a>,
    ) -> bool {
        // Another function of the name either blocks the hoist, hoists the name itself or could
        // not share a block with the `var`.
        if Self::has_other_function(name, func_scope_id, removed, ctx) {
            return true;
        }
        let scoping = ctx.scoping();
        for ancestor in scoping.scope_ancestors(func_scope_id).skip(1) {
            if ctx.state.removed_lexicals.contains(&(ancestor, name)) {
                return true;
            }
            let binding = scoping.get_binding(ancestor, name);
            let flags = binding.map_or(SymbolFlags::empty(), |id| scoping.symbol_flags(id));
            if flags.intersects(SymbolFlags::BlockScopedVariable | SymbolFlags::Class) {
                return true;
            }
            // Assignments in a `catch (e)` block write to the parameter. They could be merged
            // into the `var`, which is not linked to it.
            if flags.is_catch_variable() && binding.is_some_and(|id| scoping.symbol_is_mutated(id))
            {
                return true;
            }
            let scope_flags = scoping.scope_flags(ancestor);
            if scope_flags.is_var() {
                // A parameter, another `var` or the implicit `arguments` already declares the
                // name. With parameter expressions, a `var` would even be a separate binding.
                // Direct `eval` could declare it too.
                return flags.contains(SymbolFlags::FunctionScopedVariable)
                    || scope_flags.contains_direct_eval()
                    || (name == "arguments"
                        && scope_flags.is_function()
                        && !scope_flags.is_arrow());
            }
        }
        false
    }

    /// Whether the function around `func_scope_id` had another function called `name` in any of
    /// its blocks when the run started, besides the plain ones in `removed`.
    fn has_other_function(
        name: Ident<'a>,
        func_scope_id: ScopeId,
        removed: &[(Ident<'a>, Span, SymbolId, ScopeId)],
        ctx: &mut crate::TraverseCtx<'a>,
    ) -> bool {
        let scoping = ctx.scoping.scoping();
        let var_scope = |scope_id: ScopeId| {
            scoping.scope_ancestors(scope_id).find(|&id| scoping.scope_flags(id).is_var())
        };
        let functions = ctx.state.functions_by_var_scope.get_or_insert_with(|| {
            let mut functions = FxHashMap::<ScopeId, Vec<SymbolId>>::default();
            for id in scoping.symbol_ids().filter(|&id| scoping.symbol_flags(id).is_function()) {
                if let Some(scope_id) = var_scope(scoping.symbol_scope_id(id)) {
                    functions.entry(scope_id).or_default().push(id);
                }
            }
            functions
        });
        scoping.scope_parent_id(func_scope_id).and_then(var_scope).is_some_and(|scope_id| {
            functions.get(&scope_id).is_some_and(|functions| {
                functions.iter().any(|&id| {
                    // Functions in the same block share a symbol, so one of them can be live.
                    scoping.symbol_name(id) == name
                        && (!scoping.symbol_redeclarations(id).is_empty()
                            || !removed.iter().any(|&(_, _, removed_id, _)| removed_id == id))
                })
            })
        })
    }

    /// The symbol for a regenerated `var` identifier placed in `scope_id`: the binding semantic
    /// analysis would give it there, so the output minifies to a fixed point. A `var` that
    /// redeclared a catch parameter now redeclares whichever catch parameter it resolves to,
    /// or else only declares the enclosing var binding. An unreferenced catch parameter can
    /// be removed later, so it is not linked.
    fn declared_symbol(
        name: Ident<'a>,
        span: Span,
        symbol_id: SymbolId,
        scope_id: ScopeId,
        ctx: &mut crate::TraverseCtx<'a>,
    ) -> SymbolId {
        let scoping = ctx.scoping();
        let Some(var_binding) = scoping.catch_var_binding(symbol_id) else { return symbol_id };
        match scoping.find_binding(scope_id, name) {
            Some(catch)
                if scoping.symbol_flags(catch).is_catch_variable()
                    && !scoping.symbol_is_unused(catch) =>
            {
                // The regenerated `var` redeclares the surviving catch parameter, which links
                // that catch to `var_binding` (see `Scoping::catch_var_binding`).
                if scoping.catch_var_binding(catch).is_none() {
                    ctx.add_var_redeclaration(catch, span);
                }
                debug_assert_eq!(ctx.scoping().catch_var_binding(catch), Some(var_binding));
                catch
            }
            _ => var_binding,
        }
    }

    pub fn get_variable_declaration_statement(
        self,
        ctx: &mut crate::TraverseCtx<'a>,
    ) -> Option<Statement<'a>> {
        self.get_variable_declaration(ctx).map(Statement::VariableDeclaration)
    }

    /// Like [`Self::get_variable_declaration_statement`], for a declaration placed in
    /// `scope_id` instead of the current scope (e.g. inside a catch body).
    pub fn get_variable_declaration_statement_in(
        self,
        scope_id: ScopeId,
        ctx: &mut crate::TraverseCtx<'a>,
    ) -> Option<Statement<'a>> {
        self.get_variable_declaration_in(scope_id, ctx).map(Statement::VariableDeclaration)
    }
}
