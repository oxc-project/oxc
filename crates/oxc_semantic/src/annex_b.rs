//! Annex B.3.2 var bindings of function declarations in blocks.
//!
//! In sloppy mode, a plain function declaration in a block may also create a `var` binding in the
//! enclosing function or script (its var scope). It does not if replacing the declaration with
//! `var name` would be an early error. The block binding and the outer binding remain distinct.
//!
//! Whether the var binding is prevented depends on every declaration in the var scope, including
//! later ones, so the decision is deferred until the var scope has been bound. Until then, the
//! function is bound in its block. References are resolved after that, so they see the final
//! placement.
//!
//! <https://tc39.es/ecma262/#sec-block-level-function-declarations-web-legacy-compatibility-semantics>

use oxc_ast::ast::FormalParameters;
use oxc_ecmascript::BoundNames;
use oxc_str::Ident;
use oxc_syntax::{
    scope::ScopeId,
    symbol::{SymbolFlags, SymbolId},
};
use rustc_hash::FxHashSet;

use crate::{Scoping, SemanticBuilder};

/// A function declaration in a block that may get a var binding.
pub struct AnnexBFunction<'a> {
    name: Ident<'a>,
    var_scope_id: ScopeId,
    block_scope_id: ScopeId,
    symbol_id: SymbolId,
}

impl<'a> SemanticBuilder<'a> {
    /// Must be called after binding a sloppy-mode plain function declaration in a block.
    pub(crate) fn declare_annex_b_function(&mut self, symbol_id: SymbolId, name: Ident<'a>) {
        // Only if the declaration created the symbol, rather than redeclaring another declaration.
        if self.scoping.symbol_declaration(symbol_id) != self.node_store.current_node_id {
            return;
        }
        let block_scope_id = self.current_scope_id;
        let var_scope_id = self
            .scoping
            .scope_ancestors(block_scope_id)
            .find(|&scope_id| self.scoping.scope_flags(scope_id).is_var())
            .expect("the root scope is a var scope");
        self.annex_b_functions.push(AnnexBFunction {
            name,
            var_scope_id,
            block_scope_id,
            symbol_id,
        });
    }

    /// Whether leaving the current scope finishes binding a var scope with Annex B functions.
    #[inline]
    pub(crate) fn has_annex_b_functions_in_current_scope(&self) -> bool {
        self.annex_b_functions.last().is_some_and(|f| f.var_scope_id == self.current_scope_id)
    }

    /// Resolve outer bindings before resolving references in the completed var scope.
    #[cold]
    pub(crate) fn bind_annex_b_functions(&mut self, parameters: Option<&FormalParameters<'a>>) {
        let var_scope_id = self.current_scope_id;
        let mut parameter_symbols = FxHashSet::default();
        if let Some(parameters) = parameters {
            parameters.bound_names(&mut |id| {
                parameter_symbols.insert(id.symbol_id());
            });
        }
        // Functions of nested var scopes were removed when leaving those, so the functions of this
        // var scope are at the end, in source order.
        let start = self
            .annex_b_functions
            .iter()
            .rposition(|f| f.var_scope_id != var_scope_id)
            .map_or(0, |i| i + 1);
        let functions = &self.annex_b_functions[start..];
        for function in functions {
            let symbol = function.symbol_id;
            if self.scoping.symbol_scope_id(symbol) != function.block_scope_id {
                continue;
            }
            self.scoping.bind_annex_b_function(function.name, symbol, var_scope_id, |binding| {
                parameter_symbols.contains(&binding)
            });
        }
        self.annex_b_functions.truncate(start);
    }
}

impl Scoping {
    pub fn bind_annex_b_function(
        &mut self,
        name: Ident<'_>,
        symbol: SymbolId,
        var_scope_id: ScopeId,
        is_parameter: impl FnOnce(SymbolId) -> bool,
    ) {
        let block_scope_id = self.symbol_scope_id(symbol);
        if block_scope_id == var_scope_id
            || self.scope_flags(block_scope_id).is_strict_mode()
            || self.annex_b_block_functions().contains_key(&symbol)
        {
            return;
        }
        let existing = annex_b_related_binding(self, name, block_scope_id, var_scope_id);
        if existing.is_none()
            && name == "arguments"
            && self.scope_flags(var_scope_id).is_function()
            && !self.scope_flags(var_scope_id).is_arrow()
        {
            return;
        }
        let binding = existing.unwrap_or_else(|| {
            self.create_symbol_with_binding(
                self.symbol_span(symbol),
                name,
                SymbolFlags::FunctionScopedVariable,
                var_scope_id,
                var_scope_id,
                self.symbol_declaration(symbol),
            )
        });
        let writes = self.symbol_scope_id(binding) == var_scope_id
            && self
                .symbol_flags(binding)
                .intersects(SymbolFlags::FunctionScopedVariable | SymbolFlags::Function)
            && !is_parameter(binding);
        if writes {
            self.no_side_effects.remove(&binding);
        }
        self.add_annex_b_block_function(symbol, binding, writes, existing.is_none());
    }
}

fn annex_b_related_binding(
    scoping: &Scoping,
    name: Ident<'_>,
    block_scope_id: ScopeId,
    var_scope_id: ScopeId,
) -> Option<SymbolId> {
    for scope_id in scoping.scope_ancestors(block_scope_id).skip(1) {
        let binding = scoping.get_binding(scope_id, name);
        if scope_id == var_scope_id {
            return binding.filter(|&symbol| {
                !scoping.symbol_flags(symbol).contains(SymbolFlags::FunctionExpression)
            });
        }
        let Some(symbol_id) = binding else { continue };
        let is_simple_catch_parameter = scoping
            .symbol_flags(symbol_id)
            .contains(SymbolFlags::CatchVariable | SymbolFlags::FunctionScopedVariable);
        if !is_simple_catch_parameter {
            return Some(symbol_id);
        }
    }
    unreachable!("the var scope is an ancestor of the block scope")
}
