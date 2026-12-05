use oxc_allocator::{ArenaBox, ArenaVec};
use oxc_ast::{ast::*, builder::GetAstBuilder};
use oxc_ast_visit::{VisitJs, walk_js};
use oxc_ecmascript::BoundNames;
use oxc_span::{SPAN, Span};
use oxc_str::Ident;
use oxc_syntax::{
    node::NodeId,
    scope::ScopeId,
    symbol::{SymbolFlags, SymbolId},
};

use crate::traverse_context::redeclared_symbols;

pub struct KeepVar<'a> {
    vars: Vec<(Ident<'a>, Span, Option<SymbolId>)>,
    /// Plain function declarations visited in the removed subtree, along with the
    /// innermost lexical scope entered while walking to them.
    ///
    /// In sloppy-mode JavaScript, Annex B.3.2 / B.3.3 / B.3.4 hoists a `var`
    /// binding for these declarations into the enclosing var scope unless a
    /// lexical declaration blocks the hoist.
    functions: Vec<(Ident<'a>, Span, Option<SymbolId>, Option<ScopeId>)>,
    current_scope_id: Option<ScopeId>,
}

impl<'a> VisitJs<'a> for KeepVar<'a> {
    fn visit_statement(&mut self, it: &Statement<'a>) {
        // Only visit blocks where vars could be hoisted
        match it {
            Statement::BlockStatement(it) => self.visit_block_statement(it),
            Statement::BreakStatement(it) => self.visit_break_statement(it),
            Statement::ContinueStatement(it) => self.visit_continue_statement(it),
            // Statement::DebuggerStatement(it) => self.visit_debugger_statement(it),
            Statement::DoWhileStatement(it) => self.visit_do_while_statement(it),
            // Statement::EmptyStatement(it) => self.visit_empty_statement(it),
            // Statement::ExpressionStatement(it) => self.visit_expression_statement(it),
            Statement::ForInStatement(it) => self.visit_for_in_statement(it),
            Statement::ForOfStatement(it) => self.visit_for_of_statement(it),
            Statement::ForStatement(it) => self.visit_for_statement(it),
            Statement::IfStatement(it) => self.visit_if_statement(it),
            Statement::LabeledStatement(it) => self.visit_labeled_statement(it),
            // Statement::ReturnStatement(it) => self.visit_return_statement(it),
            Statement::SwitchStatement(it) => self.visit_switch_statement(it),
            // Statement::ThrowStatement(it) => self.visit_throw_statement(it),
            Statement::TryStatement(it) => self.visit_try_statement(it),
            Statement::WhileStatement(it) => self.visit_while_statement(it),
            Statement::WithStatement(it) => self.visit_with_statement(it),
            // match_declaration!(Statement) => visitor.visit_declaration(it.to_declaration()),
            // match_module_declaration!(Statement) => {
            // visitor.visit_module_declaration(it.to_module_declaration())
            // }
            Statement::VariableDeclaration(decl) => self.visit_variable_declaration(decl),
            Statement::FunctionDeclaration(decl) => self.collect_function_declaration(decl),
            _ => {}
        }
    }

    fn visit_block_statement(&mut self, it: &BlockStatement<'a>) {
        let prev = self.current_scope_id;
        if let Some(scope_id) = it.scope_id.get() {
            self.current_scope_id = Some(scope_id);
        }
        walk_js::walk_block_statement(self, it);
        self.current_scope_id = prev;
    }

    fn visit_for_statement(&mut self, it: &ForStatement<'a>) {
        let prev = self.current_scope_id;
        if let Some(scope_id) = it.scope_id.get() {
            self.current_scope_id = Some(scope_id);
        }
        walk_js::walk_for_statement(self, it);
        self.current_scope_id = prev;
    }

    fn visit_for_in_statement(&mut self, it: &ForInStatement<'a>) {
        let prev = self.current_scope_id;
        if let Some(scope_id) = it.scope_id.get() {
            self.current_scope_id = Some(scope_id);
        }
        walk_js::walk_for_in_statement(self, it);
        self.current_scope_id = prev;
    }

    fn visit_for_of_statement(&mut self, it: &ForOfStatement<'a>) {
        let prev = self.current_scope_id;
        if let Some(scope_id) = it.scope_id.get() {
            self.current_scope_id = Some(scope_id);
        }
        walk_js::walk_for_of_statement(self, it);
        self.current_scope_id = prev;
    }

    fn visit_switch_statement(&mut self, it: &SwitchStatement<'a>) {
        let prev = self.current_scope_id;
        if let Some(scope_id) = it.scope_id.get() {
            self.current_scope_id = Some(scope_id);
        }
        walk_js::walk_switch_statement(self, it);
        self.current_scope_id = prev;
    }

    fn visit_catch_clause(&mut self, it: &CatchClause<'a>) {
        let prev = self.current_scope_id;
        if let Some(scope_id) = it.scope_id.get() {
            self.current_scope_id = Some(scope_id);
        }
        walk_js::walk_catch_clause(self, it);
        self.current_scope_id = prev;
    }

    fn visit_variable_declaration(&mut self, it: &VariableDeclaration<'a>) {
        if it.kind.is_var() {
            it.bound_names(&mut |ident| {
                self.vars.push((ident.name, ident.span, ident.symbol_id.get()));
            });
        }
    }
}

impl<'a> KeepVar<'a> {
    pub fn new() -> Self {
        Self { vars: std::vec![], functions: std::vec![], current_scope_id: None }
    }

    fn collect_function_declaration(&mut self, it: &Function<'a>) {
        // Annex B hoisting only applies to plain (non-async, non-generator) function declarations.
        if !it.r#async
            && !it.generator
            && let Some(id) = &it.id
        {
            self.functions.push((id.name, id.span, id.symbol_id.get(), self.current_scope_id));
        }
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

            for (name, span, symbol_id, func_scope_id) in self.functions {
                if self.vars.iter().any(|(existing_name, _, _)| *existing_name == name) {
                    continue;
                }
                let start_scope_id = func_scope_id.unwrap_or(scope_id);
                let mut blocked_by_lexical = false;
                for ancestor in scoping.scope_ancestors(start_scope_id) {
                    if let Some(binding_id) = scoping.get_binding(ancestor, name)
                        && scoping
                            .symbol_flags(binding_id)
                            .intersects(SymbolFlags::BlockScopedVariable | SymbolFlags::Class)
                    {
                        blocked_by_lexical = true;
                        break;
                    }
                    if Some(ancestor) == var_scope_id {
                        break;
                    }
                }
                if blocked_by_lexical {
                    continue;
                }
                let resolved_symbol_id = var_scope_id
                    .and_then(|var_scope| scoping.get_binding(var_scope, name))
                    .or(symbol_id);
                self.vars.push((name, span, resolved_symbol_id));
            }
        }

        if self.vars.is_empty() {
            return None;
        }

        for (name, span, symbol_id) in &mut self.vars {
            if let Some(symbol_id) = symbol_id {
                let declared_symbol =
                    Self::declared_symbol(*name, *span, *symbol_id, scope_id, ctx);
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
        }

        let builder = ctx.builder();

        let kind = VariableDeclarationKind::Var;
        let decls = ArenaVec::from_iter_in(
            self.vars.into_iter().map(|(name, span, symbol_id)| {
                let id = symbol_id.map_or_else(
                    || BindingPattern::new_binding_identifier(span, name, builder),
                    |symbol_id| {
                        BindingPattern::new_binding_identifier_with_symbol_id(
                            span, name, symbol_id, builder,
                        )
                    },
                );
                VariableDeclarator::new(span, id, None, None, false, builder)
            }),
            builder,
        );

        Some(VariableDeclaration::boxed(SPAN, kind, decls, false, builder))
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
                    ctx.scoping_mut().add_symbol_redeclaration(
                        catch,
                        SymbolFlags::FunctionScopedVariable,
                        NodeId::DUMMY,
                        span,
                    );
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
