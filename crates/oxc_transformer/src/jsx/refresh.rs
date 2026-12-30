use std::{collections::hash_map::Entry, iter, str};

use base64::{
    encoded_len as base64_encoded_len,
    prelude::{BASE64_STANDARD, Engine},
};
use hmac_sha1_compact::Hash as Sha1;
use rustc_hash::{FxHashMap, FxHashSet};

use oxc_allocator::{
    ArenaStringBuilder, ArenaVec, CloneIn, GetAddress, GetAllocator, ReplaceWith, TakeIn,
    UnstableAddress,
};
use oxc_ast::{ast::*, builder::AstBuilder, match_expression};
use oxc_ast_visit::{
    VisitJs,
    walk_js::{walk_call_expression, walk_declaration},
};
use oxc_semantic::{ReferenceFlags, ScopeFlags, ScopeId, SymbolFlags, SymbolId};
use oxc_span::{GetSpan, SPAN};
use oxc_str::{Ident, Str};
use oxc_syntax::operator::AssignmentOperator;
use oxc_traverse::{Ancestor, BoundIdentifier, Traverse};

use crate::{
    common::var_declarations::VarDeclarationsStore, context::TraverseCtx, state::TransformState,
    utils::ast_builder::arrow_function_body_as_function_body_mut,
};

use super::options::{DEFAULT_REFRESH_REG, DEFAULT_REFRESH_SIG, ReactRefreshOptions};

/// Parse a string into a `RefreshIdentifierResolver` and convert it into an `Expression`
#[derive(Debug)]
enum RefreshIdentifierResolver<'a> {
    /// Simple IdentifierReference (e.g. `$RefreshReg$`)
    Identifier(IdentifierReference<'a>),
    /// StaticMemberExpression (object, property) (e.g. `window.$RefreshReg$`)
    Member((IdentifierReference<'a>, IdentifierName<'a>)),
    /// Used for `import.meta` expression (e.g. `import.meta.$RefreshReg$`)
    Expression(Expression<'a>),
}

impl<'a> RefreshIdentifierResolver<'a> {
    /// Parses a string into a RefreshIdentifierResolver
    pub fn parse(input: &str, ast: &AstBuilder<'a>) -> Self {
        let mut parts = input.split('.');

        let first_part = parts.next().unwrap();
        let Some(second_part) = parts.next() else {
            // Handle simple identifier reference
            return Self::Identifier(IdentifierReference::new(
                SPAN,
                Str::from_str_in(input, ast),
                ast,
            ));
        };

        if first_part == "import" && second_part == "meta" {
            // Handle `import.meta.$RefreshReg$` expression
            let mut expr = Expression::new_import_meta(SPAN, ast);
            if let Some(property) = parts.next() {
                expr = Expression::new_static_member_expression(
                    SPAN,
                    expr,
                    IdentifierName::new(SPAN, Str::from_str_in(property, ast), ast),
                    false,
                    ast,
                );
            }
            return Self::Expression(expr);
        }

        // Handle `window.$RefreshReg$` member expression
        let object = IdentifierReference::new(SPAN, Str::from_str_in(first_part, ast), ast);
        let property = IdentifierName::new(SPAN, Str::from_str_in(second_part, ast), ast);
        Self::Member((object, property))
    }

    /// Converts the RefreshIdentifierResolver into an Expression
    pub fn to_expression(&self, ctx: &mut TraverseCtx<'a>) -> Expression<'a> {
        match self {
            Self::Identifier(ident) => {
                let reference_id = ctx.create_unbound_reference(ident.name, ReferenceFlags::Read);
                Expression::new_identifier_with_reference_id(
                    ident.span,
                    ident.name,
                    reference_id,
                    ctx,
                )
            }
            Self::Member((ident, property)) => {
                let reference_id = ctx.create_unbound_reference(ident.name, ReferenceFlags::Read);
                let ident = Expression::new_identifier_with_reference_id(
                    ident.span,
                    ident.name,
                    reference_id,
                    ctx,
                );
                Expression::new_static_member_expression(SPAN, ident, property.clone(), false, ctx)
            }
            Self::Expression(expr) => expr.clone_in(ctx.allocator()),
        }
    }
}

/// React Fast Refresh
///
/// Transform React functional components to integrate Fast Refresh.
///
/// References:
///
/// * <https://github.com/facebook/react/issues/16604#issuecomment-528663101>
/// * <https://github.com/facebook/react/blob/v18.3.1/packages/react-refresh/src/ReactFreshBabelPlugin.js>
pub struct ReactRefresh<'a> {
    refresh_reg: RefreshIdentifierResolver<'a>,
    refresh_sig: RefreshIdentifierResolver<'a>,
    emit_full_signatures: bool,
    // States
    registrations: Vec<(BoundIdentifier<'a>, Str<'a>)>,
    /// Used to wrap call expression with signature.
    /// (eg: hoc(() => {}) -> _s1(hoc(_s1(() => {}))))
    last_signature: Option<(BindingIdentifier<'a>, ArenaVec<'a, Argument<'a>>)>,
    // (function_scope_id, key)
    function_signature_keys: FxHashMap<ScopeId, String>,
    non_builtin_hooks_callee: FxHashMap<ScopeId, Vec<Option<Expression<'a>>>>,
    /// Used to determine which bindings are used in JSX calls.
    used_in_jsx_bindings: FxHashSet<SymbolId>,
    /// Whether a \`@refresh reset\` comment forces a remount of every component in the file.
    force_reset: bool,
}

impl<'a> ReactRefresh<'a> {
    #[inline]
    pub(super) fn has_pending_signature(&self) -> bool {
        self.last_signature.is_some()
    }

    pub fn new(options: Option<&ReactRefreshOptions>, ast: &AstBuilder<'a>) -> Self {
        let refresh_reg = options.map_or(DEFAULT_REFRESH_REG, |options| &options.refresh_reg);
        let refresh_sig = options.map_or(DEFAULT_REFRESH_SIG, |options| &options.refresh_sig);
        Self {
            refresh_reg: RefreshIdentifierResolver::parse(refresh_reg, ast),
            refresh_sig: RefreshIdentifierResolver::parse(refresh_sig, ast),
            emit_full_signatures: options.is_some_and(|options| options.emit_full_signatures),
            registrations: Vec::default(),
            last_signature: None,
            function_signature_keys: FxHashMap::default(),
            non_builtin_hooks_callee: FxHashMap::default(),
            used_in_jsx_bindings: FxHashSet::default(),
            force_reset: false,
        }
    }
}

impl<'a> Traverse<'a, TransformState<'a>> for ReactRefresh<'a> {
    fn enter_program(&mut self, program: &mut Program<'a>, ctx: &mut TraverseCtx<'a>) {
        self.force_reset = program.comments.iter().any(|comment| {
            comment.content_span().source_text(program.source_text).trim() == "@refresh reset"
        });
        self.used_in_jsx_bindings = UsedInJSXBindingsCollector::collect(program, ctx);

        let mut new_statements = ArenaVec::with_capacity_in(program.body.len() * 2, ctx);
        for mut statement in program.body.take_in(ctx) {
            let next_statement = self.process_statement(&mut statement, ctx);
            new_statements.push(statement);
            if let Some(assignment_expression) = next_statement {
                new_statements.push(assignment_expression);
            }
        }
        program.body = new_statements;
    }

    fn exit_program(&mut self, program: &mut Program<'a>, ctx: &mut TraverseCtx<'a>) {
        if self.registrations.is_empty() {
            return;
        }

        let var_decl = Statement::new_variable_declaration(
            SPAN,
            VariableDeclarationKind::Var,
            [], // This is replaced at the end
            false,
            ctx,
        );

        let mut variable_declarator_items =
            ArenaVec::with_capacity_in(self.registrations.len(), ctx);
        let calls = self.registrations.iter().map(|(binding, persistent_id)| {
            variable_declarator_items.push(VariableDeclarator::new(
                SPAN,
                binding.create_binding_pattern(ctx),
                None,
                None,
                false,
                ctx,
            ));

            let callee = self.refresh_reg.to_expression(ctx);
            let arguments = [
                Argument::from(binding.create_read_expression(ctx)),
                Argument::new_string_literal(SPAN, *persistent_id, None, ctx),
            ];
            Statement::new_expression_statement(
                SPAN,
                Expression::new_call_expression(SPAN, callee, None, arguments, false, ctx),
                ctx,
            )
        });

        let var_decl_index = program.body.len();
        program.body.extend(iter::once(var_decl).chain(calls));

        let Statement::VariableDeclaration(var_decl) = &mut program.body[var_decl_index] else {
            unreachable!()
        };
        var_decl.declarations = variable_declarator_items;
    }

    #[inline]
    fn exit_expression(&mut self, expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        if matches!(
            expr,
            Expression::FunctionExpression(_)
                | Expression::ArrowFunctionExpression(_)
                | Expression::CallExpression(_)
        ) {
            self.exit_expression_impl(expr, ctx);
        }
    }

    fn exit_function(&mut self, func: &mut Function<'a>, ctx: &mut TraverseCtx<'a>) {
        if !func.is_function_declaration() {
            return;
        }

        let Some((binding_identifier, mut arguments)) = self.create_signature_call_expression(
            func.scope_id(),
            func.body.as_mut().unwrap(),
            ctx,
        ) else {
            return;
        };

        let Some(id) = func.id.as_ref() else {
            return;
        };
        let id_binding = BoundIdentifier::from_binding_ident(id);

        arguments.insert(0, Argument::from(id_binding.create_read_expression(ctx)));

        let binding = BoundIdentifier::from_binding_ident(&binding_identifier);
        let callee = binding.create_read_expression(ctx);
        let expr = Expression::new_call_expression(func.span, callee, None, arguments, false, ctx);
        let statement = Statement::new_expression_statement(func.span, expr, ctx);

        // Get the address of the statement containing this `FunctionDeclaration`
        let address = match ctx.parent() {
            // For `export function Foo() {}`
            // which is a `Statement::ExportDeclaration`
            Ancestor::ExportDeclarationDeclaration(decl) => decl.address(),
            // For `export default function() {}`
            // which is a `Statement::ExportDefaultDeclaration`
            Ancestor::ExportDefaultDeclarationDeclaration(decl) => decl.address(),
            // Otherwise just a `function Foo() {}`
            // which is a `Statement::FunctionDeclaration`.
            // `Function` is always stored in a `Box`, so has a stable memory address.
            _ => func.unstable_address(),
        };
        ctx.state.statement_injector.insert_after(&address, statement);
    }

    fn enter_call_expression(
        &mut self,
        call_expr: &mut CallExpression<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        let current_scope_id = ctx.current_scope_id();
        if !ctx.scoping().scope_flags(current_scope_id).is_function() {
            return;
        }

        let hook_name: Str = match &call_expr.callee {
            Expression::Identifier(ident) => ident.name.into(),
            Expression::StaticMemberExpression(member) => member.property.name.into(),
            _ => return,
        };

        if !is_use_hook_name(&hook_name) {
            return;
        }

        if !is_builtin_hook(&hook_name) {
            // Check if a corresponding binding exists where we emit the signature.
            let (binding_name, middle_property, is_member_expression): (
                Option<Ident>,
                Option<Ident>,
                bool,
            ) = match &call_expr.callee {
                Expression::Identifier(ident) => (Some(ident.name), None, false),
                Expression::StaticMemberExpression(member) => match &member.object {
                    // `FancyHook.useHook()`
                    Expression::Identifier(object) => (Some(object.name), None, true),
                    // `FancyHook.property.useHook()`.
                    // Like the upstream Babel plugin (facebook/react#35318), only one
                    // extra member level is supported; deeper nesting is not collected.
                    Expression::StaticMemberExpression(inner_member) => {
                        if let Expression::Identifier(object) = &inner_member.object {
                            (Some(object.name), Some(inner_member.property.name), true)
                        } else {
                            (None, None, false)
                        }
                    }
                    _ => (None, None, false),
                },
                _ => unreachable!(),
            };

            if let Some(binding_name) = binding_name {
                self.non_builtin_hooks_callee.entry(current_scope_id).or_default().push(
                    ctx.scoping()
                        .find_binding(
                            ctx.scoping().scope_parent_id(ctx.current_scope_id()).unwrap(),
                            binding_name,
                        )
                        .map(|symbol_id| {
                            let mut expr = ctx.create_bound_ident_expr(
                                SPAN,
                                binding_name,
                                symbol_id,
                                ReferenceFlags::Read,
                            );

                            if is_member_expression {
                                if let Some(middle_property) = middle_property {
                                    // binding_name.middle_property
                                    expr = Expression::new_static_member_expression(
                                        SPAN,
                                        expr,
                                        IdentifierName::new(SPAN, middle_property, ctx),
                                        false,
                                        ctx,
                                    );
                                }
                                // binding_name.hook_name
                                expr = Expression::new_static_member_expression(
                                    SPAN,
                                    expr,
                                    IdentifierName::new(SPAN, hook_name, ctx),
                                    false,
                                    ctx,
                                );
                            }
                            expr
                        }),
                );
            }
        }

        let declarator_id = if let Ancestor::VariableDeclaratorInit(declarator) = ctx.parent() {
            // TODO: if there is no LHS, consider some other heuristic.
            declarator.id().span().source_text(ctx.state.source_text)
        } else {
            ""
        };

        let args = &call_expr.arguments;
        let (args_key, mut key_len) = if hook_name == "useState" && !args.is_empty() {
            let args_key = args[0].span().source_text(ctx.state.source_text);
            (args_key, args_key.len() + 4)
        } else if hook_name == "useReducer" && args.len() > 1 {
            let args_key = args[1].span().source_text(ctx.state.source_text);
            (args_key, args_key.len() + 4)
        } else {
            ("", 2)
        };

        key_len += hook_name.len() + declarator_id.len();

        let string = match self.function_signature_keys.entry(current_scope_id) {
            Entry::Occupied(entry) => {
                let string = entry.into_mut();
                string.reserve(key_len + 2);
                string.push_str("\\n");
                string
            }
            Entry::Vacant(entry) => entry.insert(String::with_capacity(key_len)),
        };

        // `hook_name{{declarator_id(args_key)}}` or `hook_name{{declarator_id}}`
        let old_len = string.len();

        string.push_str(&hook_name);
        string.push('{');
        string.push_str(declarator_id);
        if !args_key.is_empty() {
            string.push('(');
            string.push_str(args_key);
            string.push(')');
        }
        string.push('}');

        debug_assert_eq!(key_len, string.len() - old_len);
    }
}

// Internal Methods
impl<'a> ReactRefresh<'a> {
    #[inline(never)]
    fn exit_expression_impl(&mut self, expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        let signature = match expr {
            Expression::FunctionExpression(func) => self.create_signature_call_expression(
                func.scope_id(),
                func.body.as_mut().unwrap(),
                ctx,
            ),
            Expression::ArrowFunctionExpression(arrow) => {
                let scope_id = arrow.scope_id();
                if self.function_signature_keys.contains_key(&scope_id) {
                    let body = arrow_function_body_as_function_body_mut(&mut arrow.body, ctx);
                    self.create_signature_call_expression(scope_id, body, ctx)
                } else {
                    None
                }
            }
            // hoc1(hoc2(...))
            Expression::CallExpression(_) => self.last_signature.take(),
            _ => unreachable!(),
        };

        let Some((binding_identifier, mut arguments)) = signature else {
            return;
        };
        let binding = BoundIdentifier::from_binding_ident(&binding_identifier);

        if !matches!(expr, Expression::CallExpression(_)) {
            // Try to get binding from parent VariableDeclarator
            if let Ancestor::VariableDeclaratorInit(declarator) = ctx.parent()
                && let Some(ident) = declarator.id().get_binding_identifier()
            {
                let id_binding = BoundIdentifier::from_binding_ident(ident);
                self.handle_function_in_variable_declarator(&id_binding, &binding, arguments, ctx);
                return;
            }
        }

        let mut found_call_expression = false;
        for ancestor in ctx.ancestors() {
            if ancestor.is_assignment_expression() {
                continue;
            }
            if ancestor.is_call_expression() {
                found_call_expression = true;
            }
            break;
        }

        if found_call_expression {
            self.last_signature = Some((
                binding_identifier.clone(),
                Self::clone_signature_arguments(&arguments, ctx),
            ));
        }

        let span = expr.span();
        expr.replace_with(|expr| {
            arguments.insert(0, Argument::from(expr));
            Expression::new_call_expression(
                span,
                binding.create_read_expression(ctx),
                None,
                arguments,
                false,
                ctx,
            )
        });
    }

    fn create_registration(
        &mut self,
        persistent_id: Str<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> AssignmentTarget<'a> {
        let binding = ctx.generate_uid_in_root_scope("c", SymbolFlags::FunctionScopedVariable);
        let target = binding.create_target(ReferenceFlags::Write, ctx);
        self.registrations.push((binding, persistent_id));
        target
    }

    /// Similar to the `findInnerComponents` function in `react-refresh/babel`.
    fn replace_inner_components(
        &mut self,
        inferred_name: &str,
        expr: &mut Expression<'a>,
        is_variable_declarator: bool,
        ctx: &mut TraverseCtx<'a>,
    ) -> bool {
        // This search runs in `enter_program`, before TypeScript wrappers in descendants are erased.
        let expr = expr.get_inner_expression_mut();
        match expr {
            Expression::Identifier(ident) => {
                // For case like:
                // export const Something = hoc(Foo)
                // we don't want to wrap Foo inside the call.
                // Instead we assume it's registered at definition.
                return is_componentish_name(&ident.name);
            }
            Expression::FunctionExpression(_) => {}
            Expression::ArrowFunctionExpression(arrow) => {
                // Don't transform `() => () => {}`
                if arrow
                    .get_expression()
                    .is_some_and(|expr| matches!(expr, Expression::ArrowFunctionExpression(_)))
                {
                    return false;
                }
            }
            Expression::CallExpression(call_expr) => {
                let allowed_callee = matches!(
                    call_expr.callee,
                    Expression::Identifier(_)
                        | Expression::ComputedMemberExpression(_)
                        | Expression::StaticMemberExpression(_)
                );

                if allowed_callee {
                    let callee_span = call_expr.callee.span();

                    let Some(argument_expr) =
                        call_expr.arguments.first_mut().and_then(|e| e.as_expression_mut())
                    else {
                        return false;
                    };

                    let found_inside = self.replace_inner_components(
                        format!(
                            "{}${}",
                            inferred_name,
                            callee_span.source_text(ctx.state.source_text)
                        )
                        .as_str(),
                        argument_expr,
                        /* is_variable_declarator */ false,
                        ctx,
                    );

                    if !found_inside {
                        return false;
                    }

                    // const Foo = hoc1(hoc2(() => {}))
                    // export default memo(React.forwardRef(function() {}))
                    if is_variable_declarator {
                        return true;
                    }
                } else {
                    return false;
                }
            }
            _ => {
                return false;
            }
        }

        if !is_variable_declarator {
            expr.replace_with(|expr| {
                Expression::new_assignment_expression(
                    SPAN,
                    AssignmentOperator::Assign,
                    self.create_registration(Str::from_str_in(inferred_name, ctx), ctx),
                    expr,
                    ctx,
                )
            });
        }

        true
    }

    /// _c = id.name;
    fn create_assignment_expression(
        &mut self,
        id: &BindingIdentifier<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Statement<'a> {
        let left = self.create_registration(id.name.into(), ctx);
        let right =
            ctx.create_bound_ident_expr(SPAN, id.name, id.symbol_id(), ReferenceFlags::Read);
        let expr = Expression::new_assignment_expression(
            SPAN,
            AssignmentOperator::Assign,
            left,
            right,
            ctx,
        );
        Statement::new_expression_statement(SPAN, expr, ctx)
    }

    /// Clone arguments created by [`Self::create_signature_call_expression`],
    /// giving the clone its own scope and references.
    fn clone_signature_arguments(
        arguments: &ArenaVec<'a, Argument<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) -> ArenaVec<'a, Argument<'a>> {
        let mut arguments = arguments.clone_in_with_semantic_ids(ctx.allocator());
        // `function () { return custom_hooks_in_scope }`
        if let Some(Argument::FunctionExpression(func)) = arguments.last_mut() {
            func.set_scope_id(ctx.create_child_scope_of_current(ScopeFlags::Function));
            ReferenceDuplicator { ctx }.visit_function_body(func.body.as_ref().unwrap());
        }
        arguments
    }

    fn create_signature_call_expression(
        &mut self,
        scope_id: ScopeId,
        body: &mut FunctionBody<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<(BindingIdentifier<'a>, ArenaVec<'a, Argument<'a>>)> {
        let key = self.function_signature_keys.remove(&scope_id)?;

        let key = if self.emit_full_signatures {
            Str::from_str_in(&key, ctx)
        } else {
            // Prefer to hash when we can (e.g. outside of ASTExplorer).
            // This makes it deterministically compact, even if there's
            // e.g. a useState initializer with some code inside.
            // We also need it for www that has transforms like cx()
            // that don't understand if something is part of a string.
            const SHA1_HASH_LEN: usize = 20;
            const ENCODED_LEN: usize = {
                let len = base64_encoded_len(SHA1_HASH_LEN, true);
                match len {
                    Some(l) => l,
                    None => panic!("Invalid base64 length"),
                }
            };

            let mut hasher = Sha1::new();
            hasher.update(key.as_bytes());
            let hash = hasher.finalize();
            debug_assert_eq!(hash.len(), SHA1_HASH_LEN);

            // Encode to base64 string directly in arena, without an intermediate string allocation
            #[expect(clippy::items_after_statements)]
            const ZEROS_STR: &str = {
                const ZEROS_BYTES: [u8; ENCODED_LEN] = [0; ENCODED_LEN];
                match str::from_utf8(&ZEROS_BYTES) {
                    Ok(s) => s,
                    Err(_) => unreachable!(),
                }
            };

            let mut hashed_key = ArenaStringBuilder::from_str_in(ZEROS_STR, ctx.allocator());
            // SAFETY: Base64 encoding only produces ASCII bytes. Even if our assumptions are incorrect,
            // and Base64 bytes do not fill `hashed_key` completely, the remaining bytes are 0, so also ASCII.
            let hashed_key_bytes = unsafe { hashed_key.as_mut_str().as_bytes_mut() };
            let encoded_bytes = BASE64_STANDARD.encode_slice(hash, hashed_key_bytes).unwrap();
            debug_assert_eq!(encoded_bytes, ENCODED_LEN);
            Str::from(hashed_key)
        };

        let callee_list = self.non_builtin_hooks_callee.remove(&scope_id).unwrap_or_default();
        let callee_len = callee_list.len();
        let custom_hooks_in_scope = ArenaVec::from_iter_in(
            callee_list.into_iter().filter_map(|e| e.map(ArrayExpressionElement::from)),
            ctx,
        );

        let force_reset = self.force_reset || custom_hooks_in_scope.len() != callee_len;

        let mut arguments = ArenaVec::new_in(ctx);
        arguments.push(Argument::new_string_literal(SPAN, key, None, ctx));

        if force_reset || !custom_hooks_in_scope.is_empty() {
            arguments.push(Argument::new_boolean_literal(SPAN, force_reset, ctx));
        }

        if !custom_hooks_in_scope.is_empty() {
            // function () { return custom_hooks_in_scope }
            let formal_parameters =
                FormalParameters::boxed(SPAN, FormalParameterKind::FormalParameter, [], None, ctx);
            let function_body = FunctionBody::boxed(
                SPAN,
                [],
                [Statement::new_return_statement(
                    SPAN,
                    Some(Expression::new_array_expression(SPAN, custom_hooks_in_scope, ctx)),
                    ctx,
                )],
                ctx,
            );
            let scope_id = ctx.create_child_scope_of_current(ScopeFlags::Function);
            let function = Argument::new_function_expression_with_scope_id_and_pure_and_pife(
                SPAN,
                FunctionType::FunctionExpression,
                None,
                false,
                false,
                false,
                None,
                None,
                formal_parameters,
                None,
                Some(function_body),
                scope_id,
                false,
                false,
                ctx,
            );
            arguments.push(function);
        }

        // _s = refresh_sig();
        let init = Expression::new_call_expression(
            SPAN,
            self.refresh_sig.to_expression(ctx),
            None,
            [],
            false,
            ctx,
        );
        let binding = VarDeclarationsStore::create_uid_var_with_init("s", init, ctx);

        // _s();
        let call_expression = Statement::new_expression_statement(
            SPAN,
            Expression::new_call_expression(
                SPAN,
                binding.create_read_expression(ctx),
                None,
                [],
                false,
                ctx,
            ),
            ctx,
        );

        body.statements.insert(0, call_expression);

        // Following is the signature call expression, will be generated in call site.
        // _s(App, signature_key, false, function() { return [] });
        //                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ custom hooks only
        let binding_identifier = binding.create_binding_identifier(ctx);
        Some((binding_identifier, arguments))
    }

    fn process_statement(
        &mut self,
        statement: &mut Statement<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Statement<'a>> {
        match statement {
            Statement::VariableDeclaration(variable) => {
                self.handle_variable_declaration(variable, ctx)
            }
            Statement::FunctionDeclaration(func) => self.handle_function_declaration(func, ctx),
            Statement::ExportDeclaration(export_decl) => match &mut export_decl.declaration {
                Declaration::FunctionDeclaration(func) => {
                    self.handle_function_declaration(func, ctx)
                }
                Declaration::VariableDeclaration(variable) => {
                    self.handle_variable_declaration(variable, ctx)
                }
                _ => None,
            },
            Statement::ExportDefaultDeclaration(stmt_decl) => {
                match &mut stmt_decl.declaration {
                    declaration @ match_expression!(ExportDefaultDeclarationKind) => {
                        let expression = declaration.to_expression_mut();
                        if !matches!(expression, Expression::CallExpression(_)) {
                            // For now, we only support possible HOC calls here.
                            // Named function declarations are handled in FunctionDeclaration.
                            // Anonymous direct exports like export default function() {}
                            // are currently ignored.
                            return None;
                        }

                        // This code path handles nested cases like:
                        // export default memo(() => {})
                        // In those cases it is more plausible people will omit names
                        // so they're worth handling despite possible false positives.
                        // More importantly, it handles the named case:
                        // export default memo(function Named() {})
                        self.replace_inner_components(
                            "%default%",
                            expression,
                            /* is_variable_declarator */ false,
                            ctx,
                        );

                        None
                    }
                    ExportDefaultDeclarationKind::FunctionDeclaration(func) => {
                        if let Some(id) = &func.id {
                            if func.is_typescript_syntax() || !is_componentish_name(&id.name) {
                                return None;
                            }

                            return Some(self.create_assignment_expression(id, ctx));
                        }
                        None
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn handle_function_declaration(
        &mut self,
        func: &Function<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Statement<'a>> {
        let Some(id) = &func.id else {
            return None;
        };

        if func.is_typescript_syntax() || !is_componentish_name(&id.name) {
            return None;
        }

        Some(self.create_assignment_expression(id, ctx))
    }

    fn handle_variable_declaration(
        &mut self,
        decl: &mut VariableDeclaration<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) -> Option<Statement<'a>> {
        if decl.declarations.len() != 1 {
            return None;
        }

        let declarator = decl.declarations.first_mut().unwrap_or_else(|| unreachable!());
        let init = declarator.init.as_mut()?.without_parentheses_mut();
        let id = declarator.id.get_binding_identifier()?;
        let symbol_id = id.symbol_id();

        if !is_componentish_name(&id.name) {
            return None;
        }

        match init {
            // Likely component definitions.
            Expression::ArrowFunctionExpression(arrow) => {
                // () => () => {}
                if arrow.get_expression().is_some_and(|expr| matches!(expr, Expression::ArrowFunctionExpression(_))) {
                    return None;
                }
            }
            Expression::FunctionExpression(_)
            // Maybe something like styled.div`...`
            | Expression::TaggedTemplateExpression(_) => {
                // Special case when a variable would get an inferred name:
                // let Foo = () => {}
                // let Foo = function() {}
                // let Foo = styled.div``;
                // We'll register it on next line so that
                // we don't mess up the inferred 'Foo' function name.
                // (eg: with @babel/plugin-transform-react-display-name or
                // babel-plugin-styled-components)
            }
            Expression::CallExpression(call_expr) => {
                let is_import_expression = match call_expr.callee.get_inner_expression() {
                    Expression::ImportExpression(_) => {
                        true
                    }
                    Expression::Identifier(ident) => {
                        ident.name.starts_with("require")
                    },
                    _ => false
                };

                if is_import_expression {
                    return None;
                }
            }
            _ => {
                return None;
            }
        }

        // Maybe a HOC.
        // Try to determine if this is some form of import.
        let found_inside = self
            .replace_inner_components(&id.name, init, /* is_variable_declarator */ true, ctx);

        if !found_inside && !self.used_in_jsx_bindings.contains(&symbol_id) {
            return None;
        }

        Some(self.create_assignment_expression(id, ctx))
    }

    /// Handle `export const Foo = () => {}` or `const Foo = function() {}`
    #[expect(clippy::unused_self)]
    fn handle_function_in_variable_declarator(
        &self,
        id_binding: &BoundIdentifier<'a>,
        binding: &BoundIdentifier<'a>,
        mut arguments: ArenaVec<'a, Argument<'a>>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        // Special case when a function would get an inferred name:
        // let Foo = () => {}
        // let Foo = function() {}
        // We'll add signature it on next line so that
        // we don't mess up the inferred 'Foo' function name.

        // Result: let Foo = () => {}; __signature(Foo, ...);
        arguments.insert(0, Argument::from(id_binding.create_read_expression(ctx)));
        let statement = Statement::new_expression_statement(
            SPAN,
            Expression::new_call_expression(
                SPAN,
                binding.create_read_expression(ctx),
                None,
                arguments,
                false,
                ctx,
            ),
            ctx,
        );

        // Get the address of the statement containing this `VariableDeclarator`
        let address = if let Ancestor::ExportDeclarationDeclaration(export_decl) = ctx.ancestor(2) {
            // For `export const Foo = () => {}`
            // which is a `VariableDeclaration` inside a `Statement::ExportDeclaration`
            export_decl.address()
        } else {
            // Otherwise just a `const Foo = () => {}` which is a `Statement::VariableDeclaration`
            let var_decl = ctx.ancestor(1);
            debug_assert!(matches!(var_decl, Ancestor::VariableDeclarationDeclarations(_)));
            var_decl.address()
        };
        ctx.state.statement_injector.insert_after(&address, statement);
    }
}

fn is_componentish_name(name: &str) -> bool {
    name.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
}

fn is_use_hook_name(name: &str) -> bool {
    name.starts_with("use") && name.as_bytes().get(3).is_none_or(u8::is_ascii_uppercase)
}

#[rustfmt::skip]
fn is_builtin_hook(hook_name: &str) -> bool {
    matches!(
        hook_name,
        "useState" | "useReducer" | "useEffect" |
        "useLayoutEffect" | "useMemo" | "useCallback" |
        "useRef" | "useContext" | "useImperativeHandle" |
        "useDebugValue" | "useId" | "useDeferredValue" |
        "useTransition" | "useInsertionEffect" | "useSyncExternalStore" |
        "useFormStatus" | "useFormState" | "useActionState" |
        "useOptimistic"
    )
}

/// Visitor which replaces the reference of each identifier with a new reference to the same symbol.
///
/// For use on code cloned with its semantic IDs.
struct ReferenceDuplicator<'a, 'ctx> {
    ctx: &'ctx mut TraverseCtx<'a>,
}

impl<'a> VisitJs<'a> for ReferenceDuplicator<'a, '_> {
    fn visit_identifier_reference(&mut self, ident: &IdentifierReference<'a>) {
        let reference = self.ctx.scoping().get_reference(ident.reference_id());
        let (symbol_id, flags) = (reference.symbol_id(), reference.flags());
        let reference_id = self.ctx.create_reference(ident.name, symbol_id, flags);
        ident.set_reference_id(reference_id);
    }
}

/// Collects all bindings that are used in JSX elements or JSX-like calls.
///
/// For <https://github.com/facebook/react/blob/ba6a9e94edf0db3ad96432804f9931ce9dc89fec/packages/react-refresh/src/ReactFreshBabelPlugin.js#L161-L199>
struct UsedInJSXBindingsCollector<'a, 'b> {
    ctx: &'b TraverseCtx<'a>,
    bindings: FxHashSet<SymbolId>,
    scopes: Vec<bool>,
}

impl<'a, 'b> UsedInJSXBindingsCollector<'a, 'b> {
    fn collect(program: &Program<'a>, ctx: &'b TraverseCtx<'a>) -> FxHashSet<SymbolId> {
        // Only a reference to a candidate binding can affect its registration.
        // Mark its enclosing scopes so we can skip unrelated function bodies.
        let scoping = ctx.scoping();
        let mut references = program
            .body
            .iter()
            .filter_map(Self::candidate_binding)
            .flat_map(|symbol_id| scoping.get_resolved_references(symbol_id))
            .peekable();
        if references.peek().is_none() {
            return FxHashSet::default();
        }
        let mut scopes = vec![false; scoping.scopes_len()];
        for reference in references {
            for scope_id in scoping.scope_ancestors(reference.scope_id()) {
                if scopes[scope_id.index()] {
                    break;
                }
                scopes[scope_id.index()] = true;
            }
        }
        let mut visitor = Self { ctx, bindings: FxHashSet::default(), scopes };
        visitor.visit_program(program);
        visitor.bindings
    }

    fn candidate_binding(statement: &Statement<'_>) -> Option<SymbolId> {
        let variable = match statement {
            Statement::VariableDeclaration(variable) => variable,
            Statement::ExportDeclaration(export) => {
                let Declaration::VariableDeclaration(variable) = &export.declaration else {
                    return None;
                };
                variable
            }
            _ => return None,
        };
        let [declarator] = variable.declarations.as_slice() else { return None };
        let id = declarator.id.get_binding_identifier()?;
        if is_componentish_name(&id.name)
            && matches!(
                declarator.init.as_ref()?.without_parentheses(),
                Expression::CallExpression(_) | Expression::TaggedTemplateExpression(_)
            )
        {
            Some(id.symbol_id())
        } else {
            None
        }
    }

    fn is_jsx_like_call(name: &str) -> bool {
        matches!(name, "createElement" | "jsx" | "jsxDEV" | "jsxs")
    }
}

impl<'a> VisitJs<'a> for UsedInJSXBindingsCollector<'a, '_> {
    fn visit_function(&mut self, func: &Function<'a>, _flags: ScopeFlags) {
        // Parameter decorators resolve in the enclosing scope.
        self.visit_formal_parameters(&func.params);
        if let Some(body) = &func.body
            && self.scopes[func.scope_id().index()]
        {
            self.visit_function_body(body);
        }
    }

    fn visit_arrow_function_expression(&mut self, arrow: &ArrowFunctionExpression<'a>) {
        self.visit_formal_parameters(&arrow.params);
        if self.scopes[arrow.scope_id().index()] {
            self.visit_arrow_function_body(&arrow.body);
        }
    }

    fn visit_call_expression(&mut self, it: &CallExpression<'a>) {
        walk_call_expression(self, it);

        let is_jsx_call = match &it.callee {
            Expression::Identifier(ident) => Self::is_jsx_like_call(&ident.name),
            Expression::StaticMemberExpression(member) => {
                Self::is_jsx_like_call(&member.property.name)
            }
            _ => false,
        };

        if is_jsx_call
            && let Some(Argument::Identifier(ident)) = it.arguments.first()
            && let Some(symbol_id) =
                self.ctx.scoping().get_reference(ident.reference_id()).symbol_id()
        {
            self.bindings.insert(symbol_id);
        }
    }

    fn visit_jsx_opening_element(&mut self, it: &JSXOpeningElement<'_>) {
        if let Some(ident) = it.name.get_identifier()
            && let Some(symbol_id) =
                self.ctx.scoping().get_reference(ident.reference_id()).symbol_id()
        {
            self.bindings.insert(symbol_id);
        }
    }

    #[inline]
    fn visit_declaration(&mut self, it: &Declaration<'a>) {
        if matches!(
            it,
            Declaration::TSTypeAliasDeclaration(_) | Declaration::TSInterfaceDeclaration(_)
        ) {
            // Skip type-only declarations because it definitely doesn't have any JSX bindings
            return;
        }
        walk_declaration(self, it);
    }

    #[inline]
    fn visit_import_declaration(&mut self, _it: &ImportDeclaration<'a>) {
        // Skip import declarations because it definitely doesn't have any JSX bindings
    }

    #[inline]
    fn visit_export_all_declaration(&mut self, _it: &ExportAllDeclaration<'a>) {
        // Skip export all declarations because it definitely doesn't have any JSX bindings
    }
}
