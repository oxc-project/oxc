use oxc_allocator::{ArenaBox, ArenaVec};
use oxc_ast::ast::*;
use oxc_data_structures::buffered_vec::BufferedVec;
use oxc_span::{GetSpan, SPAN, Span};
use oxc_str::Ident;
use oxc_syntax::operator::UnaryOperator;

use crate::{
    Context, ParserConfig as Config, ParserImpl, diagnostics,
    lexer::{Kind, Token},
    modifiers::{ModifierKind, ModifierKinds, Modifiers},
};

use super::{
    super::js::{FunctionKind, kind_to_precedence},
    statement::CallOrConstructorSignature,
    type_arguments::{TYPE_ARGUMENT_LOOKAHEAD_DEPTH, TypeArgumentFailure},
};

/// Type keywords which can also be the first part of a qualified name, e.g. `string.X`.
#[inline]
fn is_keyword_type(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Any
            | Kind::Unknown
            | Kind::String
            | Kind::Number
            | Kind::BigInt
            | Kind::Symbol
            | Kind::Boolean
            | Kind::Undefined
            | Kind::Never
            | Kind::Object
    )
}

impl<'a, C: Config> ParserImpl<'a, C> {
    pub(crate) fn parse_ts_type(&mut self) -> TSType<'a> {
        self.context_remove(Context::Await | Context::Yield, |p| {
            // A name or type keyword cannot start a function type, a type operator,
            // or a leading `|` or `&`. Parse the primary type directly, then handle
            // postfixes, intersections, unions and conditional types as usual.
            if p.at(Kind::Ident) {
                let (span, name) = p.parse_identifier_kind(Kind::Ident);
                return p.parse_ts_type_from_identifier(span, name);
            }
            if is_keyword_type(p.cur_kind()) {
                let start = p.cur_start();
                let ty = p.context_remove(Context::DisallowConditionalTypes, |p| {
                    let ty = p.parse_keyword_type();
                    p.parse_postfix_type_rest(start, ty)
                });
                return p.parse_ts_type_after_postfix(start, ty);
            }
            if p.is_start_of_function_type_or_constructor_type() {
                return p.parse_function_or_constructor_type();
            }
            let start = p.cur_start();
            let ty = p.parse_union_type_or_higher();
            p.parse_conditional_type(start, ty)
        })
    }

    #[inline]
    fn parse_conditional_type(&mut self, start: u32, ty: TSType<'a>) -> TSType<'a> {
        if self.at(Kind::Extends)
            && !self.ctx.has_disallow_conditional_types()
            && !self.cur_token().is_on_new_line()
        {
            self.advance(Kind::Extends);
            let extends_type =
                self.context_add(Context::DisallowConditionalTypes, Self::parse_ts_type);
            let question_span = self.token.span();
            self.expect(Kind::Question);
            let true_type =
                self.context_remove(Context::DisallowConditionalTypes, Self::parse_ts_type);
            self.expect_conditional_alternative(question_span);
            let false_type =
                self.context_remove(Context::DisallowConditionalTypes, Self::parse_ts_type);
            return TSType::new_ts_conditional_type(
                self.end_span(start),
                ty,
                extends_type,
                true_type,
                false_type,
                self,
            );
        }
        ty
    }

    fn parse_function_or_constructor_type(&mut self) -> TSType<'a> {
        let start = self.cur_start();
        let r#abstract = self.eat(Kind::Abstract);
        let is_constructor_type = self.eat(Kind::New);
        let type_parameters = self.parse_ts_type_parameters();
        let (this_param, params) = self.context_remove(Context::DisallowConditionalTypes, |p| {
            p.parse_formal_parameters(FunctionKind::Declaration, FormalParameterKind::Signature)
        });
        let return_type = {
            let return_type_start = self.cur_start();
            let return_type = self.parse_return_type(Kind::Arrow);
            TSTypeAnnotation::boxed(self.end_span(return_type_start), return_type, self)
        };

        let span = self.end_span(start);
        if is_constructor_type {
            if let Some(this_param) = &this_param {
                // type Foo = new (this: number) => any;
                self.error(diagnostics::ts_constructor_this_parameter(this_param.span));
                self.unassign_comments(this_param.span);
            }
            TSType::new_ts_constructor_type(
                span,
                r#abstract,
                type_parameters,
                params,
                return_type,
                self,
            )
        } else {
            TSType::new_ts_function_type(
                span,
                type_parameters,
                this_param,
                params,
                return_type,
                self,
            )
        }
    }

    fn is_start_of_function_type_or_constructor_type(&mut self) -> bool {
        match self.cur_kind() {
            Kind::LAngle | Kind::New => true,
            Kind::Abstract => self.lexer.peek_token().kind() == Kind::New,
            Kind::LParen => {
                // Ordinary parameter names need only token lookahead. Patterns and modifiers
                // still use the parser below, including its error checks.
                let checkpoint = self.lexer.checkpoint();
                let second = self.lexer.next_token().kind();
                let simple = if matches!(second, Kind::RParen | Kind::Dot3) {
                    Some(true)
                } else if (second.is_binding_identifier() && !second.is_modifier_kind())
                    || second == Kind::This
                {
                    let third = self.lexer.next_token().kind();
                    Some(
                        matches!(third, Kind::Colon | Kind::Comma | Kind::Question | Kind::Eq)
                            || (third == Kind::RParen
                                && self.lexer.next_token().kind() == Kind::Arrow),
                    )
                } else {
                    None
                };
                self.lexer.rewind(checkpoint);
                if let Some(is_function) = simple {
                    return is_function;
                }
                let checkpoint = self.checkpoint();
                self.bump_any();

                if self.skip_parameter_start() {
                    // ( xxx :
                    // ( xxx ,
                    // ( xxx ?
                    // ( xxx =
                    if matches!(
                        self.cur_kind(),
                        Kind::Colon | Kind::Comma | Kind::Question | Kind::Eq
                    ) {
                        self.rewind(checkpoint);
                        return true;
                    }
                    // ( xxx ) =>
                    if self.eat(Kind::RParen) && self.at(Kind::Arrow) {
                        self.rewind(checkpoint);
                        return true;
                    }
                }

                self.rewind(checkpoint);
                false
            }
            _ => false,
        }
    }

    fn skip_parameter_start(&mut self) -> bool {
        // Skip modifiers
        if self.cur_kind().is_modifier_kind() {
            self.parse_modifiers(false, false);
        }
        let kind = self.cur_kind();
        if kind.is_binding_identifier() || kind == Kind::This {
            self.bump_any();
            return true;
        }
        if matches!(kind, Kind::LBrack | Kind::LCurly) {
            let errors_count = self.errors_count();
            self.parse_binding_pattern();
            if !self.has_fatal_error() && errors_count == self.errors_count() {
                return true;
            }
        }
        false
    }

    pub(crate) fn parse_ts_type_parameters(
        &mut self,
    ) -> Option<ArenaBox<'a, TSTypeParameterDeclaration<'a>>> {
        self.parse_ts_type_parameters_impl(false).0
    }

    pub(crate) fn parse_ts_type_parameters_with_variance(
        &mut self,
    ) -> Option<ArenaBox<'a, TSTypeParameterDeclaration<'a>>> {
        self.parse_ts_type_parameters_impl(true).0
    }

    /// Parse TypeScript type parameters and return whether there was a trailing comma.
    /// Used for arrow functions to check for TS7060 (JSX-like type parameters in .mts/.cts).
    pub(crate) fn parse_ts_type_parameters_with_trailing_comma(
        &mut self,
    ) -> (Option<ArenaBox<'a, TSTypeParameterDeclaration<'a>>>, bool) {
        self.parse_ts_type_parameters_impl(false)
    }

    #[inline]
    fn parse_ts_type_parameters_impl(
        &mut self,
        allow_variance: bool,
    ) -> (Option<ArenaBox<'a, TSTypeParameterDeclaration<'a>>>, bool) {
        if !self.is_ts || !self.at(Kind::LAngle) {
            return (None, false);
        }
        self.parse_ts_type_parameters_worker(allow_variance)
    }

    fn parse_ts_type_parameters_worker(
        &mut self,
        allow_variance: bool,
    ) -> (Option<ArenaBox<'a, TSTypeParameterDeclaration<'a>>>, bool) {
        let start = self.cur_start();
        let opening_span = self.cur_token().span();
        self.advance(Kind::LAngle);
        let (params, trailing_comma) =
            self.parse_delimited_list(Kind::RAngle, Kind::Comma, opening_span, |p| {
                p.parse_ts_type_parameter(allow_variance)
            });
        self.expect(Kind::RAngle);
        let span = self.end_span(start);
        if params.is_empty() {
            self.error(diagnostics::ts_empty_type_parameter_list(span));
        }
        (Some(TSTypeParameterDeclaration::boxed(span, params, self)), trailing_comma.is_some())
    }

    pub(crate) fn parse_ts_implements_clause(&mut self) -> ArenaVec<'a, TSClassImplements<'a>> {
        self.expect(Kind::Implements);
        let mut first = Some(self.parse_ts_implement_name());
        self.collect_list(|p| {
            first.take().or_else(|| p.eat(Kind::Comma).then(|| p.parse_ts_implement_name()))
        })
    }

    fn parse_ts_type_parameter(&mut self, allow_variance: bool) -> TSTypeParameter<'a> {
        let start = self.cur_start();

        let modifiers = self.parse_modifiers(true, false);
        let allowed_modifiers = if allow_variance {
            ModifierKinds::new([ModifierKind::In, ModifierKind::Out, ModifierKind::Const])
        } else {
            ModifierKinds::new([ModifierKind::Const])
        };
        self.verify_modifiers(
            &modifiers,
            allowed_modifiers,
            false,
            |modifier, allowed| match modifier.kind {
                ModifierKind::In | ModifierKind::Out => {
                    diagnostics::can_only_appear_on_a_type_parameter_of_a_class_interface_or_type_alias(
                        modifier.kind,
                        modifier.span(),
                    )
                }
                _ => diagnostics::cannot_appear_on_a_type_parameter(modifier, allowed),
            },
        );

        let name = self.parse_ts_type_binding_identifier("Type parameter");
        let constraint = self.parse_ts_type_constraint();
        let default = self.parse_ts_default_type();

        TSTypeParameter::new(
            self.end_span(start),
            name,
            constraint,
            default,
            modifiers.contains(ModifierKind::In),
            modifiers.contains(ModifierKind::Out),
            modifiers.contains(ModifierKind::Const),
            self,
        )
    }

    fn parse_intersection_type_or_higher(&mut self) -> TSType<'a> {
        self.parse_union_type_or_intersection_type(Kind::Amp, Self::parse_type_operator_or_higher)
    }

    fn parse_union_type_or_higher(&mut self) -> TSType<'a> {
        self.parse_union_type_or_intersection_type(
            Kind::Pipe,
            Self::parse_intersection_type_or_higher,
        )
    }

    fn parse_union_type_or_intersection_type<F>(
        &mut self,
        kind: Kind,
        parse_constituent_type: F,
    ) -> TSType<'a>
    where
        F: Fn(&mut Self) -> TSType<'a>,
    {
        let start = self.cur_start();
        let has_leading_operator = self.eat(kind);
        let ty = parse_constituent_type(self);
        if !self.at(kind) && !has_leading_operator {
            return ty;
        }
        self.parse_union_type_or_intersection_type_rest(start, ty, kind, parse_constituent_type)
    }

    fn parse_union_type_or_intersection_type_rest<F>(
        &mut self,
        start: u32,
        ty: TSType<'a>,
        kind: Kind,
        parse_constituent_type: F,
    ) -> TSType<'a>
    where
        F: Fn(&mut Self) -> TSType<'a>,
    {
        let mut first = Some(ty);
        let types = self.collect_list(|p| {
            first.take().or_else(|| p.eat(kind).then(|| parse_constituent_type(p)))
        });
        let span = self.end_span(start);
        match kind {
            Kind::Pipe => TSType::new_ts_union_type(span, types, self),
            Kind::Amp => TSType::new_ts_intersection_type(span, types, self),
            _ => unreachable!(),
        }
    }

    fn parse_type_operator_or_higher(&mut self) -> TSType<'a> {
        let token = self.cur_token();
        if !matches!(token.kind(), Kind::KeyOf | Kind::Unique | Kind::Readonly | Kind::Infer)
            // Escaped keywords are valid identifiers in qualified type names, and `bump_any()`
            // would report an escaped-keyword error while `token_source()` returns raw text.
            || (token.escaped() && self.lexer.peek_token().kind() == Kind::Dot)
        {
            return self.context_remove(
                Context::DisallowConditionalTypes,
                Self::parse_postfix_type_or_higher,
            );
        }
        let span = token.span();
        self.bump_any();
        if self.at(Kind::Dot) {
            return self.context_remove(Context::DisallowConditionalTypes, |p| {
                let ident = p.ident(p.token_source(&token));
                let name = TSTypeName::new_identifier_reference(span, ident, p);
                let name = p.parse_ts_qualified_type_name(span.start, name);
                let ty = p.parse_type_reference_with_name(span.start, name);
                p.parse_postfix_type_rest(span.start, ty)
            });
        }
        match token.kind() {
            Kind::KeyOf => self.parse_type_operator(span, TSTypeOperatorOperator::Keyof),
            Kind::Unique => self.parse_type_operator(span, TSTypeOperatorOperator::Unique),
            Kind::Readonly => self.parse_type_operator(span, TSTypeOperatorOperator::Readonly),
            Kind::Infer => self.parse_infer_type(span.start),
            _ => unreachable!(),
        }
    }

    fn parse_type_operator(
        &mut self,
        operator_span: Span,
        operator: TSTypeOperatorOperator,
    ) -> TSType<'a> {
        let ty = self.parse_type_operator_or_higher();
        if operator == TSTypeOperatorOperator::Readonly
            && !matches!(ty, TSType::TSArrayType(_))
            && !matches!(ty, TSType::TSTupleType(_))
        {
            self.error(diagnostics::readonly_in_array_or_tuple_type(operator_span));
        }
        TSType::new_ts_type_operator_type(self.end_span(operator_span.start), operator, ty, self)
    }

    fn parse_infer_type(&mut self, start: u32) -> TSType<'a> {
        let type_parameter = self.parse_type_parameter_of_infer_type();
        TSType::new_ts_infer_type(self.end_span(start), type_parameter, self)
    }

    fn parse_type_parameter_of_infer_type(&mut self) -> ArenaBox<'a, TSTypeParameter<'a>> {
        let start = self.cur_start();
        let name = self.parse_ts_type_binding_identifier("Type parameter");
        let constraint = self.parse_constraint_of_infer_type();
        let span = self.end_span(start);

        TSTypeParameter::boxed(span, name, constraint, None, false, false, false, self)
    }

    /// Parse the `extends U` constraint of an `infer T extends U` type.
    ///
    /// Returns `None` when:
    ///
    ///   * the current token is not `extends`, or
    ///   * we're in a conditional-type-allowed context and the constraint
    ///     we'd have parsed is followed by `?`, meaning `extends` actually
    ///     belongs to an enclosing conditional (`infer T extends U ? A : B`).
    ///     In this case the parsed constraint is rewound.
    fn parse_constraint_of_infer_type(&mut self) -> Option<TSType<'a>> {
        if !self.at(Kind::Extends) {
            return None;
        }
        // When conditional types are already disallowed by the enclosing context — the normal case,
        // since `infer` lives in a conditional's `extends` clause which is parsed with
        // `DisallowConditionalTypes` — a trailing `?` cannot reinterpret `extends` as a conditional.
        // The constraint is then unambiguous, so parse it without a checkpoint/rewind.
        if self.ctx.has_disallow_conditional_types() {
            self.bump_any();
            return Some(self.parse_ts_type());
        }
        let checkpoint = self.checkpoint();
        self.bump_any();
        let constraint = self.context_add(Context::DisallowConditionalTypes, Self::parse_ts_type);
        if self.at(Kind::Question) {
            self.rewind(checkpoint);
            None
        } else {
            Some(constraint)
        }
    }

    fn parse_postfix_type_or_higher(&mut self) -> TSType<'a> {
        let start = self.cur_start();
        let ty = self.parse_non_array_type();
        self.parse_postfix_type_rest(start, ty)
    }

    #[inline] // Most types have no postfix. Avoid a call for those.
    fn parse_postfix_type_rest(&mut self, start: u32, ty: TSType<'a>) -> TSType<'a> {
        if matches!(self.cur_kind(), Kind::LBrack | Kind::Question | Kind::Bang) {
            self.parse_postfix_type_rest_impl(start, ty)
        } else {
            ty
        }
    }

    fn parse_postfix_type_rest_impl(&mut self, start: u32, mut ty: TSType<'a>) -> TSType<'a> {
        while !self.cur_token().is_on_new_line() {
            match self.cur_kind() {
                Kind::Bang => {
                    self.bump_any();
                    ty = TSType::new_js_doc_non_nullable_type(
                        self.end_span(start),
                        ty,
                        /* postfix */ true,
                        self,
                    );
                }
                Kind::Question => {
                    // If next token is start of a type we have a conditional type
                    if self.lookahead(|p| {
                        p.bump_any();
                        p.is_start_of_type()
                    }) {
                        return ty;
                    }
                    self.bump_any();
                    ty = TSType::new_js_doc_nullable_type(
                        self.end_span(start),
                        ty,
                        /* postfix */ true,
                        self,
                    );
                }
                Kind::LBrack => {
                    self.bump_any();
                    if self.eat(Kind::RBrack) {
                        ty = TSType::new_ts_array_type(self.end_span(start), ty, self);
                    } else if self.is_start_of_type() {
                        let index_type = self.parse_ts_type();
                        self.expect(Kind::RBrack);
                        ty = TSType::new_ts_indexed_access_type(
                            self.end_span(start),
                            ty,
                            index_type,
                            self,
                        );
                    } else {
                        self.expect(Kind::RBrack);
                        ty = TSType::new_ts_array_type(self.end_span(start), ty, self);
                    }
                }
                _ => return ty,
            }
        }
        ty
    }

    fn parse_non_array_type(&mut self) -> TSType<'a> {
        match self.cur_kind() {
            kind if is_keyword_type(kind) => self.parse_keyword_type(),
            // Parse `null` as `TSNullKeyword` instead of null literal to align with typescript eslint.
            // Unlike the keywords above, it cannot begin a qualified name: `null.x`.
            Kind::Null => {
                let span = self.cur_token().span();
                self.bump_any();
                TSType::new_ts_null_keyword(span, self)
            }
            // TODO: js doc types: `JSDocAllType`, `JSDocFunctionType`
            // Kind::StarEq => {
            // scanner.reScanAsteriskEqualsToken();
            // falls through
            // }
            // Kind::Star => {
            // return parseJSDocAllType();
            // }
            // case SyntaxKind.QuestionQuestionToken:
            // // If there is '??', treat it as prefix-'?' in JSDoc type.
            // scanner.reScanQuestionToken();
            // // falls through
            // case SyntaxKind.FunctionKeyword:
            // return parseJSDocFunctionType();
            Kind::Question => self.parse_js_doc_unknown_or_nullable_type(),
            Kind::Bang => self.parse_js_doc_non_nullable_type(),
            Kind::Str | Kind::True | Kind::False => self.parse_literal_type(),
            kind if kind.is_number() => self.parse_literal_type(),
            Kind::NoSubstitutionTemplate => {
                let start = self.cur_start();
                let literal = self.parse_template_literal(false);
                let span = self.end_span(start);
                TSType::new_ts_literal_type(
                    span,
                    TSLiteral::TemplateLiteral(self.alloc(literal)),
                    self,
                )
            }
            Kind::Minus => {
                let minus_start = self.cur_start();
                if self.eat_if_next(|next| next.kind().is_number()) {
                    self.parse_literal_type_negative(minus_start)
                } else {
                    self.parse_type_reference()
                }
            }
            Kind::Void => {
                let start = self.cur_start();
                self.bump_any();
                TSType::new_ts_void_keyword(self.end_span(start), self)
            }
            Kind::This => {
                let start = self.cur_start();
                self.bump_any(); // bump `this`
                let this_type = TSThisType::boxed(self.end_span(start), self);
                if self.at(Kind::Is) && !self.cur_token().is_on_new_line() {
                    self.parse_this_type_predicate(start, this_type)
                } else {
                    TSType::TSThisType(this_type)
                }
            }
            Kind::Typeof => self.parse_type_query(),
            Kind::LCurly => {
                let opening_span = self.cur_token().span();
                self.bump_any();
                if self.is_start_of_mapped_type() {
                    self.parse_mapped_type(opening_span.start)
                } else {
                    self.parse_type_literal(opening_span)
                }
            }
            Kind::LBrack => self.parse_tuple_type(),
            Kind::LParen => self.parse_parenthesized_type(),
            Kind::Import => TSType::TSImportType(self.parse_ts_import_type()),
            Kind::Asserts => {
                let asserts_start = self.cur_start();
                if self
                    .eat_if_next(|next| next.kind().is_identifier_name() && !next.is_on_new_line())
                {
                    self.parse_asserts_type_predicate(asserts_start)
                } else {
                    self.parse_type_reference()
                }
            }
            Kind::TemplateHead => self.parse_template_type(),
            _ => self.parse_type_reference(),
        }
    }

    fn parse_keyword_type(&mut self) -> TSType<'a> {
        let token = self.cur_token();
        // Escaped keywords are allowed as the first part of a qualified type name,
        // but not as keyword types. Keep lookahead only for this uncommon case.
        if token.escaped() && self.lexer.peek_token().kind() == Kind::Dot {
            return self.parse_type_reference();
        }
        self.bump_any();
        self.parse_keyword_type_after_token(token)
    }

    #[inline]
    fn parse_keyword_type_after_token(&mut self, token: Token) -> TSType<'a> {
        let span = token.span();
        // A keyword and a qualified name both consume the first token, so decide
        // between them afterwards instead of lexing the following token twice.
        if self.at(Kind::Dot) {
            let ident = self.ident(self.token_source(&token));
            let name = TSTypeName::new_identifier_reference(span, ident, self);
            let name = self.parse_ts_qualified_type_name(span.start, name);
            return self.parse_type_reference_with_name(span.start, name);
        }
        match token.kind() {
            Kind::Any => TSType::new_ts_any_keyword(span, self),
            Kind::BigInt => TSType::new_ts_big_int_keyword(span, self),
            Kind::Boolean => TSType::new_ts_boolean_keyword(span, self),
            Kind::Never => TSType::new_ts_never_keyword(span, self),
            Kind::Number => TSType::new_ts_number_keyword(span, self),
            Kind::Object => TSType::new_ts_object_keyword(span, self),
            Kind::String => TSType::new_ts_string_keyword(span, self),
            Kind::Symbol => TSType::new_ts_symbol_keyword(span, self),
            Kind::Undefined => TSType::new_ts_undefined_keyword(span, self),
            Kind::Unknown => TSType::new_ts_unknown_keyword(span, self),
            _ => unreachable!(),
        }
    }

    fn is_start_of_type(&mut self) -> bool {
        match self.cur_kind() {
            kind if kind.is_number() => true,
            Kind::Any
            | Kind::Unknown
            | Kind::String
            | Kind::Number
            | Kind::BigInt
            | Kind::Boolean
            | Kind::Readonly
            | Kind::Symbol
            | Kind::Unique
            | Kind::Void
            | Kind::Undefined
            | Kind::Null
            | Kind::This
            | Kind::Typeof
            | Kind::Never
            | Kind::LCurly
            | Kind::LBrack
            | Kind::LAngle
            | Kind::Pipe
            | Kind::Amp
            | Kind::New
            | Kind::Str
            | Kind::True
            | Kind::False
            | Kind::Object
            | Kind::Star
            | Kind::Question
            | Kind::Bang
            | Kind::Dot3
            | Kind::Infer
            | Kind::Import
            | Kind::Asserts
            | Kind::NoSubstitutionTemplate
            | Kind::TemplateHead
            | Kind::Await
            | Kind::Yield
            | Kind::Function => true,
            Kind::Minus => self.lexer.peek_token().kind().is_number(),
            Kind::LParen => self.lookahead(Self::is_start_of_parenthesized_or_function_type),
            kind => kind.is_identifier(),
        }
    }

    fn is_start_of_mapped_type(&mut self) -> bool {
        match self.cur_kind() {
            Kind::Plus | Kind::Minus => self.lexer.peek_token().kind() == Kind::Readonly,
            Kind::Readonly => {
                let checkpoint = self.lexer.checkpoint();
                let is_mapped = self.lexer.next_token().kind() == Kind::LBrack
                    && self.lexer.next_token().kind().is_binding_identifier()
                    && self.lexer.next_token().kind() == Kind::In;
                self.lexer.rewind(checkpoint);
                is_mapped
            }
            Kind::LBrack => {
                let checkpoint = self.lexer.checkpoint();
                let is_mapped = self.lexer.next_token().kind().is_binding_identifier()
                    && self.lexer.next_token().kind() == Kind::In;
                self.lexer.rewind(checkpoint);
                is_mapped
            }
            _ => false,
        }
    }

    fn is_start_of_parenthesized_or_function_type(&mut self) -> bool {
        self.bump_any();
        let kind = self.cur_kind();
        kind == Kind::RParen
            || kind.is_binding_identifier_or_private_identifier_or_pattern()
            || kind.is_modifier_kind()
            || kind == Kind::At
            || self.is_start_of_type()
    }

    fn parse_mapped_type(&mut self, start: u32) -> TSType<'a> {
        let mut readonly = None;
        if self.eat(Kind::Readonly) {
            readonly = Some(TSMappedTypeModifierOperator::True);
        } else if self.eat(Kind::Plus) && self.eat(Kind::Readonly) {
            readonly = Some(TSMappedTypeModifierOperator::Plus);
        } else if self.eat(Kind::Minus) && self.eat(Kind::Readonly) {
            readonly = Some(TSMappedTypeModifierOperator::Minus);
        }

        self.expect(Kind::LBrack);
        if !self.cur_kind().is_identifier_name() {
            return self.unexpected();
        }
        let key = self.parse_binding_identifier();
        self.expect(Kind::In);
        let constraint = self.parse_ts_type();

        let name_type = if self.eat(Kind::As) { Some(self.parse_ts_type()) } else { None };
        self.expect(Kind::RBrack);

        let optional = match self.cur_kind() {
            Kind::Question => {
                self.bump_any();
                Some(TSMappedTypeModifierOperator::True)
            }
            Kind::Minus => {
                self.bump_any();
                self.expect(Kind::Question);
                Some(TSMappedTypeModifierOperator::Minus)
            }
            Kind::Plus => {
                self.bump_any();
                self.expect(Kind::Question);
                Some(TSMappedTypeModifierOperator::Plus)
            }
            _ => None,
        };

        let type_annotation = self.eat(Kind::Colon).then(|| self.parse_ts_type());
        self.bump(Kind::Semicolon);
        self.expect(Kind::RCurly);

        TSType::new_ts_mapped_type(
            self.end_span(start),
            key,
            constraint,
            name_type,
            type_annotation,
            optional,
            readonly,
            self,
        )
    }

    fn parse_type_literal(&mut self, opening_span: Span) -> TSType<'a> {
        let member_list = self.collect_list(|p| {
            if p.at(Kind::RCurly) || p.has_fatal_error() {
                None
            } else {
                Some(p.parse_ts_type_signature())
            }
        });
        self.expect_closing(Kind::RCurly, opening_span);
        TSType::new_ts_type_literal(self.end_span(opening_span.start), member_list, self)
    }

    fn parse_type_query(&mut self) -> TSType<'a> {
        let start = self.cur_start();
        self.bump_any(); // `bump `typeof`
        let (entity_name, type_arguments) = if self.at(Kind::Import) {
            let entity_name = TSTypeQueryExprName::TSImportType(self.parse_ts_import_type());
            (entity_name, None)
        } else {
            let entity_name = self.parse_ts_type_name(); // TODO: parseEntityName
            let entity_name = TSTypeQueryExprName::from(entity_name);
            let type_arguments = if self.cur_token().is_on_new_line() {
                None
            } else {
                self.try_parse_type_arguments()
            };
            (entity_name, type_arguments)
        };
        TSType::new_ts_type_query(self.end_span(start), entity_name, type_arguments, self)
    }

    fn parse_this_type_predicate(
        &mut self,
        start: u32,
        this_ty: ArenaBox<'a, TSThisType>,
    ) -> TSType<'a> {
        self.bump_any(); // bump `is`
        let ty = self.parse_ts_type();
        let type_annotation = Some(TSTypeAnnotation::boxed(ty.span(), ty, self));
        TSType::new_ts_type_predicate(
            self.end_span(start),
            TSTypePredicateName::This(this_ty),
            false,
            type_annotation,
            self,
        )
    }

    fn parse_this_type_node(&mut self) -> ArenaBox<'a, TSThisType> {
        let start = self.cur_start();
        self.bump_any(); // bump `this`
        TSThisType::boxed(self.end_span(start), self)
    }

    fn parse_ts_type_constraint(&mut self) -> Option<TSType<'a>> {
        if !self.at(Kind::Extends) {
            return None;
        }
        self.bump_any();
        Some(self.parse_ts_type())
    }

    fn parse_ts_default_type(&mut self) -> Option<TSType<'a>> {
        if !self.at(Kind::Eq) {
            return None;
        }
        self.bump_any();
        Some(self.parse_ts_type())
    }

    fn parse_template_type(&mut self) -> TSType<'a> {
        debug_assert!(self.at(Kind::TemplateHead));
        let start = self.cur_start();
        let mut types = BufferedVec::<_, 4>::new(ArenaVec::new_in(self));
        let mut quasis = BufferedVec::<_, 4>::new(ArenaVec::new_in(self));
        quasis.push(self.parse_template_element(false));
        types.push(self.parse_ts_type());
        self.re_lex_template_substitution_tail();
        while self.fatal_error.is_none() {
            match self.cur_kind() {
                Kind::TemplateTail => {
                    quasis.push(self.parse_template_element(false));
                    break;
                }
                Kind::TemplateMiddle => {
                    quasis.push(self.parse_template_element(false));
                }
                Kind::Eof => {
                    self.expect(Kind::TemplateTail);
                    break;
                }
                _ => {
                    types.push(self.parse_ts_type());
                    self.re_lex_template_substitution_tail();
                }
            }
        }

        TSType::new_ts_template_literal_type(
            self.end_span(start),
            quasis.into_vec(),
            types.into_vec(),
            self,
        )
    }

    fn type_predicate_identifier(
        &mut self,
        kind: Kind,
        ident: IdentifierName<'a>,
    ) -> TSTypePredicateName<'a> {
        if !kind.is_binding_identifier() {
            self.error(diagnostics::identifier_reserved_word(ident.span, kind.to_str()));
        }
        TSTypePredicateName::Identifier(self.alloc(ident))
    }

    fn parse_type_predicate_name(&mut self) -> TSTypePredicateName<'a> {
        let kind = self.cur_kind();
        if kind == Kind::This {
            TSTypePredicateName::This(self.parse_this_type_node())
        } else {
            let ident = self.parse_known_identifier_name();
            self.type_predicate_identifier(kind, ident)
        }
    }

    fn parse_asserts_type_predicate(&mut self, asserts_start: u32) -> TSType<'a> {
        let parameter_name = self.parse_type_predicate_name();
        let mut type_annotation = None;
        if self.eat(Kind::Is) {
            let type_start = self.cur_start();
            let ty = self.parse_ts_type();
            type_annotation = Some(TSTypeAnnotation::boxed(self.end_span(type_start), ty, self));
        }
        TSType::new_ts_type_predicate(
            self.end_span(asserts_start),
            parameter_name,
            /* asserts */ true,
            type_annotation,
            self,
        )
    }

    pub(crate) fn parse_type_reference(&mut self) -> TSType<'a> {
        let start = self.cur_start();
        let type_name = self.parse_ts_type_name();
        self.parse_type_reference_with_name(start, type_name)
    }

    fn parse_type_reference_with_name(
        &mut self,
        start: u32,
        type_name: TSTypeName<'a>,
    ) -> TSType<'a> {
        let type_parameters = self.parse_type_arguments_of_type_reference();
        TSType::new_ts_type_reference(self.end_span(start), type_name, type_parameters, self)
    }

    fn parse_ts_implement_name(&mut self) -> TSClassImplements<'a> {
        let start = self.cur_start();
        let kind = self.cur_kind();
        if !kind.is_identifier_reference(false, false) {
            if matches!(kind, Kind::This | Kind::True | Kind::False | Kind::Null) {
                self.error(diagnostics::class_implements(self.cur_token().span()));
            } else {
                return self.unexpected();
            }
        }
        if kind == Kind::Await && self.ctx.has_await() && !self.ctx.has_top_level() {
            self.error(diagnostics::identifier_async("await", self.cur_token().span()));
        }
        let type_name = self.parse_ts_type_name();
        let type_parameters = self.try_parse_type_arguments();
        TSClassImplements::new(self.end_span(start), type_name, type_parameters, self)
    }

    pub(crate) fn parse_ts_type_name(&mut self) -> TSTypeName<'a> {
        let start = self.cur_start();
        let left = if self.at(Kind::This) {
            self.bump_any();
            TSTypeName::new_this_expression(self.end_span(start), self)
        } else if self.cur_kind().is_identifier_name() {
            let (span, name) = self.parse_identifier_kind(Kind::Ident);
            TSTypeName::new_identifier_reference(span, name, self)
        } else {
            return self.unexpected();
        };
        if self.at(Kind::Dot) { self.parse_ts_qualified_type_name(start, left) } else { left }
    }

    pub(crate) fn parse_ts_qualified_type_name(
        &mut self,
        start: u32,
        mut left_name: TSTypeName<'a>,
    ) -> TSTypeName<'a> {
        while self.at(Kind::Dot) {
            self.advance_after_dot();
            let right = self.parse_identifier_name();
            left_name =
                TSTypeName::new_qualified_name(self.end_span(start), left_name, right, self);
        }
        left_name
    }

    /// Parse `TypeArguments` if the cursor is at their `<`.
    #[inline] // Most callers are not at `<`. Decide that without a call.
    pub(crate) fn try_parse_type_arguments(
        &mut self,
    ) -> Option<ArenaBox<'a, TSTypeParameterInstantiation<'a>>> {
        // The tokens which `re_lex_ts_l_angle` accepts.
        if matches!(self.cur_kind(), Kind::LAngle | Kind::ShiftLeft | Kind::ShiftLeftEq) {
            self.try_parse_type_arguments_at_l_angle()
        } else {
            None
        }
    }

    fn try_parse_type_arguments_at_l_angle(
        &mut self,
    ) -> Option<ArenaBox<'a, TSTypeParameterInstantiation<'a>>> {
        let arguments = self.parse_type_arguments_of_type_reference_worker()?;
        if !self.is_ts {
            self.error(diagnostics::type_arguments_in_ts(arguments.span));
        }
        Some(arguments)
    }

    #[inline]
    fn parse_type_arguments_of_type_reference(
        &mut self,
    ) -> Option<ArenaBox<'a, TSTypeParameterInstantiation<'a>>> {
        // Type references attach `<...>` only when `<` is on the same line as the name.
        // The contents of the list may span lines. The expression rule below is separate.
        if self.cur_token().is_on_new_line()
            || !matches!(self.cur_kind(), Kind::LAngle | Kind::ShiftLeft | Kind::ShiftLeftEq)
        {
            return None;
        }
        self.parse_type_arguments_of_type_reference_impl()
    }

    fn parse_type_arguments_of_type_reference_impl(
        &mut self,
    ) -> Option<ArenaBox<'a, TSTypeParameterInstantiation<'a>>> {
        let depth = self.state.type_argument_depth;
        if depth == 0 || self.fatal_error.is_some() {
            // Committed type syntax must keep its normal diagnostics. Also do not cache
            // a failure inherited from an earlier token as a failure of this type list.
            return self.parse_type_arguments_of_type_reference_worker();
        }
        let start = self.cur_start();
        let context = self.ctx;
        if self.state.type_argument_lookahead.as_ref().is_some_and(|lookahead| {
            lookahead.has_failed(start, context, TypeArgumentFailure::Type)
        }) || (depth >= TYPE_ARGUMENT_LOOKAHEAD_DEPTH
            && !self.speculative_type_arguments_can_close())
        {
            // We are still at an opening `<`, so expecting `>` marks this attempt fatal.
            // It belongs to an enclosing speculative expression parse, which rewinds it;
            // returning None alone would allow the enclosing type to appear successful.
            self.expect(Kind::RAngle);
            return None;
        }
        self.state.type_argument_depth = depth + 1;
        let result = self.parse_type_arguments_of_type_reference_worker();
        self.state.type_argument_depth = depth;
        // Recoverable diagnostics (for example an empty list) do not reject speculation.
        if self.fatal_error.is_some() {
            self.record_type_argument_failure(start, context, TypeArgumentFailure::Type, depth);
        }
        result
    }

    #[expect(clippy::inline_always)]
    #[inline(always)] // Avoid an extra call on the ordinary generic-type path.
    fn parse_type_arguments_of_type_reference_worker(
        &mut self,
    ) -> Option<ArenaBox<'a, TSTypeParameterInstantiation<'a>>> {
        if self.re_lex_ts_l_angle() {
            let start = self.cur_start();
            let opening_span = self.cur_token().span();
            debug_assert!(self.at(Kind::LAngle));
            self.advance(Kind::LAngle);
            let (params, trailing_comma) = self.parse_delimited_list(
                Kind::RAngle,
                Kind::Comma,
                opening_span,
                Self::parse_type_argument,
            );
            self.expect(Kind::RAngle);
            return Some(self.finish_type_arguments(start, params, trailing_comma));
        }
        None
    }

    /// Parse one type in a `TypeArguments` list.
    ///
    /// TypeScript parses a type argument only from a token which can start a type. A type
    /// reference otherwise accepts any identifier name, as in `let a: class`, but `A<class>`
    /// is not a type-argument list.
    fn parse_type_argument(&mut self) -> TSType<'a> {
        if self.is_reserved_type_argument_start(self.cur_kind()) {
            return self.unexpected();
        }
        self.parse_ts_type()
    }

    /// Whether `kind` is a reserved word which cannot start a type argument here.
    ///
    /// TypeScript checks the first token before it leaves the `await` and `yield` contexts
    /// for the type, so where they are reserved they rule out the list: `g<await>()`.
    fn is_reserved_type_argument_start(&self, kind: Kind) -> bool {
        is_reserved_non_type_start(kind)
            || (kind == Kind::Await && self.ctx.has_await())
            || (kind == Kind::Yield && self.ctx.has_yield())
    }

    /// Speculatively parse a `<T, U>` type-argument list in an expression
    /// position (e.g. `foo<T>(arg)` vs `foo < T`). Returns `None` if a cached failure
    /// rules it out, or rewinds to the checkpoint when a fresh attempt fails.
    pub(crate) fn parse_type_arguments_in_expression(
        &mut self,
    ) -> Option<ArenaBox<'a, TSTypeParameterInstantiation<'a>>> {
        // A type-argument list can only open with `<`, or `<<` for nested generics like
        // `f<<T>() => U>()`. This mirrors TypeScript's `reScanLessThanToken`, which re-scans only
        // `<`/`<<`.
        if !matches!(self.cur_kind(), Kind::LAngle | Kind::ShiftLeft) {
            return None;
        }
        // Most `<` in expressions are relational operators (`i < items.length`) and most `<<` are
        // shifts (`1 << 2`). The grammar rules those out within a few tokens, so decide from the
        // tokens alone rather than building a type and a diagnostic only to discard both.
        if !self.can_start_type_arguments_in_expression() {
            return None;
        }
        if self.state.type_argument_lookahead.as_ref().is_some_and(|lookahead| {
            // Missing delimiters rule out both contexts. Actual parse failures must also
            // match the grammar flags, and can include the expression-only follow rule.
            lookahead.cannot_close(self.cur_start())
                || lookahead.has_failed(self.cur_start(), self.ctx, TypeArgumentFailure::Expression)
        }) {
            return None;
        }
        let depth = self.state.type_argument_depth;
        if depth >= TYPE_ARGUMENT_LOOKAHEAD_DEPTH && !self.speculative_type_arguments_can_close() {
            return None;
        }
        let start = self.cur_start();
        let context = self.ctx;
        self.state.type_argument_depth = depth + 1;
        let result = self.parse_type_arguments_in_expression_worker();
        self.state.type_argument_depth = depth;
        if result.is_none() {
            // Rewinding restores the parser's current token, but re-lexing `<<` as `<`
            // may also have overwritten the last token collected before the checkpoint.
            self.lexer.rewrite_last_collected_token(self.token);
            self.record_type_argument_failure(
                start,
                context,
                TypeArgumentFailure::Expression,
                depth,
            );
        }
        result
    }

    #[expect(clippy::inline_always)]
    #[inline(always)] // Keep the existing grammar body inside the speculation wrapper.
    fn parse_type_arguments_in_expression_worker(
        &mut self,
    ) -> Option<ArenaBox<'a, TSTypeParameterInstantiation<'a>>> {
        let checkpoint = self.checkpoint();
        let start = self.cur_start();
        if !self.re_lex_ts_l_angle() {
            self.rewind(checkpoint);
            return None;
        }
        let opening_span = self.cur_token().span();
        debug_assert!(self.at(Kind::LAngle));
        self.advance(Kind::LAngle);
        let (params, trailing_comma) = self.parse_delimited_list(
            Kind::RAngle,
            Kind::Comma,
            opening_span,
            Self::parse_type_argument,
        );
        // A contiguous `>=` remains a relational operator: `a < b >= c`. A separated
        // `> =` can end an instantiation before `=`; assignment validity is checked later.
        // Re-lex before consuming `>` so whitespace between these spellings matters.
        if matches!(self.re_lex_right_angle(), Kind::GtEq) {
            self.rewind(checkpoint);
            return None;
        }
        self.re_lex_ts_r_angle();
        self.expect(Kind::RAngle);
        if self.fatal_error.is_some() || !self.can_follow_type_arguments_in_expr() {
            self.rewind(checkpoint);
            return None;
        }
        Some(self.finish_type_arguments(start, params, trailing_comma))
    }

    fn finish_type_arguments(
        &mut self,
        start: u32,
        params: ArenaVec<'a, TSType<'a>>,
        trailing_comma: Option<u32>,
    ) -> ArenaBox<'a, TSTypeParameterInstantiation<'a>> {
        let span = self.end_span(start);
        if params.is_empty() {
            self.error(diagnostics::ts_empty_type_argument_list(span));
        } else if let Some(comma) = trailing_comma {
            self.error(diagnostics::trailing_comma_not_allowed(Span::sized(comma, 1)));
        }
        TSTypeParameterInstantiation::boxed(span, params, self)
    }

    /// Whether the tokens after the current `<` or `<<` can begin a `TypeArguments` production.
    ///
    /// ```text
    /// TypeArguments    : `<` TypeArgumentList `>`
    /// TypeArgumentList : Type (`,` Type)*
    /// ```
    ///
    /// Returns `false` only when [`Self::parse_type_arguments_in_expression`] is certain to fail,
    /// so that it need not speculate. Every shape not recognized here is left to that parse.
    /// Only lexer state changes, and it is restored.
    fn can_start_type_arguments_in_expression(&mut self) -> bool {
        let checkpoint = self.lexer.checkpoint();
        let first = self.lexer.next_token().kind();
        let can_start = if self.at(Kind::ShiftLeft) {
            self.can_start_type_parameters_after(first)
        } else {
            self.can_start_type_argument_after(first)
        };
        self.lexer.rewind(checkpoint);
        can_start
    }

    /// Whether a type argument can begin with `first`, the token after `<`.
    ///
    /// A `Type` which begins with a name, a literal or `this` is complete after that primary type
    /// unless the next token continues it, and a complete type argument is followed by `,` or `>`:
    ///
    /// ```text
    /// TypeReference     : TypeName [no LineTerminator here] TypeArguments?
    /// TypeName          : IdentifierReference | TypeName `.` IdentifierName
    /// ArrayType         : PrimaryType [no LineTerminator here] `[` `]`
    /// IndexedAccessType : PrimaryType [no LineTerminator here] `[` Type `]`
    /// IntersectionType  : Type `&` Type
    /// UnionType         : Type `|` Type
    /// ConditionalType   : Type `extends` Type `?` Type `:` Type
    /// TypePredicate     : `this` `is` Type
    /// ```
    ///
    /// plus the JSDoc postfix `!` and `?`, which the type parser accepts in order to report them.
    /// Any other token ends the list early: `a < b;`, `a < b.c)`, `a < 0 &&`, `a < this.b`.
    /// A reserved word which cannot start a type rules out the list at once: `a < class {}`.
    ///
    /// The lexer is positioned after `first`. The checks mirror `parse_non_array_type`,
    /// `parse_postfix_type_rest`, `parse_type_argument` and their callers, and must be kept in
    /// step with them.
    fn can_start_type_argument_after(&mut self, first: Kind) -> bool {
        let is_name = first == Kind::Ident || is_keyword_type(first);
        if !is_name
            && !matches!(first, Kind::Null | Kind::This | Kind::Str | Kind::True | Kind::False)
            && !first.is_number()
        {
            return !self.is_reserved_type_argument_start(first);
        }
        let mut next = self.lexer.next_token().kind();
        while is_name && next == Kind::Dot {
            if !self.lexer.next_token().kind().is_identifier_name() {
                return false;
            }
            next = self.lexer.next_token().kind();
        }
        match next {
            Kind::RAngle
            | Kind::Comma
            | Kind::LAngle
            | Kind::ShiftLeft
            | Kind::ShiftLeftEq
            | Kind::LBrack
            | Kind::Bang
            | Kind::Amp
            | Kind::Pipe
            | Kind::Extends
            | Kind::Is => true,
            // JSDoc `T?` ends the primary type, so what follows it cannot start another type.
            // This tells it apart from a conditional expression: `a < b ? c : d`.
            Kind::Question => {
                matches!(self.lexer.next_token().kind(), Kind::RAngle | Kind::Comma | Kind::Extends)
            }
            _ => false,
        }
    }

    /// Whether a type parameter list can begin with `first`, the token after `<<`.
    ///
    /// The first type argument starts with the second `<`, so it must be a generic function
    /// type, whose type parameter list opens with a `TypeParameter`:
    ///
    /// ```text
    /// TypeParameter : Modifiers? BindingIdentifier (`extends` Type)? (`=` Type)?
    /// ```
    ///
    /// which rules out `1 << 2` at the first token, and `a << b;` at the second.
    ///
    /// The lexer is positioned after `first`. The checks mirror `parse_ts_type_parameter` and
    /// its callers, and must be kept in step with them.
    fn can_start_type_parameters_after(&mut self, first: Kind) -> bool {
        match first {
            Kind::Ident => matches!(
                self.lexer.next_token().kind(),
                Kind::Extends | Kind::Eq | Kind::Comma | Kind::RAngle
            ),
            // An empty list is only a recoverable error: `f<<>() => void>()`.
            Kind::RAngle => true,
            // Keywords may be modifiers (`const T`) or contextual names (`of`).
            kind => kind.is_identifier_name(),
        }
    }

    fn can_follow_type_arguments_in_expr(&mut self) -> bool {
        match self.cur_kind() {
            // Prefer generic calls and tagged templates over relational expressions:
            // `f<T>(x)`, ``f<T>`text` `` and ``f<T>`text${x}` ``.
            Kind::LParen | Kind::NoSubstitutionTemplate | Kind::TemplateHead => true,
            // `<` cannot continue an instantiation here; `>` may belong to a shift.
            // In `a < b > +c` / `a < b > -c`, preserve the unary operand of the comparison.
            // These exclusions take precedence even when there is a line break.
            Kind::LAngle | Kind::RAngle | Kind::Plus | Kind::Minus => false,
            _ => {
                // Instantiations need not be called: `const g = f<T>;` is valid. A line
                // break, another binary operator, or a token that cannot start an operand
                // favors that interpretation. A same-line operand as in `a < b > c`
                // instead leaves `<` and `>` to the relational-expression parser.
                self.cur_token().is_on_new_line()
                    || self.is_binary_operator()
                    || !self.is_start_of_expression()
            }
        }
    }

    fn parse_tuple_type(&mut self) -> TSType<'a> {
        debug_assert!(self.at(Kind::LBrack));
        let start = self.cur_start();
        let opening_span = self.cur_token().span();
        self.advance(Kind::LBrack);

        let mut seen_optional_span: Option<Span> = None;
        let (elements, _) =
            self.parse_delimited_list(Kind::RBrack, Kind::Comma, opening_span, |me| {
                let tuple = me.parse_tuple_element();
                if !match &tuple {
                    TSTupleElement::TSOptionalType(_) | TSTupleElement::TSRestType(_) => true,
                    TSTupleElement::TSNamedTupleMember(named) => named.optional,
                    _ => false,
                } && let Some(seen_optional_span) = seen_optional_span
                {
                    me.error(diagnostics::required_element_cannot_follow_optional_element(
                        tuple.span(),
                        seen_optional_span,
                    ));
                }

                if match &tuple {
                    TSTupleElement::TSOptionalType(_) => true,
                    TSTupleElement::TSNamedTupleMember(named) => named.optional,
                    _ => false,
                } {
                    seen_optional_span = Some(tuple.span());
                }

                tuple
            });
        self.expect(Kind::RBrack);
        TSType::new_ts_tuple_type(self.end_span(start), elements, self)
    }

    pub(super) fn parse_tuple_element(&mut self) -> TSTupleElement<'a> {
        let start = self.cur_start();
        let is_rest_type = self.eat(Kind::Dot3);

        // A plain identifier begins either a label or a type reference. Consume the
        // shared prefix once and continue with the appropriate grammar.
        let label = if self.at(Kind::Ident) {
            let (ident_span, name) = self.parse_identifier_kind(Kind::Ident);
            if self.at(Kind::Colon) {
                Some((IdentifierName::new(ident_span, name, self), false))
            } else if self.at(Kind::Question) && self.eat_if_next(|next| next.kind() == Kind::Colon)
            {
                Some((IdentifierName::new(ident_span, name, self), true))
            } else {
                let ty = self.parse_ts_type_from_identifier(ident_span, name);
                return if is_rest_type {
                    TSTupleElement::new_ts_rest_type(self.end_span(start), ty, self)
                } else {
                    self.convert_type_to_tuple_element(ty)
                };
            }
        } else if self.cur_kind().is_identifier_name()
            && self.is_next_token_colon_or_question_colon()
        {
            let ident = self.parse_known_identifier_name();
            let optional = self.eat(Kind::Question);
            Some((ident, optional))
        } else {
            None
        };

        if let Some((label, optional)) = label {
            let member_start = label.span.start;
            self.expect(Kind::Colon);
            let type_start = self.cur_start();
            let rest_after_tuple_member_name = self.eat(Kind::Dot3);
            let ty = self.parse_ts_type();
            let optional_after_tuple_member_name = matches!(ty, TSType::JSDocNullableType(_));
            let tuple_element = self.convert_type_to_tuple_element(ty);
            let member_span = self.end_span(member_start);
            let named_tuple_member = TSType::new_ts_named_tuple_member(
                member_span,
                label,
                tuple_element,
                optional,
                self,
            );
            if rest_after_tuple_member_name {
                self.error(diagnostics::rest_after_tuple_member_name(self.end_span(type_start)));
            }
            if optional_after_tuple_member_name {
                self.error(diagnostics::optional_after_tuple_member_name(
                    self.end_span(type_start),
                ));
            }
            if is_rest_type {
                let span = self.end_span(start);
                if optional {
                    self.error(diagnostics::optional_and_rest_tuple_member(span));
                }
                TSTupleElement::new_ts_rest_type(span, named_tuple_member, self)
            } else {
                TSTupleElement::from(named_tuple_member)
            }
        } else {
            let ty = self.parse_ts_type();
            if is_rest_type {
                TSTupleElement::new_ts_rest_type(self.end_span(start), ty, self)
            } else {
                self.convert_type_to_tuple_element(ty)
            }
        }
    }

    /// Continue a type after consuming its leading identifier.
    #[inline]
    fn parse_ts_type_from_identifier(&mut self, span: Span, name: Ident<'a>) -> TSType<'a> {
        let start = span.start;
        let ty = self.context_remove(Context::DisallowConditionalTypes, |p| {
            let name = TSTypeName::new_identifier_reference(span, name, p);
            let name =
                if p.at(Kind::Dot) { p.parse_ts_qualified_type_name(start, name) } else { name };
            let ty = p.parse_type_reference_with_name(start, name);
            p.parse_postfix_type_rest(start, ty)
        });
        self.parse_ts_type_after_postfix(start, ty)
    }

    #[inline]
    fn parse_ts_type_after_postfix(&mut self, start: u32, ty: TSType<'a>) -> TSType<'a> {
        let ty = if self.at(Kind::Amp) {
            self.parse_union_type_or_intersection_type_rest(
                start,
                ty,
                Kind::Amp,
                Self::parse_type_operator_or_higher,
            )
        } else {
            ty
        };
        let ty = if self.at(Kind::Pipe) {
            self.parse_union_type_or_intersection_type_rest(
                start,
                ty,
                Kind::Pipe,
                Self::parse_intersection_type_or_higher,
            )
        } else {
            ty
        };
        self.parse_conditional_type(start, ty)
    }

    fn is_next_token_colon_or_question_colon(&mut self) -> bool {
        let checkpoint = self.lexer.checkpoint();
        let next = self.lexer.next_token().kind();
        let is_colon = next == Kind::Colon
            || (next == Kind::Question && self.lexer.next_token().kind() == Kind::Colon);
        self.lexer.rewind(checkpoint);
        is_colon
    }

    fn convert_type_to_tuple_element(&self, ty: TSType<'a>) -> TSTupleElement<'a> {
        if let TSType::JSDocNullableType(ty) = ty {
            if ty.postfix {
                TSTupleElement::new_ts_optional_type(ty.span, ty.unbox().type_annotation, self)
            } else {
                TSTupleElement::JSDocNullableType(ty)
            }
        } else {
            TSTupleElement::from(ty)
        }
    }

    fn parse_parenthesized_type(&mut self) -> TSType<'a> {
        let opening = self.cur_token();
        self.bump_any(); // bump `(`
        let ty = self.parse_ts_type();
        self.expect(Kind::RParen);
        if self.options.preserve_parens {
            TSType::new_ts_parenthesized_type(self.end_span(opening.start()), ty, self)
        } else {
            self.record_stripped_parens(opening, &ty);
            ty
        }
    }

    fn parse_literal_type(&mut self) -> TSType<'a> {
        let start = self.cur_start();
        let expression = self.parse_literal_expression();
        let span = self.end_span(start);
        let literal = match expression {
            Expression::BooleanLiteral(literal) => TSLiteral::BooleanLiteral(literal),
            Expression::NumericLiteral(literal) => TSLiteral::NumericLiteral(literal),
            Expression::BigIntLiteral(literal) => TSLiteral::BigIntLiteral(literal),
            Expression::StringLiteral(literal) => TSLiteral::StringLiteral(literal),
            _ => return self.unexpected(),
        };
        TSType::new_ts_literal_type(span, literal, self)
    }

    fn parse_literal_type_negative(&mut self, start: u32) -> TSType<'a> {
        let literal_expr = self.parse_literal_expression();
        let span = self.end_span(start);
        let literal =
            TSLiteral::new_unary_expression(span, UnaryOperator::UnaryNegation, literal_expr, self);
        TSType::new_ts_literal_type(span, literal, self)
    }

    fn parse_ts_import_type(&mut self) -> ArenaBox<'a, TSImportType<'a>> {
        let start = self.cur_start();
        self.expect(Kind::Import);
        self.expect(Kind::LParen);

        let source = if self.at(Kind::Str) {
            self.parse_known_literal_string()
        } else {
            // `StringLiteral` is the only valid type for `TSImportType`'s `source` field. So this is an error.
            // Fallback to parsing a `TSType`, to obtain a good span for the diagnostic.
            // It's possible for `parse_ts_type` to produce an invalid span. Fallback to the current token span if so.
            let checkpoint = self.comment_checkpoint();
            let mut span = self.parse_ts_type().span();
            self.discard_comments(checkpoint);
            if span.end <= span.start {
                span = self.cur_token().span();
            }
            self.error(diagnostics::ts_string_literal_expected(span));
            StringLiteral::new(span, "", None, self)
        };

        let options =
            if self.eat(Kind::Comma) { Some(self.parse_ts_import_type_options()) } else { None };
        self.expect(Kind::RParen);
        let qualifier =
            if self.eat(Kind::Dot) { Some(self.parse_ts_import_type_qualifier()) } else { None };
        let type_arguments = self.parse_type_arguments_of_type_reference();
        TSImportType::boxed(self.end_span(start), source, options, qualifier, type_arguments, self)
    }

    fn parse_ts_import_type_qualifier(&mut self) -> TSImportTypeQualifier<'a> {
        let start = self.cur_start();
        let ident = self.parse_identifier_name();
        let mut left = TSImportTypeQualifier::new_identifier(ident.span, ident.name, self);

        while self.at(Kind::Dot) {
            self.advance_after_dot();
            let right = self.parse_identifier_name();
            left =
                TSImportTypeQualifier::new_qualified_name(self.end_span(start), left, right, self);
        }

        left
    }

    /// Parse TypeScript import type options: `{ with: { type: "json" } }` or `{ assert: { ... } }`
    ///
    /// The options must have a property with key `with` or `assert` (as identifier, not string).
    /// If the value is an object literal, it must have only static key-value pairs
    /// (no computed keys, no spread elements).
    fn parse_ts_import_type_options(&mut self) -> ArenaBox<'a, ObjectExpression<'a>> {
        let start = self.cur_start();
        self.expect(Kind::LCurly);

        // Expect `with` or `assert` as identifier (not string, not escaped)
        // TypeScript supports both: `with` is the current standard, `assert` is the older syntax
        let key_span = self.cur_token().span();
        let is_with = self.at(Kind::With);
        let is_assert = self.at(Kind::Assert);
        if (!is_with && !is_assert) || self.cur_token().escaped() {
            self.error(diagnostics::ts_import_type_options_expected_with(key_span));
        }
        // Recover with an empty name for lone surrogates; the invalid key was diagnosed above.
        let key_name = self.ident(if self.at(Kind::Str) {
            self.cur_js_string().as_str().unwrap_or_default()
        } else {
            self.cur_string()
        });
        let with_key_start = self.cur_start();
        self.bump_any();
        let with_key = IdentifierName::boxed(self.end_span(with_key_start), key_name, self);

        self.expect(Kind::Colon);

        // Parse the value - if it's an object literal, validate it
        let value = if self.at(Kind::LCurly) {
            Expression::ObjectExpression(self.parse_ts_import_type_attributes())
        } else {
            // Allow any expression (e.g., super.foo)
            self.parse_assignment_expression_or_higher()
        };

        // Create the outer `with: { ... }` property
        let with_property = ObjectPropertyKind::new_object_property(
            self.end_span(with_key_start),
            PropertyKey::StaticIdentifier(with_key),
            value,
            false,
            self,
        );

        // Allow optional trailing comma: `{ with: { type: "json" }, }`
        self.bump(Kind::Comma);

        self.expect(Kind::RCurly);
        ObjectExpression::boxed(self.end_span(start), [with_property], self)
    }

    /// Parse TypeScript import type attributes object: `{ type: "json" }`
    /// Only allows static key-value pairs (no computed keys, no spread elements).
    fn parse_ts_import_type_attributes(&mut self) -> ArenaBox<'a, ObjectExpression<'a>> {
        debug_assert!(self.at(Kind::LCurly));
        let start = self.cur_start();
        self.advance(Kind::LCurly);

        let mut properties = ArenaVec::new_in(self);
        let mut first = true;
        while !self.at(Kind::RCurly) && !self.at(Kind::Eof) {
            if first {
                first = false;
            } else {
                self.expect(Kind::Comma);
                if self.at(Kind::RCurly) {
                    break;
                }
            }

            // Check for spread element
            if self.at(Kind::Dot3) {
                let spread_span = self.cur_token().span();
                self.error(diagnostics::ts_import_type_options_no_spread(spread_span));
                // Skip the spread and parse the expression to recover
                self.bump_any();
                let checkpoint = self.comment_checkpoint();
                self.parse_assignment_expression_or_higher();
                self.discard_comments(checkpoint);
                continue;
            }

            let prop_start = self.cur_start();

            let (key, value) = if self.at(Kind::LBrack) {
                let bracket_span = self.cur_token().span();
                self.error(diagnostics::ts_import_type_options_invalid_key(bracket_span));
                // Parse as computed to recover
                self.bump_any();
                let checkpoint = self.comment_checkpoint();
                self.parse_assignment_expression_or_higher();
                self.discard_comments(checkpoint);
                self.expect(Kind::RBrack);
                self.expect(Kind::Colon);
                let value = self.parse_assignment_expression_or_higher();
                let key = PropertyKey::new_string_literal(bracket_span, "", None, self);
                (key, value)
            } else {
                let key = if self.at(Kind::Str) {
                    PropertyKey::StaticStringLiteral(self.parse_boxed_literal_string())
                } else {
                    let ident = self.parse_identifier_name();
                    PropertyKey::StaticIdentifier(self.alloc(ident))
                };
                self.expect(Kind::Colon);
                let value = self.parse_assignment_expression_or_higher();
                (key, value)
            };

            let property = ObjectPropertyKind::new_object_property(
                self.end_span(prop_start),
                key,
                value,
                false,
                self,
            );
            properties.push(property);
        }

        self.expect(Kind::RCurly);
        ObjectExpression::boxed(self.end_span(start), properties, self)
    }

    pub(crate) fn parse_ts_return_type_annotation(
        &mut self,
    ) -> Option<ArenaBox<'a, TSTypeAnnotation<'a>>> {
        if !self.at(Kind::Colon) {
            return None;
        }
        let start = self.cur_start();
        let return_type = self.parse_return_type(Kind::Colon);
        Some(TSTypeAnnotation::boxed(self.end_span(start), return_type, self))
    }

    fn parse_return_type(&mut self, separator: Kind) -> TSType<'a> {
        self.expect(separator);
        self.context_remove(
            Context::DisallowConditionalTypes | Context::Await | Context::Yield,
            Self::parse_type_or_type_predicate,
        )
    }

    fn parse_type_or_type_predicate(&mut self) -> TSType<'a> {
        let start = self.cur_start();
        let token = self.cur_token();
        let type_predicate_variable = match token.kind() {
            Kind::Ident => {
                // A plain identifier begins either a predicate parameter or a type reference.
                // Consume their shared prefix once instead of lexing the next token twice.
                let (span, name) = self.parse_identifier_kind(Kind::Ident);
                if !self.at(Kind::Is) || self.cur_token().is_on_new_line() {
                    return self.parse_ts_type_from_identifier(span, name);
                }
                let parameter_name = TSTypePredicateName::new_identifier(span, name, self);
                self.bump_any(); // bump `is`
                Some(parameter_name)
            }
            Kind::Void
            | Kind::String
            | Kind::Number
            | Kind::Boolean
            | Kind::Any
            | Kind::Unknown
            | Kind::Never
            | Kind::Undefined
            | Kind::Null
            | Kind::Object
            | Kind::Symbol
            | Kind::BigInt
            | Kind::This
            | Kind::True
            | Kind::False
                if !token.escaped() =>
            {
                self.bump_any();
                let span = token.span();
                if self.at(Kind::Is) && !self.cur_token().is_on_new_line() {
                    let parameter_name = if token.kind() == Kind::This {
                        TSTypePredicateName::This(TSThisType::boxed(span, self))
                    } else {
                        let name = self.ident(self.token_source(&token));
                        let ident = IdentifierName::new(span, name, self);
                        self.type_predicate_identifier(token.kind(), ident)
                    };
                    self.bump_any(); // bump `is`
                    Some(parameter_name)
                } else {
                    let ty = match token.kind() {
                        Kind::Void => TSType::new_ts_void_keyword(span, self),
                        Kind::Null => TSType::new_ts_null_keyword(span, self),
                        Kind::This => TSType::TSThisType(TSThisType::boxed(span, self)),
                        Kind::True | Kind::False => {
                            let literal =
                                BooleanLiteral::boxed(span, token.kind() == Kind::True, self);
                            TSType::new_ts_literal_type(
                                span,
                                TSLiteral::BooleanLiteral(literal),
                                self,
                            )
                        }
                        _ => self.parse_keyword_type_after_token(token),
                    };
                    let ty = self.parse_postfix_type_rest(start, ty);
                    return self.parse_ts_type_after_postfix(start, ty);
                }
            }
            Kind::Typeof => None,
            _ => self.parse_type_predicate_prefix(),
        };

        let ty = self.parse_ts_type();
        if let Some(parameter_name) = type_predicate_variable {
            let type_annotation = Some(TSTypeAnnotation::boxed(ty.span(), ty, self));
            return TSType::new_ts_type_predicate(
                self.end_span(start),
                parameter_name,
                false,
                type_annotation,
                self,
            );
        }
        ty
    }

    /// Parse `<ident> is` or `this is` prefix of a type predicate.
    /// Returns `None` (without consuming anything) when the current token is
    /// not followed by `is` on the same line.
    fn parse_type_predicate_prefix(&mut self) -> Option<TSTypePredicateName<'a>> {
        if !self.cur_kind().is_identifier_name() {
            return None;
        }
        let next = self.lexer.peek_token();
        if next.kind() != Kind::Is || next.is_on_new_line() {
            return None;
        }
        let parameter_name = self.parse_type_predicate_name();
        self.bump_any(); // bump `is`
        Some(parameter_name)
    }

    fn parse_signature_parameters(
        &mut self,
    ) -> (Option<ArenaBox<'a, TSThisParameter<'a>>>, ArenaBox<'a, FormalParameters<'a>>) {
        self.context_remove(Context::Await | Context::Yield, |parser| {
            parser
                .parse_formal_parameters(FunctionKind::Declaration, FormalParameterKind::Signature)
        })
    }

    pub(super) fn parse_signature_member(
        &mut self,
        start: u32,
        kind: CallOrConstructorSignature,
    ) -> TSSignature<'a> {
        let type_parameters = self.parse_ts_type_parameters();
        let (this_param, params) = self.parse_signature_parameters();
        if kind == CallOrConstructorSignature::Constructor
            && let Some(this_param) = &this_param
        {
            // interface Foo { new(this: number): Foo }
            self.error(diagnostics::ts_constructor_this_parameter(this_param.span));
            self.unassign_comments(this_param.span);
        }
        let return_type = self.parse_ts_return_type_annotation();
        self.parse_type_member_semicolon();
        match kind {
            CallOrConstructorSignature::Call => TSSignature::new_ts_call_signature_declaration(
                self.end_span(start),
                type_parameters,
                this_param,
                params,
                return_type,
                self,
            ),
            CallOrConstructorSignature::Constructor => {
                TSSignature::new_ts_construct_signature_declaration(
                    self.end_span(start),
                    type_parameters,
                    params,
                    return_type,
                    self,
                )
            }
        }
    }

    pub(crate) fn parse_getter_setter_signature_member(
        &mut self,
        start: u32,
        kind: TSMethodSignatureKind,
        modifiers: &Modifiers,
    ) -> TSSignature<'a> {
        // TypeScript does not start a type member at modifiers followed by `get x`,
        // so any modifier on a getter or setter signature is a syntax error.
        if let Some(first) = modifiers.iter().min_by_key(|modifier| modifier.start) {
            self.error(diagnostics::ts_property_or_signature_expected(first.span()));
        }
        let key = self.parse_property_name();
        let type_parameters = self.parse_ts_type_parameters();
        if let Some(parameters) = &type_parameters {
            self.error(diagnostics::accessor_cannot_have_type_parameters(parameters.span));
        }
        let (this_param, params) = self.parse_signature_parameters();
        let return_type = self.parse_ts_return_type_annotation();
        self.parse_type_member_semicolon();

        if let Some(this_param) = &this_param {
            self.error(diagnostics::accessor_cannot_have_this_parameter(this_param.span));
        }

        match kind {
            TSMethodSignatureKind::Get => {
                if params.parameters_count() != 0 {
                    self.error(diagnostics::getter_parameters(params.span));
                }
            }
            TSMethodSignatureKind::Set => {
                if let Some(return_type) = return_type.as_ref() {
                    self.error(diagnostics::a_set_accessor_cannot_have_a_return_type_annotation(
                        return_type.span,
                    ));
                }
                let count = params.parameters_count();
                if count != 1 {
                    self.error(diagnostics::setter_with_parameters(params.span, count));
                } else if let Some(rest) = &params.rest {
                    self.error(diagnostics::setter_with_rest_parameter(rest.span));
                } else if let Some(param) = params.items.first()
                    && param.optional
                {
                    self.error(diagnostics::setter_with_optional_parameter(param.span));
                }
            }
            TSMethodSignatureKind::Method => {}
        }

        TSSignature::new_ts_method_signature(
            self.end_span(start),
            key,
            /* optional */ false,
            kind,
            type_parameters,
            this_param,
            params,
            return_type,
            self,
        )
    }

    pub(super) fn parse_property_or_method_signature(
        &mut self,
        start: u32,
        modifiers: &Modifiers,
    ) -> TSSignature<'a> {
        let key = self.parse_property_name();
        let optional = self.eat(Kind::Question);

        let kind = self.cur_kind();
        if kind == Kind::LParen || kind == Kind::LAngle {
            self.verify_modifiers(
                modifiers,
                ModifierKinds::all_except([ModifierKind::Readonly]),
                false,
                diagnostics::modifier_only_on_property_declaration_or_index_signature,
            );

            let type_parameters = self.parse_ts_type_parameters();
            let (this_param, params) = self.parse_signature_parameters();
            let return_type = self.parse_ts_return_type_annotation();
            self.parse_type_member_semicolon();
            TSSignature::new_ts_method_signature(
                self.end_span(start),
                key,
                optional,
                TSMethodSignatureKind::Method,
                type_parameters,
                this_param,
                params,
                return_type,
                self,
            )
        } else {
            let type_annotation = self.parse_ts_type_annotation();
            self.parse_type_member_semicolon();
            TSSignature::new_ts_property_signature(
                self.end_span(start),
                optional,
                modifiers.contains_readonly(),
                key,
                type_annotation,
                self,
            )
        }
    }

    pub(crate) fn parse_index_signature_declaration(
        &mut self,
        start: u32,
        modifiers: &Modifiers,
    ) -> ArenaBox<'a, TSIndexSignature<'a>> {
        let opening_span = self.cur_token().span();
        self.expect(Kind::LBrack);
        let mut parameter_count = 0;
        let mut comma_start = None;
        let parameter = if self.at(Kind::RBrack) || self.has_fatal_error() {
            let ty = TSType::new_ts_any_keyword(SPAN, self);
            let annotation = TSTypeAnnotation::boxed(SPAN, ty, self);
            TSIndexSignatureName::new(SPAN, Ident::empty(), annotation, self)
        } else {
            parameter_count = 1;
            let parameter = self.parse_ts_index_signature_name();
            while !self.at(Kind::RBrack) && !self.has_fatal_error() {
                if !self.at(Kind::Comma) {
                    self.set_fatal_error(diagnostics::expect_closing_or_separator(
                        Kind::RBrack,
                        Kind::Comma,
                        self.cur_kind(),
                        self.cur_token().span(),
                        opening_span,
                    ));
                    break;
                }
                self.advance(Kind::Comma);
                if self.at(Kind::RBrack) {
                    comma_start = Some(self.prev_token_end - 1);
                    break;
                }
                parameter_count += 1;
                let checkpoint = self.comment_checkpoint();
                let _ = self.parse_ts_index_signature_name();
                self.discard_comments(checkpoint);
            }
            parameter
        };
        if let Some(comma_start) = comma_start {
            self.error(diagnostics::unexpected_trailing_comma(
                "Index signature declarations",
                self.end_span(comma_start),
            ));
        }
        self.expect(Kind::RBrack);
        if parameter_count == 1 {
            match &parameter.type_annotation.type_annotation {
                TSType::TSLiteralType(ty) => {
                    self.error(diagnostics::index_signature_parameter_literal_type(ty.span));
                }
                TSType::TSStringKeyword(_)
                | TSType::TSNumberKeyword(_)
                | TSType::TSSymbolKeyword(_)
                | TSType::TSAnyKeyword(_) => {}
                ty if ty.is_keyword() => {
                    self.error(diagnostics::index_signature_parameter_type(parameter.span));
                }
                _ => {}
            }
        } else {
            self.error(diagnostics::index_signature_one_parameter(self.end_span(start)));
        }
        let Some(type_annotation) = self.parse_ts_type_annotation() else {
            return self
                .fatal_error(diagnostics::index_signature_type_annotation(self.end_span(start)));
        };
        self.parse_type_member_semicolon();
        TSIndexSignature::boxed(
            self.end_span(start),
            parameter,
            type_annotation,
            modifiers.contains(ModifierKind::Readonly),
            modifiers.contains(ModifierKind::Static),
            self,
        )
    }

    pub(super) fn parse_type_member_semicolon(&mut self) {
        // We allow type members to be separated by commas or (possibly ASI) semicolons.
        // First check if it was a comma.  If so, we're done with the member.
        if self.eat(Kind::Comma) {
            return;
        }
        // Didn't have a comma.  We must have a (possible ASI) semicolon.
        self.asi();
    }

    fn parse_ts_index_signature_name(&mut self) -> TSIndexSignatureName<'a> {
        let start = self.cur_start();
        let name = self.parse_binding_identifier().name;
        if self.at(Kind::Question) {
            self.error(diagnostics::index_signature_question_mark(self.cur_token().span()));
            self.bump_any();
        }
        let type_annotation = self.parse_ts_type_annotation();
        if let Some(type_annotation) = type_annotation {
            TSIndexSignatureName::new(self.end_span(start), name, type_annotation, self)
        } else {
            self.unexpected()
        }
    }

    fn parse_js_doc_unknown_or_nullable_type(&mut self) -> TSType<'a> {
        let start = self.cur_start();
        self.bump_any(); // bump `?`
        if matches!(
            self.cur_kind(),
            Kind::Comma | Kind::RCurly | Kind::RParen | Kind::RAngle | Kind::Eq | Kind::Pipe
        ) {
            return TSType::new_js_doc_unknown_type(self.end_span(start), self);
        }
        let type_annotation = self.parse_ts_type();
        TSType::new_js_doc_nullable_type(
            self.end_span(start),
            type_annotation,
            /* postfix */ false,
            self,
        )
    }

    fn parse_js_doc_non_nullable_type(&mut self) -> TSType<'a> {
        let start = self.cur_start();
        self.bump_any(); // bump `!`
        let ty = self.parse_non_array_type();
        TSType::new_js_doc_non_nullable_type(
            self.end_span(start),
            ty,
            /* postfix */ false,
            self,
        )
    }

    fn is_binary_operator(&self) -> bool {
        if !self.ctx.has_in() && self.at(Kind::In) {
            return false;
        }
        kind_to_precedence(self.cur_kind()).is_some()
    }

    fn is_start_of_expression(&mut self) -> bool {
        if self.is_start_of_left_hand_side_expression() {
            return true;
        }
        let kind = self.cur_kind();
        kind.is_unary_operator()
            || kind.is_update_operator()
            || matches!(
                kind,
                Kind::LAngle | Kind::Await | Kind::Yield | Kind::PrivateIdentifier | Kind::At
            )
    }

    fn is_start_of_left_hand_side_expression(&mut self) -> bool {
        match self.cur_kind() {
            kind if kind.is_literal() => true,
            kind if kind.is_template_start_of_tagged_template() => true,
            Kind::This
            | Kind::Super
            | Kind::LParen
            | Kind::LBrack
            | Kind::LCurly
            | Kind::Function
            | Kind::Class
            | Kind::New
            | Kind::Slash
            | Kind::SlashEq => true,
            Kind::Import => {
                matches!(self.lexer.peek_token().kind(), Kind::LParen | Kind::LAngle | Kind::Dot)
            }
            kind => kind.is_identifier_reference(self.ctx.has_yield(), self.ctx.has_await()),
        }
    }
}

/// Whether `kind` is a reserved word which cannot start a type.
///
/// `await` and `yield` are excluded because outside their own contexts they are identifiers.
const fn is_reserved_non_type_start(kind: Kind) -> bool {
    kind.is_reserved_keyword()
        && !matches!(
            kind,
            Kind::Await
                | Kind::False
                | Kind::Function
                | Kind::Import
                | Kind::New
                | Kind::Null
                | Kind::This
                | Kind::True
                | Kind::Typeof
                | Kind::Void
                | Kind::Yield
        )
}
