use oxc_allocator::{ArenaBox, ArenaVec};
use oxc_ast::ast::*;
use oxc_span::{GetSpan, Span};

use super::FunctionKind;
use crate::{
    Context, ParserConfig as Config, ParserImpl, StatementContext, diagnostics,
    lexer::Kind,
    modifiers::{Modifier, ModifierKind, ModifierKinds, Modifiers},
};

impl FunctionKind {
    pub(crate) fn is_id_required(self) -> bool {
        matches!(self, Self::Declaration | Self::TSDeclaration)
    }

    pub(crate) fn is_expression(self) -> bool {
        self == Self::Expression
    }
}

impl<'a, C: Config> ParserImpl<'a, C> {
    pub(crate) fn at_function_with_async(&mut self) -> bool {
        self.at(Kind::Function)
            || self.at(Kind::Async) && {
                let token = self.lexer.peek_token();
                token.kind() == Kind::Function && !token.is_on_new_line()
            }
    }

    pub(crate) fn parse_function_body(&mut self) -> ArenaBox<'a, FunctionBody<'a>> {
        let start = self.cur_start();
        let opening_span = self.cur_token().span();
        self.expect(Kind::LCurly);

        if self.at(Kind::RCurly) {
            // `{}`: there are no directives or statements to parse.
            self.advance(Kind::RCurly);
            let (directives, statements) = (ArenaVec::new_in(self), ArenaVec::new_in(self));
            return FunctionBody::boxed(self.end_span(start), directives, statements, self);
        }

        // Statements are never part of the binding pattern an enclosing cover list
        // may become.
        let cover_depth = std::mem::replace(&mut self.state.cover_depth, 0);

        let (directives, statements) =
            self.context(Context::Return, Context::TopLevel | Context::Decorator, |p| {
                // Only a string token can start a directive prologue
                if p.at(Kind::Str) {
                    p.parse_directives_and_statements(StatementContext::StatementList)
                } else {
                    (ArenaVec::new_in(p), p.parse_statement_list())
                }
            });

        self.state.cover_depth = cover_depth;

        self.expect_closing(Kind::RCurly, opening_span);
        FunctionBody::boxed(self.end_span(start), directives, statements, self)
    }

    pub(crate) fn parse_formal_parameters(
        &mut self,
        func_kind: FunctionKind,
        params_kind: FormalParameterKind,
    ) -> (Option<ArenaBox<'a, TSThisParameter<'a>>>, ArenaBox<'a, FormalParameters<'a>>) {
        let start = self.cur_start();
        let opening_span = self.cur_token().span();
        self.expect(Kind::LParen);
        if self.eat(Kind::RParen) {
            return (
                None,
                FormalParameters::boxed(
                    self.end_span(start),
                    params_kind,
                    ArenaVec::new_in(self),
                    None,
                    self,
                ),
            );
        }
        let this_param = if self.is_ts && self.at(Kind::This) {
            let param = self.parse_ts_this_parameter();
            if !self.at(Kind::RParen) {
                self.expect(Kind::Comma);
            }
            Some(param)
        } else {
            None
        };
        let (list, rest) = self.parse_formal_parameters_list(func_kind, opening_span);
        self.expect(Kind::RParen);
        if params_kind == FormalParameterKind::Signature {
            self.check_signature_parameters(&list);
        }

        let formal_parameters =
            FormalParameters::boxed(self.end_span(start), params_kind, list, rest, self);
        (this_param, formal_parameters)
    }

    fn check_signature_parameters(&mut self, params: &[FormalParameter<'a>]) {
        for param in params {
            if param.initializer.is_some() && !param.optional {
                self.error(diagnostics::parameter_initializer_in_signature(param.span));
            }
        }
    }

    #[expect(clippy::inline_always)]
    #[inline(always)]
    fn parse_formal_parameters_list(
        &mut self,
        func_kind: FunctionKind,
        opening_span: Span,
    ) -> (ArenaVec<'a, FormalParameter<'a>>, Option<ArenaBox<'a, FormalParameterRest<'a>>>) {
        self.parse_formal_parameters_list_after::<false>(
            func_kind,
            opening_span,
            true,
            None,
            |_| None,
        )
    }

    /// Parse a parameter list whose leading parameters were already parsed as something else.
    ///
    /// When `PARSED` is `true`, `parsed` yields those parameters in order until it returns `None`.
    /// `at_parameter_start` is `false` if the cursor is after a parameter (or after `rest`)
    /// instead of at the start of one, so that `,` or `)` comes next.
    #[expect(clippy::inline_always)]
    #[inline(always)]
    pub(super) fn parse_formal_parameters_list_after<const PARSED: bool>(
        &mut self,
        func_kind: FunctionKind,
        opening_span: Span,
        at_parameter_start: bool,
        rest: Option<ArenaBox<'a, FormalParameterRest<'a>>>,
        mut parsed: impl FnMut(&mut Self) -> Option<FormalParameter<'a>>,
    ) -> (ArenaVec<'a, FormalParameter<'a>>, Option<ArenaBox<'a, FormalParameterRest<'a>>>) {
        let mut rest = rest;
        let mut first = at_parameter_start;
        let mut has_optional = false;
        let mut has_parsed = PARSED;

        let list = self.collect_list(|p| {
            if PARSED && has_parsed {
                if let Some(param) = parsed(p) {
                    has_optional |= param.optional;
                    return Some(param);
                }
                has_parsed = false;
            }
            loop {
                let kind = p.cur_kind();
                if kind == Kind::RParen
                    || matches!(kind, Kind::Eof | Kind::Undetermined)
                    || p.fatal_error.is_some()
                {
                    return None;
                }

                if first {
                    first = false;
                } else {
                    let comma_span = p.cur_token().span();
                    if kind != Kind::Comma {
                        let error = diagnostics::expect_closing_or_separator(
                            Kind::RParen,
                            Kind::Comma,
                            kind,
                            comma_span,
                            opening_span,
                        );
                        p.set_fatal_error(error);
                        return None;
                    }
                    p.bump_any();
                    let kind = p.cur_kind();
                    if kind == Kind::RParen {
                        if rest.is_some() && !p.ctx.has_ambient() {
                            p.error(diagnostics::rest_element_trailing_comma(comma_span));
                        }
                        return None;
                    }
                }

                if let Some(r) = &rest {
                    p.set_fatal_error(diagnostics::rest_parameter_last(
                        r.type_annotation.as_ref().map_or_else(
                            || r.rest.span,
                            |type_annotation| r.rest.span.merge(type_annotation.span()),
                        ),
                    ));
                    return None;
                }

                let start = p.cur_start();
                // A parameter that starts with an identifier or a pattern has no decorators
                // or modifiers, which are all keywords or `@`.
                let param = if matches!(p.cur_kind(), Kind::Ident | Kind::LCurly | Kind::LBrack) {
                    p.parse_formal_parameter_without_modifiers(start)
                } else {
                    let decorators = p.parse_decorators();

                    if p.at(Kind::Dot3) {
                        let rest_element = p.parse_rest_element_for_formal_parameter();
                        let type_annotation = p.parse_ts_type_annotation();

                        let are_decorators_allowed = matches!(
                            func_kind,
                            FunctionKind::ClassMethod | FunctionKind::Constructor
                        ) && p.is_ts;
                        if !are_decorators_allowed {
                            for decorator in &decorators {
                                p.error(diagnostics::decorators_are_not_valid_here(decorator.span));
                            }
                        }

                        rest = Some(FormalParameterRest::boxed(
                            p.end_span(start),
                            decorators,
                            rest_element,
                            type_annotation,
                            p,
                        ));
                        continue;
                    }
                    p.parse_formal_parameter_with_decorators(func_kind, start, decorators)
                };
                if param.optional {
                    has_optional = true;
                } else if has_optional && param.initializer.is_none() {
                    p.error(diagnostics::required_parameter_after_optional_parameter(param.span));
                }
                return Some(param);
            }
        });

        (list, rest)
    }

    /// Parse a parameter that has no decorators or modifiers: `a`, `a: T = b`, `{ a }?: T`.
    fn parse_formal_parameter_without_modifiers(&mut self, start: u32) -> FormalParameter<'a> {
        let pattern = self.parse_binding_pattern();
        if matches!(self.cur_kind(), Kind::Comma | Kind::RParen) {
            return FormalParameter::new_plain(self.end_span(start), pattern, self);
        }

        let optional = self.is_ts && self.eat(Kind::Question);
        let type_annotation = self.parse_ts_type_annotation();
        let init = if self.eat(Kind::Eq) {
            let init =
                self.context_add(Context::In, ParserImpl::parse_assignment_expression_or_higher);
            if optional {
                self.error(diagnostics::a_parameter_cannot_have_question_mark_and_initializer(
                    pattern.span(),
                ));
            }
            Some(ArenaBox::new_in(init, self))
        } else {
            None
        };
        FormalParameter::new(
            self.end_span(start),
            [],
            pattern,
            type_annotation,
            init,
            optional,
            None,
            false,
            false,
            self,
        )
    }

    fn parse_formal_parameter_with_decorators(
        &mut self,
        func_kind: FunctionKind,
        start: u32,
        decorators: ArenaVec<'a, Decorator<'a>>,
    ) -> FormalParameter<'a> {
        let modifiers = self.parse_modifiers(false, false);
        if self.is_ts {
            let allowed_modifiers = if func_kind == FunctionKind::Constructor {
                ModifierKinds::new([
                    ModifierKind::Public,
                    ModifierKind::Private,
                    ModifierKind::Protected,
                    ModifierKind::Override,
                    ModifierKind::Readonly,
                ])
            } else {
                ModifierKinds::none()
            };
            self.verify_modifiers(
                &modifiers,
                allowed_modifiers,
                true,
                diagnostics::cannot_appear_on_a_parameter,
            );
        } else {
            self.verify_modifiers(
                &modifiers,
                ModifierKinds::none(),
                true,
                diagnostics::parameter_modifiers_in_ts,
            );
        }
        let pattern = self.parse_binding_pattern();

        let optional = self.is_ts && self.eat(Kind::Question);
        let type_annotation = self.parse_ts_type_annotation();

        // Now parse the initializer if present
        let init = if self.eat(Kind::Eq) {
            let init =
                self.context_add(Context::In, ParserImpl::parse_assignment_expression_or_higher);
            if optional {
                self.error(diagnostics::a_parameter_cannot_have_question_mark_and_initializer(
                    pattern.span(),
                ));
            }
            Some(ArenaBox::new_in(init, self))
        } else {
            None
        };

        let is_parameter_property = modifiers.contains_accessibility()
            || modifiers.contains_readonly()
            || modifiers.contains_override();
        if is_parameter_property {
            if let Some(ident) = pattern.get_binding_identifier() {
                if func_kind == FunctionKind::Constructor && ident.name == "constructor" {
                    self.error(diagnostics::constructor_cannot_be_parameter_property_name(
                        ident.span,
                    ));
                }
            } else {
                self.error(diagnostics::parameter_property_cannot_be_binding_pattern(Span::new(
                    start,
                    self.prev_token_end,
                )));
            }
        }

        let are_decorators_allowed =
            matches!(func_kind, FunctionKind::ClassMethod | FunctionKind::Constructor)
                && self.is_ts;
        if !are_decorators_allowed {
            for decorator in &decorators {
                self.error(diagnostics::decorators_are_not_valid_here(decorator.span));
            }
        }
        FormalParameter::new(
            self.end_span(start),
            decorators,
            pattern,
            type_annotation,
            init,
            optional,
            modifiers.accessibility(),
            modifiers.contains_readonly(),
            modifiers.contains_override(),
            self,
        )
    }

    pub(crate) fn parse_function(
        &mut self,
        start: u32,
        id: Option<BindingIdentifier<'a>>,
        r#async: bool,
        generator: Option<u32>,
        func_kind: FunctionKind,
        param_kind: FormalParameterKind,
        modifiers: &Modifiers,
    ) -> ArenaBox<'a, Function<'a>> {
        let ctx = self.ctx;
        // `new.target` is allowed in a function's parameters and body (but not arrow
        // functions, which are parsed via `parse_function_body` directly). Neither is at
        // the top level, so `await` in them is not top-level `await`.
        self.ctx = self
            .ctx
            .and_in(true)
            .and_await(r#async)
            .and_yield(generator.is_some())
            .and_new_target(true)
            .and_top_level(false);
        let type_parameters = self.parse_ts_type_parameters();
        let (this_param, params) = self.parse_formal_parameters(func_kind, param_kind);
        let return_type = if self.is_ts { self.parse_ts_return_type_annotation() } else { None };
        let body = if self.at(Kind::LCurly) || func_kind == FunctionKind::Expression {
            Some(self.parse_function_body())
        } else {
            None
        };
        self.ctx = ctx;
        if (!self.is_ts || matches!(func_kind, FunctionKind::ObjectMethod)) && body.is_none() {
            return self.fatal_error(diagnostics::expect_function_body(self.end_span(start)));
        }
        if body.is_none() {
            self.check_signature_parameters(&params.items);
            // Only class members allow parameter decorators, and only on implementations.
            if matches!(func_kind, FunctionKind::ClassMethod | FunctionKind::Constructor) {
                let decorators = params
                    .items
                    .iter()
                    .map(|param| &param.decorators)
                    .chain(params.rest.iter().map(|rest| &rest.decorators));
                for decorator in decorators.flatten() {
                    self.error(diagnostics::decorators_are_not_valid_here(decorator.span));
                }
            }
        }
        let function_type = match func_kind {
            FunctionKind::Declaration | FunctionKind::DefaultExport => {
                if body.is_none() {
                    FunctionType::TSDeclareFunction
                } else {
                    FunctionType::FunctionDeclaration
                }
            }
            FunctionKind::Expression
            | FunctionKind::ClassMethod
            | FunctionKind::Constructor
            | FunctionKind::ObjectMethod => {
                if body.is_none() {
                    FunctionType::TSEmptyBodyFunctionExpression
                } else {
                    FunctionType::FunctionExpression
                }
            }
            FunctionKind::TSDeclaration => FunctionType::TSDeclareFunction,
        };

        if FunctionType::TSDeclareFunction == function_type
            || FunctionType::TSEmptyBodyFunctionExpression == function_type
        {
            self.asi();
        }

        // A function declaration's implementation (body) cannot be declared in an ambient context,
        // whether the ambient context comes from the function's own `declare` modifier or is
        // inherited from an enclosing `declare module`/`declare namespace` or a `.d.ts` file
        // (TS1183). Class methods are checked separately in `check_method_definition`, so they are
        // excluded here to avoid a duplicate diagnostic.
        if ctx.has_ambient()
            && matches!(
                func_kind,
                FunctionKind::Declaration
                    | FunctionKind::DefaultExport
                    | FunctionKind::TSDeclaration
            )
        {
            if r#async {
                // Plain and default-exported async declarations consume `async` before
                // parsing the function and don't include it in the modifier list.
                let modifier = modifiers
                    .get(ModifierKind::Async)
                    .unwrap_or_else(|| Modifier::new(start, ModifierKind::Async));
                self.error(diagnostics::modifier_cannot_be_used_in_ambient_context(
                    modifier.span(),
                    ModifierKind::Async,
                ));
            }
            if let Some(body) = &body {
                self.error(diagnostics::implementation_in_ambient(Span::empty(body.span.start)));
            }
        }

        if let Some(generator) = generator {
            if ctx.has_ambient() {
                self.error(diagnostics::generator_in_ambient_context(self.end_span(generator)));
            } else if body.is_none() {
                self.error(diagnostics::overload_signature_generator(
                    self.end_span(start.min(generator)),
                ));
            }
        }
        self.verify_modifiers(
            modifiers,
            ModifierKinds::new([ModifierKind::Declare, ModifierKind::Async]),
            true,
            diagnostics::modifier_cannot_be_used_here,
        );

        Function::boxed(
            self.end_span(start),
            function_type,
            id,
            generator.is_some(),
            r#async,
            modifiers.contains_declare(),
            type_parameters,
            this_param,
            params,
            return_type,
            body,
            self,
        )
    }

    /// [Function Declaration](https://tc39.es/ecma262/#prod-FunctionDeclaration)
    pub(crate) fn parse_function_declaration(
        &mut self,
        start: u32,
        r#async: bool,
        stmt_ctx: StatementContext,
    ) -> Statement<'a> {
        let func_kind = FunctionKind::Declaration;
        let decl = self.parse_function_impl(start, r#async, func_kind);
        if stmt_ctx.is_single_statement() {
            if decl.r#async {
                self.error(diagnostics::async_function_declaration(Span::new(
                    decl.span.start,
                    decl.params.span.end,
                )));
            } else if decl.generator {
                self.error(diagnostics::generator_function_declaration(Span::new(
                    decl.span.start,
                    decl.params.span.end,
                )));
            }
        }
        Statement::FunctionDeclaration(decl)
    }

    /// Parse function implementation in Javascript, cursor
    /// at `function` or `async function`
    pub(crate) fn parse_function_impl(
        &mut self,
        start: u32,
        r#async: bool,
        func_kind: FunctionKind,
    ) -> ArenaBox<'a, Function<'a>> {
        self.expect(Kind::Function);
        let generator = self.eat(Kind::Star).then_some(self.prev_token_end - 1);
        let id = self.parse_function_id(func_kind, r#async, generator.is_some());
        self.parse_function(
            start,
            id,
            r#async,
            generator,
            func_kind,
            FormalParameterKind::FormalParameter,
            &Modifiers::empty(),
        )
    }

    /// Parse function implementation in Typescript, cursor
    /// at `function`
    pub(crate) fn parse_ts_function_impl(
        &mut self,
        start: u32,
        func_kind: FunctionKind,
        modifiers: &Modifiers,
    ) -> ArenaBox<'a, Function<'a>> {
        let r#async = modifiers.contains(ModifierKind::Async);
        self.expect(Kind::Function);
        let generator = self.eat(Kind::Star).then_some(self.prev_token_end - 1);
        let id = self.parse_function_id(func_kind, r#async, generator.is_some());
        self.parse_function(
            start,
            id,
            r#async,
            generator,
            func_kind,
            FormalParameterKind::FormalParameter,
            modifiers,
        )
    }

    /// [Function Expression](https://tc39.es/ecma262/#prod-FunctionExpression)
    pub(crate) fn parse_function_expression(
        &mut self,
        start: u32,
        r#async: bool,
    ) -> Expression<'a> {
        let function = self.parse_function_impl(start, r#async, FunctionKind::Expression);
        Expression::FunctionExpression(function)
    }

    /// Section 15.4 Method Definitions
    /// `ClassElementName` ( `UniqueFormalParameters` ) { `FunctionBody` }
    /// * `GeneratorMethod`
    ///   * `ClassElementName`
    /// * `AsyncMethod`
    ///   async `ClassElementName`
    /// * `AsyncGeneratorMethod`
    ///   async * `ClassElementName`
    pub(crate) fn parse_method(
        &mut self,
        r#async: bool,
        generator: Option<u32>,
        func_kind: FunctionKind,
    ) -> ArenaBox<'a, Function<'a>> {
        let start = self.cur_start();
        self.parse_function(
            start,
            None,
            r#async,
            generator,
            func_kind,
            FormalParameterKind::UniqueFormalParameters,
            &Modifiers::empty(),
        )
    }

    /// Section 15.5 Yield Expression
    /// yield
    /// yield [no `LineTerminator` here] `AssignmentExpression`
    /// yield [no `LineTerminator` here] * `AssignmentExpression`
    pub(crate) fn parse_yield_expression(&mut self) -> Expression<'a> {
        let start = self.cur_start();
        self.bump_any(); // advance `yield`

        let has_yield = self.ctx.has_yield();
        if !has_yield {
            self.error(diagnostics::yield_expression(Span::sized(start, 5)));
        }

        let mut delegate = false;
        let mut argument = None;

        if !self.cur_token().is_on_new_line() {
            delegate = self.eat(Kind::Star);
            let not_assignment_expr = matches!(
                self.cur_kind(),
                Kind::Semicolon
                    | Kind::Eof
                    | Kind::RCurly
                    | Kind::RParen
                    | Kind::RBrack
                    | Kind::Colon
                    | Kind::Comma
            ) || (self.at(Kind::In) && !self.ctx.has_in());
            if !not_assignment_expr || delegate {
                self.ctx = self.ctx.and_yield(true);
                argument = Some(self.parse_assignment_expression_or_higher());
                self.ctx = self.ctx.and_yield(has_yield);
            }
        }

        Expression::new_yield_expression(self.end_span(start), delegate, argument, self)
    }

    // id: None - for AnonymousDefaultExportedFunctionDeclaration
    pub(crate) fn parse_function_id(
        &mut self,
        func_kind: FunctionKind,
        r#async: bool,
        generator: bool,
    ) -> Option<BindingIdentifier<'a>> {
        let kind = self.cur_kind();
        if kind == Kind::Ident {
            return Some(self.parse_plain_binding_identifier());
        }
        if kind.is_binding_identifier() {
            let mut ctx = self.ctx;
            if func_kind.is_expression() {
                ctx = ctx.and_await(r#async).and_yield(generator);
            }
            self.check_identifier(kind, ctx);

            let (span, name) = self.parse_identifier_kind(Kind::Ident);
            Some(BindingIdentifier::new(span, name, self))
        } else {
            if func_kind.is_id_required() {
                if kind == Kind::LParen || (kind == Kind::LAngle && self.is_ts) {
                    self.error(diagnostics::expect_function_name(self.cur_token().span()));
                } else if kind.is_reserved_keyword() {
                    self.expect_without_advance(Kind::Ident);
                }
            }

            None
        }
    }
}
