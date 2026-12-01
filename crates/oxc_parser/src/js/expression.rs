use std::num::NonZeroU32;

use cow_utils::CowUtils;
use oxc_allocator::{Address, ArenaBox, ArenaVec, GetAddress, GetAllocator};
use oxc_ast::ast::*;
use oxc_data_structures::buffered_vec::BufferedVec;
#[cfg(feature = "regular_expression")]
use oxc_regular_expression::ast::Pattern;
use oxc_span::{GetSpan, Span};
use oxc_str::{Ident, JSStr, Str};
use oxc_syntax::precedence::Precedence;

use super::{
    grammar::CoverGrammar,
    operator::{
        kind_to_precedence, map_assignment_operator, map_binary_operator, map_logical_operator,
        map_unary_operator, map_update_operator,
    },
};
use crate::{
    Context, ParserConfig as Config, ParserImpl, diagnostics,
    lexer::{Kind, parse_big_int, parse_float, parse_int},
    modifiers::Modifiers,
};

fn is_import_expression_or_member_access_on_import_expression(callee: &Expression<'_>) -> bool {
    let mut expr = callee;
    loop {
        if matches!(expr, Expression::ImportExpression(_)) {
            return true;
        }
        let Some(member_expr) = expr.as_member_expression() else {
            expr = match expr {
                Expression::TaggedTemplateExpression(tagged_template) => &tagged_template.tag,
                Expression::TSNonNullExpression(non_null) => &non_null.expression,
                Expression::TSInstantiationExpression(instantiation) => &instantiation.expression,
                _ => return false,
            };
            continue;
        };
        expr = member_expr.object();
    }
}

/// Whether `expr`, parsed from `start`, is an instantiation without its own parentheses:
/// under `preserve_parens: false` a parenthesized one (`(a<b>)`) starts after its `(`.
fn is_unparenthesized_instantiation(expr: &Expression<'_>, start: u32) -> bool {
    matches!(expr, Expression::TSInstantiationExpression(expr) if expr.span.start == start)
}

/// Splits an unparenthesized instantiation into its expression and type arguments
/// for the enclosing `new` or `extends` (`new A<T>;`, `extends B<T>,`).
/// A parenthesized one stays whole (`new (A<T>)`, `extends (B<T>)`), as in TypeScript.
pub(super) fn split_unparenthesized_instantiation(
    expr: Expression<'_>,
    start: u32,
) -> (Expression<'_>, Option<ArenaBox<'_, TSTypeParameterInstantiation<'_>>>) {
    if is_unparenthesized_instantiation(&expr, start)
        && let Expression::TSInstantiationExpression(instantiation) = expr
    {
        let instantiation = instantiation.unbox();
        return (instantiation.expression, Some(instantiation.type_arguments));
    }
    (expr, None)
}

impl<'a, C: Config> ParserImpl<'a, C> {
    pub(crate) fn parse_paren_expression(&mut self) -> Expression<'a> {
        let opening_span = self.cur_token().span();
        self.expect(Kind::LParen);
        let expression = self.parse_expr();
        self.expect_closing(Kind::RParen, opening_span);
        expression
    }

    /// Section [Expression](https://tc39.es/ecma262/#sec-ecmascript-language-expressions)
    pub(crate) fn parse_expr(&mut self) -> Expression<'a> {
        let start = self.cur_start();

        let has_decorator = self.ctx.has_decorator();
        if has_decorator {
            self.ctx = self.ctx.and_decorator(false);
        }

        let lhs = self.parse_assignment_expression_or_higher();
        if !self.at(Kind::Comma) {
            return lhs;
        }

        let expr = self.parse_sequence_expression(start, lhs);

        if has_decorator {
            self.ctx = self.ctx.and_decorator(true);
        }

        expr
    }

    /// `PrimaryExpression`: Identifier Reference
    pub(crate) fn parse_identifier_expression(&mut self) -> Expression<'a> {
        if self.at(Kind::Ident) {
            let (span, name) = self.parse_identifier_kind(Kind::Ident);
            return Expression::Identifier(IdentifierReference::boxed(span, name, self));
        }
        let ident = self.parse_identifier_reference();
        Expression::Identifier(self.alloc(ident))
    }

    #[expect(clippy::inline_always)]
    #[inline(always)]
    pub(super) fn parse_plain_identifier_expression(&mut self) -> Expression<'a> {
        debug_assert!(self.at(Kind::Ident));
        let (span, name) = self.parse_identifier_kind(Kind::Ident);
        Expression::Identifier(self.alloc(IdentifierReference::new(span, name, self)))
    }

    #[expect(clippy::inline_always)]
    #[inline(always)]
    pub(crate) fn parse_identifier_reference(&mut self) -> IdentifierReference<'a> {
        // allow `await` and `yield`, let semantic analysis report error
        let kind = self.cur_kind();
        if !kind.is_identifier_reference(false, false) {
            if self.cur_token().escaped() && matches!(kind, Kind::In | Kind::Instanceof) {
                return self.fatal_error(diagnostics::escaped_keyword(self.cur_token().span()));
            }
            return self.unexpected();
        }
        self.check_identifier(kind, self.ctx);
        let (span, name) = self.parse_identifier_kind(Kind::Ident);
        IdentifierReference::new(span, name, self)
    }

    /// `BindingIdentifier` : Identifier
    pub(crate) fn parse_binding_identifier(&mut self) -> BindingIdentifier<'a> {
        let cur = self.cur_kind();
        if !cur.is_binding_identifier() {
            return if cur.is_reserved_keyword() {
                let error =
                    diagnostics::identifier_reserved_word(self.cur_token().span(), cur.to_str());
                self.fatal_error(error)
            } else {
                self.unexpected()
            };
        }
        self.parse_known_binding_identifier()
    }

    /// Parse a token already known to be a `BindingIdentifier`.
    /// Membership alone does not rule out the `Await` and `Yield` early errors.
    #[inline]
    pub(crate) fn parse_known_binding_identifier(&mut self) -> BindingIdentifier<'a> {
        let kind = self.cur_kind();
        debug_assert!(kind.is_binding_identifier());
        self.check_identifier(kind, self.ctx);
        let (span, name) = self.parse_identifier_kind(Kind::Ident);
        BindingIdentifier::new(span, name, self)
    }

    /// Ordinary identifiers cannot trigger the parser's `Await`/`Yield` checks.
    /// Strict-mode binding restrictions are still checked by semantic analysis.
    #[inline]
    pub(crate) fn parse_plain_binding_identifier(&mut self) -> BindingIdentifier<'a> {
        debug_assert!(self.at(Kind::Ident));
        let (span, name) = self.parse_identifier_kind(Kind::Ident);
        BindingIdentifier::new(span, name, self)
    }

    pub(crate) fn parse_label_identifier(&mut self) -> LabelIdentifier<'a> {
        let kind = self.cur_kind();
        if !kind.is_label_identifier(self.ctx.has_yield(), self.ctx.has_await()) {
            return self.unexpected();
        }
        // The grammar predicate already excludes `yield`/`await` in those contexts.
        if kind == Kind::Await {
            // In unambiguous mode, the statement is parsed again if the source is a module
            self.state.encountered_await_identifier = true;
        }
        let (span, name) = self.parse_identifier_kind(Kind::Ident);
        LabelIdentifier::new(span, name, self)
    }

    #[expect(clippy::inline_always)]
    #[inline(always)]
    pub(crate) fn parse_identifier_name(&mut self) -> IdentifierName<'a> {
        if !self.cur_kind().is_identifier_name() {
            return self.unexpected();
        }
        self.parse_known_identifier_name()
    }

    /// Parse an `IdentifierName` whose token kind has already been checked.
    #[inline]
    pub(crate) fn parse_known_identifier_name(&mut self) -> IdentifierName<'a> {
        debug_assert!(self.cur_kind().is_identifier_name());
        let (span, name) = self.parse_identifier_kind(Kind::Ident);
        IdentifierName::new(span, name, self)
    }

    #[inline]
    pub(crate) fn parse_identifier_kind(&mut self, kind: Kind) -> (Span, Ident<'a>) {
        let token = self.cur_token();
        let span = token.span();
        // Fast path: most identifiers are not escaped, so we can slice directly
        // from source text without going through `get_string`'s kind matching.
        let name = if token.escaped() { self.cur_string() } else { self.token_source(&token) };
        self.advance(kind);
        (span, self.ident(name))
    }

    /// Create an [`Ident`], respecting [`ParseOptions::enable_ident_hashes`].
    ///
    /// All parser-created [`Ident`]s must be built through this method (or copied from another
    /// `Ident` that was), so that [`ParseOptions::enable_ident_hashes`] applies uniformly.
    /// Building an `Ident` from a `&str`/`Str` via `Into` instead would always hash it, producing
    /// an AST where some `Ident`s are hashed and some are not.
    ///
    /// [`ParseOptions::enable_ident_hashes`]: crate::ParseOptions::enable_ident_hashes
    #[inline]
    pub(crate) fn ident(&self, name: &'a str) -> Ident<'a> {
        if self.options.enable_ident_hashes { Ident::from(name) } else { Ident::new_unhashed(name) }
    }

    pub(crate) fn check_identifier(&mut self, kind: Kind, ctx: Context) {
        self.check_identifier_with_span(kind, ctx, self.cur_token().span());
    }

    pub(crate) fn check_identifier_with_span(&mut self, kind: Kind, ctx: Context, span: Span) {
        match kind {
            // It is a Syntax Error if this production has an [Await] parameter.
            Kind::Await if ctx.has_await() => {
                self.error(diagnostics::identifier_async("await", span));
            }
            Kind::Await => {
                self.state.mentions_await = true;
                // In unambiguous mode, the statement is parsed again if the source is a module
                self.state.encountered_await_identifier = true;
            }
            // It is a Syntax Error if this production has a [Yield] parameter.
            Kind::Yield if ctx.has_yield() => {
                let next_token = self.lexer.peek_token();
                let looks_like_yield_expression =
                    !next_token.is_on_new_line() && next_token.kind().is_after_await_or_yield();
                self.error(diagnostics::identifier_generator(
                    "yield",
                    span,
                    looks_like_yield_expression,
                ));
            }
            _ => {}
        }
    }

    /// Section [PrivateIdentifier](https://tc39.es/ecma262/#prod-PrivateIdentifier)
    /// `PrivateIdentifier` ::
    ///     # `IdentifierName`
    /// # Panics
    pub(crate) fn parse_private_identifier(&mut self) -> PrivateIdentifier<'a> {
        let span = self.cur_token().span();
        let name = self.ident(self.cur_string());
        self.bump_any();
        PrivateIdentifier::new(span, name, self)
    }

    /// [+In] PrivateIdentifier in ShiftExpression[?Yield, ?Await]
    fn parse_private_in_expression(
        &mut self,
        lhs_start: u32,
        lhs_precedence: Precedence,
    ) -> Expression<'a> {
        let left = self.parse_private_identifier();
        // Check if `in` operator precedence is allowed at current level.
        // For `1 + #a in b`, when parsing RHS of `+`, lhs_precedence is `Add` which is
        // higher than `Compare` (the precedence of `in`), so `#a in` cannot be parsed here.
        if lhs_precedence >= Precedence::Compare {
            return self.fatal_error(diagnostics::unexpected_private_identifier(left.span));
        }
        self.expect(Kind::In);
        let right = self.parse_binary_expression_or_higher(Precedence::Compare);
        // The precedence check rejects an unparenthesized private-in on the right.
        // A parenthesized one is valid, even when its parentheses are omitted from the AST.
        Expression::new_private_in_expression(self.end_span(lhs_start), left, right, self)
    }

    /// Section [Primary Expression](https://tc39.es/ecma262/#sec-primary-expression)
    /// `PrimaryExpression`[Yield, Await] :
    ///     this
    ///     `IdentifierReference`[?Yield, ?Await]
    ///     Literal
    ///     `ArrayLiteral`[?Yield, ?Await]
    ///     `ObjectLiteral`[?Yield, ?Await]
    ///     `FunctionExpression`
    ///     `ClassExpression`[?Yield, ?Await]
    ///     `GeneratorExpression`
    ///     `AsyncFunctionExpression`
    ///     `AsyncGeneratorExpression`
    ///     `RegularExpressionLiteral`
    ///     `TemplateLiteral`[?Yield, ?Await, ~Tagged]
    ///     `CoverParenthesizedExpressionAndArrowParameterList`[?Yield, ?Await]
    #[expect(clippy::inline_always)]
    #[inline(always)]
    fn parse_primary_expression(&mut self) -> Expression<'a> {
        // Ordinary identifiers do not need async-function or contextual-keyword disambiguation.
        if self.at(Kind::Ident) {
            return self.parse_plain_identifier_expression();
        }
        let kind = self.cur_kind();
        match kind {
            // Fast path: `Ident` is already classified as a valid identifier reference.
            Kind::Ident => self.parse_plain_identifier_expression(),
            Kind::Function => self.parse_function_expression(self.cur_start(), false),
            Kind::Async
                if {
                    let token = self.lexer.peek_token();
                    token.kind() == Kind::Function && !token.is_on_new_line()
                } =>
            {
                let start = self.cur_start();
                self.bump_any();
                self.parse_function_expression(start, true)
            }
            // ArrayLiteral
            Kind::LBrack => self.parse_array_expression(),
            // ObjectLiteral
            Kind::LCurly => Expression::ObjectExpression(self.parse_object_expression()),
            // ClassExpression
            Kind::Class => self.parse_class_expression(
                self.cur_start(),
                &Modifiers::empty(),
                ArenaVec::new_in(self),
            ),
            // This
            Kind::This => self.parse_this_expression(),
            // TemplateLiteral
            Kind::NoSubstitutionTemplate | Kind::TemplateHead => {
                self.parse_template_literal_expression(false)
            }
            Kind::Percent if self.options.allow_v8_intrinsics => {
                self.parse_v8_intrinsic_expression()
            }
            Kind::New => self.parse_new_expression(),
            Kind::Super => self.parse_super(),
            Kind::Import => self.parse_import_meta_or_call(),
            Kind::LParen => self.parse_parenthesized_expression(),
            Kind::Slash | Kind::SlashEq => Expression::RegExpLiteral(self.parse_literal_regexp()),
            Kind::At => self.parse_decorated_expression(),
            Kind::LAngle if self.source_type.is_jsx() && !self.is_ts => self.parse_jsx_expression(),
            // Literal, RegularExpressionLiteral
            kind if kind.is_literal() => self.parse_literal_expression(),
            _ => self.parse_identifier_expression(),
        }
    }

    fn parse_parenthesized_expression(&mut self) -> Expression<'a> {
        let start = self.cur_start();
        let opening_span = self.cur_token().span();
        // Capture annotation flags before bumping `(` since bump resets them
        let no_side_effects_comments =
            self.lexer.trivia_builder.previous_token_no_side_effects_comments();
        self.bump_any(); // `bump` `(`
        let expr_start = self.cur_start();
        let (expression, comma_start) = self.context(Context::In, Context::Decorator, |p| {
            if p.at(Kind::RParen) || p.has_fatal_error() {
                return (None, None);
            }
            let first = p.parse_assignment_expression_or_higher();
            // A single parenthesized expression does not need a temporary arena vector.
            if p.at(Kind::RParen) || p.has_fatal_error() {
                return (Some(first), None);
            }
            let mut first = Some(first);
            let (mut expressions, comma_start) =
                p.parse_delimited_list(Kind::RParen, Kind::Comma, opening_span, |p| {
                    first.take().unwrap_or_else(|| p.parse_assignment_expression_or_higher())
                });
            let expression = if expressions.len() == 1 {
                expressions.remove(0)
            } else {
                Expression::new_sequence_expression(p.end_span(expr_start), expressions, p)
            };
            (Some(expression), comma_start)
        });

        if let Some(comma_start) = comma_start {
            let error = diagnostics::unexpected_trailing_comma(
                "Parenthesized expressions",
                self.end_span(comma_start),
            );
            return self.fatal_error(error);
        }

        let Some(mut expression) = expression else {
            self.expect(Kind::RParen);
            let error = diagnostics::empty_parenthesized_expression(self.end_span(start));
            return self.fatal_error(error);
        };
        self.expect(Kind::RParen);

        match &mut expression {
            Expression::ArrowFunctionExpression(arrow_expr) => {
                arrow_expr.pife = true;
                if let Some(comments) = no_side_effects_comments {
                    arrow_expr.pure = true;
                    self.lexer.trivia_builder.mark_no_side_effects_comments_applied(comments);
                }
            }
            Expression::FunctionExpression(func_expr) => {
                func_expr.pife = true;
                if let Some(comments) = no_side_effects_comments {
                    func_expr.pure = true;
                    self.lexer.trivia_builder.mark_no_side_effects_comments_applied(comments);
                }
            }
            _ => {}
        }

        if self.options.preserve_parens {
            Expression::new_parenthesized_expression(self.end_span(start), expression, self)
        } else {
            expression
        }
    }

    /// Section 13.2.2 This Expression
    fn parse_this_expression(&mut self) -> Expression<'a> {
        let start = self.cur_start();
        self.bump_any();
        Expression::new_this_expression(self.end_span(start), self)
    }

    /// [Literal Expression](https://tc39.es/ecma262/#prod-Literal)
    /// parses string | true | false | null | number
    pub(crate) fn parse_literal_expression(&mut self) -> Expression<'a> {
        let kind = self.cur_kind();
        match kind {
            Kind::Str => {
                let lit = self.parse_known_literal_string();
                Expression::StringLiteral(self.alloc(lit))
            }
            Kind::True | Kind::False => Expression::BooleanLiteral(self.parse_literal_boolean()),
            Kind::Null => Expression::NullLiteral(self.parse_literal_null()),
            Kind::DecimalBigInt | Kind::BinaryBigInt | Kind::OctalBigInt | Kind::HexBigInt => {
                Expression::BigIntLiteral(self.parse_literal_bigint())
            }
            kind if kind.is_number() => Expression::NumericLiteral(self.parse_literal_number()),
            _ => self.unexpected(),
        }
    }

    pub(crate) fn parse_literal_boolean(&mut self) -> ArenaBox<'a, BooleanLiteral> {
        let start = self.cur_start();
        let kind = self.cur_kind();
        debug_assert!(matches!(kind, Kind::True | Kind::False));
        let value = kind == Kind::True;
        self.bump_any();
        BooleanLiteral::boxed(self.end_span(start), value, self)
    }

    pub(crate) fn parse_literal_null(&mut self) -> ArenaBox<'a, NullLiteral> {
        let span = self.cur_token().span();
        self.bump_any(); // bump `null`
        NullLiteral::boxed(span, self)
    }

    pub(crate) fn parse_literal_number(&mut self) -> ArenaBox<'a, NumericLiteral<'a>> {
        let token = self.cur_token();
        let span = token.span();
        let kind = token.kind();
        let src = self.cur_src();
        let has_separator = token.has_separator();
        let value = match kind {
            Kind::Decimal | Kind::Binary | Kind::Octal | Kind::Hex => {
                parse_int(src, kind, has_separator)
            }
            Kind::Float | Kind::PositiveExponential | Kind::NegativeExponential => {
                parse_float(src, has_separator)
            }
            _ => unreachable!(),
        };
        let value = value.unwrap_or_else(|err| {
            self.set_fatal_error(diagnostics::invalid_number(err, span));
            0.0 // Dummy value
        });
        self.bump_any();
        NumericLiteral::boxed(span, value, Some(Str::from(src)), self)
    }

    pub(crate) fn parse_literal_bigint(&mut self) -> ArenaBox<'a, BigIntLiteral<'a>> {
        let token = self.cur_token();
        let kind = token.kind();
        let has_separator = token.has_separator();
        let span = token.span();
        let raw = self.cur_src();
        let src = raw.strip_suffix('n').unwrap();
        let value = parse_big_int(src, kind, has_separator, self.allocator());

        self.bump_any();
        BigIntLiteral::boxed(span, value, Some(Str::from(raw)), self)
    }

    pub(crate) fn parse_literal_regexp(&mut self) -> ArenaBox<'a, RegExpLiteral<'a>> {
        let (pattern_end, flags) = self.read_regex();
        if !self.lexer.errors.is_empty() {
            return self.unexpected();
        }
        let span = self.cur_token().span();
        let pattern_start = span.start + 1; // +1 to exclude left `/`
        let pattern_text = &self.source_text[pattern_start as usize..pattern_end as usize];
        let flags_start = pattern_end + 1; // +1 to include right `/`
        let flags_text = &self.source_text[flags_start as usize..span.end as usize];
        let raw = self.cur_src();
        self.bump_any();

        // Invalid or duplicate flags produce lexer errors, which were rejected above.
        #[cfg(feature = "regular_expression")]
        let pattern = if self.options.parse_regular_expression {
            self.parse_regex_pattern(pattern_start, pattern_text, flags_start, flags_text)
        } else {
            None
        };
        #[cfg(not(feature = "regular_expression"))]
        let pattern = {
            let _ = flags_text;
            None
        };

        let pattern = RegExpPattern { text: Str::from(pattern_text), pattern };

        if flags.contains(RegExpFlags::U | RegExpFlags::V) {
            self.error(diagnostics::reg_exp_flag_u_and_v(span));
        }

        RegExpLiteral::boxed(span, RegExp { pattern, flags }, Some(Str::from(raw)), self)
    }

    #[cfg(feature = "regular_expression")]
    fn parse_regex_pattern(
        &mut self,
        pattern_span_offset: u32,
        pattern: &'a str,
        flags_span_offset: u32,
        flags: &'a str,
    ) -> Option<ArenaBox<'a, Pattern<'a>>> {
        use oxc_regular_expression::{LiteralParser, Options};
        match LiteralParser::new(
            self.allocator(),
            pattern,
            Some(flags),
            Options { pattern_span_offset, flags_span_offset },
        )
        .parse()
        {
            Ok(regular_expression) => Some(self.alloc(regular_expression)),
            Err(diagnostic) => {
                self.error(diagnostic.into());
                None
            }
        }
    }

    pub(crate) fn parse_literal_string(&mut self) -> StringLiteral<'a> {
        if !self.at(Kind::Str) {
            return self.unexpected();
        }
        self.parse_known_literal_string()
    }

    /// Parse a string literal whose `Str` token kind has already been checked.
    #[inline]
    pub(crate) fn parse_known_literal_string(&mut self) -> StringLiteral<'a> {
        debug_assert!(self.at(Kind::Str));
        let token = self.cur_token();
        let span = token.span();
        let raw = self.cur_src();
        // Most strings have no escapes. Their value is the source text between the quotes.
        let value = if token.escaped() {
            self.cur_js_string()
        } else {
            JSStr::from(&raw[1..raw.len() - 1])
        };
        self.bump_any();
        StringLiteral::new(span, value, Some(Str::from(raw)), self)
    }

    /// Section [Array Expression](https://tc39.es/ecma262/#prod-ArrayLiteral)
    /// `ArrayLiteral`[Yield, Await]:
    ///     [ Elision opt ]
    ///     [ `ElementList`[?Yield, ?Await] ]
    ///     [ `ElementList`[?Yield, ?Await] , Elisionopt ]
    pub(crate) fn parse_array_expression(&mut self) -> Expression<'a> {
        debug_assert!(self.at(Kind::LBrack));
        let start = self.cur_start();
        let opening_span = self.cur_token().span();
        self.advance(Kind::LBrack);
        let (elements, comma_start) = self.context_add(Context::In, |p| {
            p.parse_delimited_list(
                Kind::RBrack,
                Kind::Comma,
                opening_span,
                Self::parse_array_expression_element,
            )
        });
        if let Some(comma_start) = comma_start
            && matches!(elements.last(), Some(ArrayExpressionElement::SpreadElement(_)))
        {
            self.state.trailing_commas.insert(start, self.end_span(comma_start));
        }
        self.expect(Kind::RBrack);
        Expression::new_array_expression(self.end_span(start), elements, self)
    }

    fn parse_array_expression_element(&mut self) -> ArrayExpressionElement<'a> {
        match self.cur_kind() {
            Kind::Comma => self.parse_elision(),
            Kind::Dot3 => ArrayExpressionElement::SpreadElement(self.parse_spread_element()),
            _ => ArrayExpressionElement::from(self.parse_assignment_expression_or_higher()),
        }
    }

    /// Elision :
    ///     ,
    ///    Elision ,
    pub(crate) fn parse_elision(&self) -> ArrayExpressionElement<'a> {
        ArrayExpressionElement::new_elision(self.cur_token().span(), self)
    }

    /// Section [Template Literal](https://tc39.es/ecma262/#prod-TemplateLiteral)
    /// `TemplateLiteral`[Yield, Await, Tagged] :
    ///     `NoSubstitutionTemplate`
    ///     `SubstitutionTemplate`[?Yield, ?Await, ?Tagged]
    pub(crate) fn parse_template_literal(&mut self, tagged: bool) -> TemplateLiteral<'a> {
        let start = self.cur_start();

        let (quasis, expressions) = match self.cur_kind() {
            Kind::NoSubstitutionTemplate => {
                let quasis = ArenaVec::from_value_in(self.parse_template_element(tagged), self);
                (quasis, ArenaVec::new_in(self))
            }
            Kind::TemplateHead => {
                let mut expressions = BufferedVec::<_, 4>::new(ArenaVec::new_in(self));
                let mut first = Some(self.parse_template_element(tagged));
                // TemplateHead Expression[+In, ?Yield, ?Await]
                let expr = self.context_add(Context::In, Self::parse_expr);
                expressions.push(expr);
                self.re_lex_template_substitution_tail();
                let mut finished = false;
                let quasis = self.collect_list(|p| {
                    if let Some(first) = first.take() {
                        return Some(first);
                    }
                    if finished || p.fatal_error.is_some() {
                        return None;
                    }
                    match p.cur_kind() {
                        Kind::TemplateTail => {
                            let quasi = p.parse_template_element(tagged);
                            finished = true;
                            Some(quasi)
                        }
                        Kind::TemplateMiddle => {
                            let quasi = p.parse_template_element(tagged);
                            // TemplateMiddle Expression[+In, ?Yield, ?Await]
                            let expr = p.context_add(Context::In, Self::parse_expr);
                            expressions.push(expr);
                            p.re_lex_template_substitution_tail();
                            Some(quasi)
                        }
                        _ => {
                            p.expect(Kind::TemplateTail);
                            None
                        }
                    }
                });

                (quasis, expressions.into_vec())
            }
            _ => unreachable!("parse_template_literal"),
        };

        TemplateLiteral::new(self.end_span(start), quasis, expressions, self)
    }

    pub(crate) fn parse_template_literal_expression(&mut self, tagged: bool) -> Expression<'a> {
        let template_lit = self.parse_template_literal(tagged);
        Expression::TemplateLiteral(self.alloc(template_lit))
    }

    fn parse_tagged_template(
        &mut self,
        start: u32,
        lhs: Expression<'a>,
        in_optional_chain: bool,
        type_arguments: Option<ArenaBox<'a, TSTypeParameterInstantiation<'a>>>,
    ) -> Expression<'a> {
        let quasi = self.parse_template_literal(true);
        let span = self.end_span(start);
        // OptionalChain :
        //   ?. TemplateLiteral
        //   OptionalChain TemplateLiteral
        // It is a Syntax Error if any source text is matched by this production.
        // <https://tc39.es/ecma262/#sec-left-hand-side-expressions-static-semantics-early-errors>
        if in_optional_chain {
            self.error(diagnostics::optional_chain_tagged_template(quasi.span));
        }
        Expression::new_tagged_template_expression(span, lhs, type_arguments, quasi, self)
    }

    pub(crate) fn parse_template_element(&mut self, tagged: bool) -> TemplateElement<'a> {
        let start = self.cur_start();
        let cur_kind = self.cur_kind();
        let end_offset: u32 = match cur_kind {
            Kind::TemplateHead | Kind::TemplateMiddle => 2,
            Kind::NoSubstitutionTemplate | Kind::TemplateTail => 1,
            _ => unreachable!(),
        };

        let raw_span = self.cur_token().span();
        let mut raw = Str::from(
            &self.source_text[raw_span.start as usize + 1..(raw_span.end - end_offset) as usize],
        );

        // Get `cooked`.
        // Also replace `\r` with `\n` in `raw`.
        // If contains `\r`, then `escaped` must be `true` (because `\r` needs unescaping),
        // so we can skip searching for `\r` in common case where contains no escapes.
        let cooked = if self.cur_token().escaped() {
            // `cooked = None` when template literal has invalid escape sequence
            let cooked = self.cur_template_string();
            // TRV normalizes line endings even when an invalid escape makes TV undefined.
            if raw.contains('\r') {
                raw = if raw.contains('\\') {
                    Str::from_str_in(&raw.cow_replace("\r\n", "\n").cow_replace('\r', "\n"), self)
                } else {
                    // Without escapes, TV and TRV only normalize line endings, so reuse
                    // the cooked string instead of allocating the same text twice.
                    Str::from(cooked.unwrap().as_str().unwrap())
                };
            }
            cooked
        } else {
            Some(raw.into())
        };

        self.bump_any();

        let mut span = self.end_span(start);
        span.start += 1;
        span.end -= end_offset;

        if !tagged && cooked.is_none() {
            self.error(diagnostics::template_literal(span));
        }

        let tail = matches!(cur_kind, Kind::TemplateTail | Kind::NoSubstitutionTemplate);
        // Parser provides already-escaped values from source, so no escaping needed here
        TemplateElement::new(span, TemplateElementValue { raw, cooked }, tail, self)
    }

    /// Section 13.3 ImportCall or ImportMeta
    fn parse_import_meta_or_call(&mut self) -> Expression<'a> {
        let start = self.cur_start();
        self.bump_any(); // bump `import`
        match self.cur_kind() {
            Kind::Dot => {
                self.bump_any(); // bump `.`
                match self.cur_kind() {
                    // `import.meta`
                    Kind::Meta => {
                        self.bump_any(); // bump `meta`
                        let span = self.end_span(start);
                        self.module_record_builder.visit_import_meta(span);
                        // `import.meta` is only allowed in module code.
                        if !self.source_type.is_module() {
                            self.error_on_script(diagnostics::import_meta(span));
                        }
                        Expression::new_import_meta(span, self)
                    }
                    // `import.source(expr)`
                    Kind::Source => {
                        self.bump_any();
                        self.parse_import_expression(start, Some(ImportPhase::Source))
                    }
                    // `import.defer(expr)`
                    Kind::Defer => {
                        self.bump_any();
                        self.parse_import_expression(start, Some(ImportPhase::Defer))
                    }
                    _ => {
                        self.bump_any();
                        self.fatal_error(diagnostics::invalid_import_property(self.end_span(start)))
                    }
                }
            }
            Kind::LParen => self.parse_import_expression(start, None),
            _ => self.unexpected(),
        }
    }

    /// V8 Runtime calls.
    /// See: [runtime.h](https://github.com/v8/v8/blob/5fe0aa3bc79c0a9d3ad546b79211f07105f09585/src/runtime/runtime.h#L43)
    pub(crate) fn parse_v8_intrinsic_expression(&mut self) -> Expression<'a> {
        let start = self.cur_start();
        self.expect(Kind::Percent);
        let name = self.parse_identifier_name();

        let opening_span = self.cur_token().span();
        self.expect(Kind::LParen);
        let (arguments, _) = self.context(Context::In, Context::Decorator, |p| {
            p.parse_delimited_list(
                Kind::RParen,
                Kind::Comma,
                opening_span,
                Self::parse_v8_intrinsic_argument,
            )
        });
        self.expect(Kind::RParen);
        Expression::new_v8_intrinsic_expression(self.end_span(start), name, arguments, self)
    }

    fn parse_v8_intrinsic_argument(&mut self) -> Argument<'a> {
        if self.at(Kind::Dot3) {
            self.error(diagnostics::v8_intrinsic_spread_elem(self.cur_token().span()));
            Argument::SpreadElement(self.parse_spread_element())
        } else {
            Argument::from(self.parse_assignment_expression_or_higher())
        }
    }

    /// Section 13.3 Left-Hand-Side Expression
    pub(crate) fn parse_lhs_expression_or_higher(&mut self) -> Expression<'a> {
        let pure_comments = self.lexer.trivia_builder.previous_token_pure_comments();
        self.parse_lhs_expression_with_pure_comments(pure_comments)
    }

    #[expect(clippy::inline_always)]
    #[inline(always)]
    fn parse_lhs_expression_with_pure_comments(
        &mut self,
        pure_comments: Option<(u32, NonZeroU32)>,
    ) -> Expression<'a> {
        let start = self.cur_start();
        // `MemberExpression`
        let primary = self.parse_primary_expression();
        let primary_address = primary.address();
        let mut expr = self.parse_lhs_expression_rest(start, primary);
        if let Some(comments) = pure_comments {
            self.apply_pure_comments_to_call(comments, &mut expr, primary_address);
        }
        expr
    }

    #[inline]
    fn parse_lhs_expression_rest(&mut self, start: u32, primary: Expression<'a>) -> Expression<'a> {
        let mut in_optional_chain = false;
        let (member_expression, type_arguments) = self.parse_member_expression_rest(
            start,
            primary,
            &mut in_optional_chain,
            /* allow_optional_chain */ true,
        );
        // A fully-parsed `MemberExpression` only extends into a `LeftHandSideExpression` via
        // `Arguments` (`(`) or an `OptionalChain` (`?.`); see <https://tc39.es/ecma262/#sec-left-hand-side-expressions>.
        // So skip `parse_call_expression_rest` (and its redundant member-rest re-scan) otherwise.
        let lhs = if matches!(self.cur_kind(), Kind::LParen | Kind::QuestionDot) {
            self.parse_call_expression_rest(
                start,
                member_expression,
                type_arguments,
                &mut in_optional_chain,
            )
        } else {
            member_expression
        };
        if !in_optional_chain {
            return lhs;
        }
        if self.ctx.has_decorator() {
            self.error(diagnostics::decorator_expression_not_parenthesized(lhs.span()));
        }
        let span = self.end_span(start);
        self.map_to_chain_expression(span, lhs)
    }

    /// Parse a TS type assertion `<T>expr`, applying pure comments before `<` to its operand.
    #[expect(clippy::inline_always)]
    #[inline(always)]
    fn parse_ts_type_assertion_with_pure_comments(&mut self) -> Expression<'a> {
        let pure_comments = self.lexer.trivia_builder.previous_token_pure_comments();
        self.parse_ts_type_assertion(pure_comments)
    }

    /// Parse the operand of a TS type assertion `<T>expr`.
    ///
    /// The assertion is transparent to a pure annotation before `<`, so it is applied as if it
    /// preceded the operand: `/* #__PURE__ */ <T>(a().b)` does not mark `a()`, like
    /// `/* #__PURE__ */ (a().b as T)`.
    pub(crate) fn parse_ts_type_assertion_operand(
        &mut self,
        lhs_start: u32,
        pure_comments: Option<(u32, NonZeroU32)>,
    ) -> Expression<'a> {
        if pure_comments.is_none() {
            return self.parse_simple_unary_expression(lhs_start);
        }
        let kind = self.cur_kind();
        if kind == Kind::LAngle {
            // A nested type assertion. Type assertions are not parsed in JSX files.
            return self.parse_ts_type_assertion(pure_comments);
        }
        if kind.is_unary_operator() || kind.is_update_operator() || kind == Kind::Await {
            // The operand is not a call or `new`, so the annotation does not apply.
            return self.parse_simple_unary_expression(lhs_start);
        }
        let start = self.cur_start();
        let lhs = self.parse_lhs_expression_with_pure_comments(pure_comments);
        self.parse_postfix_update_expression(start, lhs)
    }

    fn map_to_chain_expression(&self, span: Span, expr: Expression<'a>) -> Expression<'a> {
        match expr {
            match_member_expression!(Expression) => {
                let member_expr = expr.into_member_expression();
                Expression::new_chain_expression(span, ChainElement::from(member_expr), self)
            }
            Expression::CallExpression(e) => {
                Expression::new_chain_expression(span, ChainElement::CallExpression(e), self)
            }
            Expression::TSNonNullExpression(e) => {
                Expression::new_chain_expression(span, ChainElement::TSNonNullExpression(e), self)
            }
            expr => expr,
        }
    }

    /// Section 13.3 Super Call
    fn parse_super(&mut self) -> Expression<'a> {
        let start = self.cur_start();
        self.bump_any(); // bump `super`
        let span = self.end_span(start);

        // The `super` keyword can appear at below:
        // SuperProperty:
        //     super [ Expression ]
        //     super . IdentifierName
        // SuperCall:
        //     super ( Arguments )
        if !matches!(self.cur_kind(), Kind::Dot | Kind::LBrack | Kind::LParen) {
            self.error(diagnostics::unexpected_super(span));
        }

        Expression::new_super(span, self)
    }

    /// An instantiation expression (`MemberExpression TypeArguments`) directly followed by a
    /// property access is TS1477. As in TypeScript, element access and a parenthesized
    /// instantiation are allowed:
    ///
    /// ```text
    /// a<b>.c      // error
    /// a<b>?.c     // error
    /// a<b>?.[c]   // ok
    /// (a<b>).c    // ok
    /// ```
    fn error_if_unparenthesized_instantiation_expression(
        &mut self,
        lhs: &Expression<'a>,
        lhs_start: u32,
    ) {
        if is_unparenthesized_instantiation(lhs, lhs_start) {
            self.error(
                diagnostics::ts_instantiation_expression_cannot_be_followed_by_property_access(
                    self.end_span(lhs_start),
                ),
            );
        }
    }

    /// parse rhs of a member expression, starting from lhs
    ///
    /// Return type arguments followed by `(` separately for the call or `new` expression.
    #[expect(clippy::inline_always)]
    #[inline(always)]
    fn parse_member_expression_rest(
        &mut self,
        lhs_start: u32,
        lhs: Expression<'a>,
        in_optional_chain: &mut bool,
        allow_optional_chain: bool,
    ) -> (Expression<'a>, Option<ArenaBox<'a, TSTypeParameterInstantiation<'a>>>) {
        let mut lhs = lhs;
        loop {
            if self.fatal_error.is_some() {
                return (lhs, None);
            }

            match self.cur_kind() {
                Kind::Dot => {
                    self.bump_any();
                    self.error_if_unparenthesized_instantiation_expression(&lhs, lhs_start);
                    lhs = self.parse_static_member_expression(lhs_start, lhs, false);
                }
                Kind::QuestionDot if allow_optional_chain => {
                    // Consume `?.` when a member or a template follows it, which is nearly always.
                    let is_member = self.eat_if_next(|next| {
                        let next_kind = next.kind();
                        next_kind == Kind::LBrack
                            || next_kind.is_identifier_or_keyword()
                            || next_kind.is_template_start_of_tagged_template()
                    });
                    if is_member {
                        *in_optional_chain = true;
                        if self.cur_kind().is_identifier_or_keyword() {
                            // ?.something
                            self.error_if_unparenthesized_instantiation_expression(&lhs, lhs_start);
                            lhs = self.parse_static_member_expression(lhs_start, lhs, true);
                        } else if self.at(Kind::LBrack) {
                            // ?.[
                            lhs = self.parse_computed_member_expression(lhs_start, lhs, true);
                        } else {
                            // ?.template`...`
                            lhs = self.parse_tagged_template(
                                lhs_start,
                                lhs,
                                *in_optional_chain,
                                None,
                            );
                        }
                    } else {
                        // This is not a valid optional chain pattern, don't consume ?.
                        // Should be a cold branch here, as most real-world optional chaining will look like
                        // `?.something` or `?.[expr]`
                        return (lhs, None);
                    }
                }
                Kind::LBrack if !self.ctx.has_decorator() => {
                    lhs = self.parse_computed_member_expression(lhs_start, lhs, false);
                }
                kind if kind.is_template_start_of_tagged_template() => {
                    lhs = self.parse_tagged_template(lhs_start, lhs, *in_optional_chain, None);
                }
                Kind::Bang if self.is_ts && !self.cur_token().is_on_new_line() => {
                    self.bump_any();
                    lhs =
                        Expression::new_ts_non_null_expression(self.end_span(lhs_start), lhs, self);
                }
                Kind::LAngle | Kind::ShiftLeft if self.is_ts => {
                    if let Some(arguments) = self.parse_type_arguments_in_expression() {
                        let mut instantiation = TSInstantiationExpression::new(
                            self.end_span(lhs_start),
                            lhs,
                            arguments,
                            self,
                        );
                        if !self.has_fatal_error() {
                            if self.at(Kind::LParen) {
                                return (
                                    instantiation.expression,
                                    Some(instantiation.type_arguments),
                                );
                            }
                            if self.cur_kind().is_template_start_of_tagged_template() {
                                lhs = self.parse_tagged_template(
                                    lhs_start,
                                    instantiation.expression,
                                    *in_optional_chain,
                                    Some(instantiation.type_arguments),
                                );
                                continue;
                            }
                        }
                        // As in TypeScript, `a?.b<c>` ends the optional chain, so a later
                        // suffix applies to the instantiation: `a?.b<c>\n[d]` is `(a?.b)[d]`
                        // after type erasure.
                        if *in_optional_chain {
                            *in_optional_chain = false;
                            if self.ctx.has_decorator() {
                                self.error(diagnostics::decorator_expression_not_parenthesized(
                                    instantiation.span,
                                ));
                            }
                            let span = instantiation.expression.span();
                            instantiation.expression =
                                self.map_to_chain_expression(span, instantiation.expression);
                        }
                        lhs = Expression::TSInstantiationExpression(self.alloc(instantiation));
                    } else {
                        // `re_lex_as_typescript_l_angle` may have overwritten the original `<<`
                        // in the collected token stream with the single `<` it re-lexed.
                        // Rewind restored the parser's current token, so write it back over that `<`.
                        // This is a no-op when tokens are statically disabled (`NoTokensLexerConfig`).
                        self.lexer.rewrite_last_collected_token(self.token);
                        return (lhs, None);
                    }
                }
                _ => return (lhs, None),
            }
        }
    }

    /// Section 13.3 `MemberExpression`
    /// static member `a.b`
    #[expect(clippy::inline_always)]
    #[inline(always)]
    fn parse_static_member_expression(
        &mut self,
        lhs_start: u32,
        lhs: Expression<'a>,
        optional: bool,
    ) -> Expression<'a> {
        Expression::from(if self.cur_kind() == Kind::PrivateIdentifier {
            let private_ident = self.parse_private_identifier();
            let span = self.end_span(lhs_start);
            // `super.#field` is not allowed.
            if lhs.is_super() {
                self.error(diagnostics::super_private(span));
            }
            MemberExpression::new_private_field_expression(span, lhs, private_ident, optional, self)
        } else {
            let ident = self.parse_identifier_name();
            MemberExpression::new_static_member_expression(
                self.end_span(lhs_start),
                lhs,
                ident,
                optional,
                self,
            )
        })
    }

    /// Section 13.3 `MemberExpression`
    /// `MemberExpression`[Yield, Await] :
    ///   `MemberExpression`[?Yield, ?Await] [ Expression[+In, ?Yield, ?Await] ]
    fn parse_computed_member_expression(
        &mut self,
        lhs_start: u32,
        lhs: Expression<'a>,
        optional: bool,
    ) -> Expression<'a> {
        self.bump_any(); // advance `[`
        let property = self.context_add(Context::In, Self::parse_expr);
        self.expect(Kind::RBrack);
        Expression::new_computed_member_expression(
            self.end_span(lhs_start),
            lhs,
            property,
            optional,
            self,
        )
    }

    /// [NewExpression](https://tc39.es/ecma262/#sec-new-operator)
    fn parse_new_expression(&mut self) -> Expression<'a> {
        let start = self.cur_start();
        self.bump_any(); // bump `new`

        if self.eat(Kind::Dot) {
            return if self.at(Kind::Target) {
                self.bump_any(); // bump `target`
                let span = self.end_span(start);
                if !self.ctx.has_new_target() {
                    self.error(diagnostics::new_target_outside_function(span));
                }
                Expression::new_new_target(span, self)
            } else {
                self.bump_any();
                self.fatal_error(diagnostics::new_target(self.end_span(start)))
            };
        }

        let rhs_start = self.cur_start();
        let is_import = self.at(Kind::Import); // Syntax Error for `new import('mod')` but not `new (import('mod'))`.
        let mut optional = false;
        let (callee, type_arguments) = {
            let lhs = self.parse_primary_expression();
            self.parse_member_expression_rest(
                rhs_start,
                lhs,
                &mut optional,
                /* allow_optional_chain */ false,
            )
        };

        // `new A<T>;` has no `(` for `parse_member_expression_rest` to split the type arguments at
        let (callee, type_arguments) = match type_arguments {
            None => split_unparenthesized_instantiation(callee, rhs_start),
            type_arguments => (callee, type_arguments),
        };

        if self.at(Kind::QuestionDot) {
            let error = diagnostics::invalid_new_optional_chain(self.cur_token().span());
            return self.fatal_error(error);
        }

        let opening_span = self.cur_token().span();

        // parse `new ident` without arguments
        let arguments = if self.eat(Kind::LParen) {
            // ArgumentList[Yield, Await] :
            //   AssignmentExpression[+In, ?Yield, ?Await]
            let (call_arguments, _) = self.context_add(Context::In, |p| {
                p.parse_delimited_list(
                    Kind::RParen,
                    Kind::Comma,
                    opening_span,
                    Self::parse_call_argument,
                )
            });
            self.expect(Kind::RParen);
            call_arguments
        } else {
            ArenaVec::new_in(self)
        };

        if is_import && is_import_expression_or_member_access_on_import_expression(&callee) {
            self.error(diagnostics::new_dynamic_import(self.end_span(rhs_start)));
        }

        if matches!(callee, Expression::Super(_)) {
            self.error(diagnostics::new_super(self.end_span(rhs_start)));
        }

        let span = self.end_span(start);

        // Member parsing above disallows optional chains; `?.` is rejected before arguments.
        debug_assert!(!optional);

        Expression::new_new_expression(span, callee, type_arguments, arguments, self)
    }

    /// Section 13.3 Call Expression
    fn parse_call_expression_rest(
        &mut self,
        lhs_start: u32,
        lhs: Expression<'a>,
        mut type_arguments: Option<ArenaBox<'a, TSTypeParameterInstantiation<'a>>>,
        in_optional_chain: &mut bool,
    ) -> Expression<'a> {
        let mut lhs = lhs;
        // The caller has already parsed all member continuations, leaving `(` or `?.`.
        // Skip the initial member re-scan, including repeated lookahead after `?.`.
        // Later iterations must parse members following the call arguments.
        debug_assert!(
            matches!(self.cur_kind(), Kind::LParen | Kind::QuestionDot),
            "parse_call_expression_rest is only entered on `(` or `?.`",
        );
        let mut rescan_members = false;
        while self.fatal_error.is_none() {
            if rescan_members {
                (lhs, type_arguments) = self.parse_member_expression_rest(
                    lhs_start,
                    lhs,
                    in_optional_chain,
                    /* allow_optional_chain */ true,
                );
            }
            rescan_members = true;
            let question_dot_span = self.at(Kind::QuestionDot).then(|| self.cur_token().span());
            let question_dot = question_dot_span.is_some();
            if question_dot {
                self.bump_any();
                *in_optional_chain = true;
            }

            if question_dot {
                if self.is_ts {
                    if let Some(args) = self.parse_type_arguments_in_expression() {
                        type_arguments = Some(args);
                    } else {
                        // `re_lex_as_typescript_l_angle` may have overwritten the original `<<`
                        // in the collected token stream with the single `<` it re-lexed.
                        // Rewind restored the parser's current token, so write it back over that `<`.
                        // This is a no-op when tokens are statically disabled (`NoTokensLexerConfig`).
                        self.lexer.rewrite_last_collected_token(self.token);
                    }
                }
                if self.cur_kind().is_template_start_of_tagged_template() {
                    lhs = self.parse_tagged_template(
                        lhs_start,
                        lhs,
                        question_dot,
                        type_arguments.take(),
                    );
                    continue;
                }
            }

            if type_arguments.is_some() || self.at(Kind::LParen) {
                lhs =
                    self.parse_call_arguments(lhs_start, lhs, question_dot, type_arguments.take());
                continue;
            }

            if let Some(span) = question_dot_span {
                // We parsed `?.` but then failed to parse anything, so report a missing identifier here.
                let error = diagnostics::identifier_expected_after_question_dot(span);
                return self.fatal_error(error);
            }

            break;
        }

        lhs
    }

    #[expect(clippy::inline_always)]
    #[inline(always)]
    fn parse_call_arguments(
        &mut self,
        lhs_start: u32,
        lhs: Expression<'a>,
        optional: bool,
        type_parameters: Option<ArenaBox<'a, TSTypeParameterInstantiation<'a>>>,
    ) -> Expression<'a> {
        // ArgumentList[Yield, Await] :
        //   AssignmentExpression[+In, ?Yield, ?Await]
        let opening_span = self.cur_token().span();
        self.expect(Kind::LParen);
        let (call_arguments, _) = self.context(Context::In, Context::Decorator, |p| {
            p.parse_delimited_list(
                Kind::RParen,
                Kind::Comma,
                opening_span,
                Self::parse_call_argument,
            )
        });
        self.expect(Kind::RParen);
        Expression::new_call_expression(
            self.end_span(lhs_start),
            lhs,
            type_parameters,
            call_arguments,
            optional,
            self,
        )
    }

    fn parse_call_argument(&mut self) -> Argument<'a> {
        if self.at(Kind::Dot3) {
            Argument::SpreadElement(self.parse_spread_element())
        } else {
            Argument::from(self.parse_assignment_expression_or_higher())
        }
    }

    /// Section 13.4 Update Expression
    #[expect(clippy::inline_always)]
    #[inline(always)]
    fn parse_update_expression(&mut self, lhs_start: u32) -> Expression<'a> {
        let kind = self.cur_kind();
        // ++ -- prefix update expressions
        if kind.is_update_operator() {
            let operator = map_update_operator(kind);
            self.bump_any();
            let argument = self.parse_unary_expression_or_higher(lhs_start);
            let argument = SimpleAssignmentTarget::cover(argument, self);
            return Expression::new_update_expression(
                self.end_span(lhs_start),
                operator,
                true,
                argument,
                self,
            );
        }

        if self.source_type.is_jsx() && self.at(Kind::LAngle) {
            return self.parse_jsx_operand();
        }

        let start = self.cur_start();
        let lhs = self.parse_lhs_expression_or_higher();
        self.parse_postfix_update_expression(start, lhs)
    }

    /// Parse a JSX element or fragment operand. The JSX grammar makes it a `PrimaryExpression`,
    /// so in JavaScript its suffixes are parsed too (`<C />.props`). In TSX it ends at the
    /// closing tag, as in TypeScript.
    fn parse_jsx_operand(&mut self) -> Expression<'a> {
        if self.is_ts {
            return self.parse_jsx_expression();
        }
        let start = self.cur_start();
        let pure_comments = self.lexer.trivia_builder.previous_token_pure_comments();
        let element = self.parse_jsx_expression();
        self.parse_primary_expression_rest(start, element, pure_comments)
    }

    #[expect(clippy::inline_always)]
    #[inline(always)]
    fn parse_postfix_update_expression(
        &mut self,
        start: u32,
        lhs: Expression<'a>,
    ) -> Expression<'a> {
        // ++ -- postfix update expressions
        let post_kind = self.cur_kind();
        if post_kind.is_update_operator() && !self.cur_token().is_on_new_line() {
            let operator = map_update_operator(post_kind);
            self.bump_any();
            let lhs = SimpleAssignmentTarget::cover(lhs, self);
            return Expression::new_update_expression(
                self.end_span(start),
                operator,
                false,
                lhs,
                self,
            );
        }
        lhs
    }

    /// Section 13.5 Unary Expression
    #[expect(clippy::inline_always)]
    #[inline(always)]
    pub(crate) fn parse_unary_expression_or_higher(&mut self, lhs_start: u32) -> Expression<'a> {
        match self.cur_kind() {
            // `UnaryExpression : (delete | void | typeof | + | - | ~ | !) UnaryExpression`
            // e.g. `!x`, `-1`, `typeof y`, `void 0`, `delete a.b`
            kind if kind.is_unary_operator() => self.parse_unary_expression(),
            // TS type assertion, a modified `UnaryExpression`: `< Type > UnaryExpression`, e.g. `<T>x`.
            // In a non-JSX, non-TS file a leading `<` is instead a JSX-in-non-JSX error, e.g. `<div/>`.
            // (`<` in a JSX file is not matched here; it falls through to the `UpdateExpression` arm,
            // which parses the JSX element.)
            Kind::LAngle if !self.source_type.is_jsx() => {
                if self.is_ts {
                    self.parse_ts_type_assertion_with_pure_comments()
                } else {
                    self.parse_jsx_in_non_jsx_error()
                }
            }
            // `UnaryExpression : [+Await] AwaitExpression`, with `AwaitExpression : await UnaryExpression`
            // e.g. `await foo`
            Kind::Await => self.parse_await_expression(lhs_start),
            // `UnaryExpression : UpdateExpression` — a `LeftHandSideExpression` with an optional
            // prefix or postfix `++`/`--`. e.g. `a`, `f()`, `a++`, `++a`
            _ => self.parse_update_expression(lhs_start),
        }
    }

    pub(crate) fn parse_simple_unary_expression(&mut self, lhs_start: u32) -> Expression<'a> {
        match self.cur_kind() {
            kind if kind.is_unary_operator() => self.parse_unary_expression(),
            Kind::LAngle => {
                if self.source_type.is_jsx() {
                    return self.parse_jsx_operand();
                }
                if self.is_ts {
                    return self.parse_ts_type_assertion_with_pure_comments();
                }
                self.parse_jsx_in_non_jsx_error()
            }
            Kind::Await => self.parse_await_expression(lhs_start),
            _ => self.parse_update_expression(lhs_start),
        }
    }

    /// A leading `<` in a file where JSX is disabled and which is not TypeScript (so it is not a
    /// type assertion either) is always an error. Report it against the `<` token with a help to
    /// enable JSX in the parser options.
    fn parse_jsx_in_non_jsx_error(&mut self) -> Expression<'a> {
        self.fatal_error(diagnostics::jsx_in_non_jsx(self.cur_token().span()))
    }

    fn parse_unary_expression(&mut self) -> Expression<'a> {
        let start = self.cur_start();
        let operator = map_unary_operator(self.cur_kind());
        self.bump_any();
        let argument = self.parse_simple_unary_expression(self.cur_start());
        Expression::new_unary_expression(self.end_span(start), operator, argument, self)
    }

    #[expect(clippy::inline_always)]
    #[inline(always)]
    pub(crate) fn parse_binary_expression_or_higher(
        &mut self,
        lhs_precedence: Precedence,
    ) -> Expression<'a> {
        let lhs_start = self.cur_start();

        let lhs_parenthesized = self.at(Kind::LParen);
        let kind = self.cur_kind();
        let lhs = if kind == Kind::Ident {
            // Identifiers cannot start a unary or prefix-update expression. Parse their
            // suffixes directly, keeping pure annotations inside the postfix update.
            let pure_comments = self.lexer.trivia_builder.previous_token_pure_comments();
            let primary = self.parse_plain_identifier_expression();
            self.parse_primary_expression_rest(lhs_start, primary, pure_comments)
        } else if self.ctx.has_in() && kind == Kind::PrivateIdentifier {
            // [+In] PrivateIdentifier in ShiftExpression[?Yield, ?Await]
            self.parse_private_in_expression(lhs_start, lhs_precedence)
        } else if kind.is_unary_operator()
            || kind.is_update_operator()
            || matches!(kind, Kind::Await | Kind::LAngle)
        {
            self.parse_unary_expression_or_higher(lhs_start)
        } else {
            // Most operands start with a primary expression. Skip unary/update dispatch.
            let pure_comments = self.lexer.trivia_builder.previous_token_pure_comments();
            let primary = self.parse_primary_expression();
            self.parse_primary_expression_rest(lhs_start, primary, pure_comments)
        };

        if kind_to_precedence(self.cur_kind()).is_none() {
            return lhs;
        }
        self.parse_binary_expression_rest(lhs_start, lhs, lhs_parenthesized, lhs_precedence)
    }

    #[expect(clippy::inline_always)]
    #[inline(always)]
    fn parse_primary_expression_rest(
        &mut self,
        start: u32,
        primary: Expression<'a>,
        pure_comments: Option<(u32, NonZeroU32)>,
    ) -> Expression<'a> {
        let primary_address = primary.address();
        let mut lhs = if matches!(
            self.cur_kind(),
            Kind::Dot
                | Kind::LBrack
                | Kind::LParen
                | Kind::QuestionDot
                | Kind::NoSubstitutionTemplate
                | Kind::TemplateHead
                | Kind::Bang
                | Kind::LAngle
                | Kind::ShiftLeft
        ) {
            self.parse_lhs_expression_rest(start, primary)
        } else {
            primary
        };
        if let Some(comments) = pure_comments {
            self.apply_pure_comments_to_call(comments, &mut lhs, primary_address);
        }
        self.parse_postfix_update_expression(start, lhs)
    }

    /// Section 13.6 - 13.13 Binary Expression
    fn parse_binary_expression_rest(
        &mut self,
        lhs_start: u32,
        lhs: Expression<'a>,
        lhs_parenthesized: bool,
        min_precedence: Precedence,
    ) -> Expression<'a> {
        // Pratt Parsing Algorithm
        // <https://matklad.github.io/2020/04/13/simple-but-powerful-pratt-parsing.html>
        let mut lhs = lhs;
        // Precedence of the operator that produced the running left-hand operand, used to detect
        // `as`/`satisfies` assertions that cannot be erased. `None` until a binary/logical operator
        // has been consumed in this loop, matching TypeScript where the initial operand (from unary
        // parsing) is never a binary expression.
        let mut last_operand_precedence: Option<Precedence> = None;
        loop {
            // re-lex for `>=` `>>` `>>>`
            // This is needed for jsx `<div>=</div>` case
            let kind = self.re_lex_right_angle();

            let Some(left_precedence) = kind_to_precedence(kind) else { break };

            // Exponentiation is the only right-associative operator in PRECEDENCE_TABLE.
            let stop = if kind == Kind::Star2 {
                left_precedence < min_precedence
            } else {
                left_precedence <= min_precedence
            };

            if stop {
                break;
            }

            // Omit the In keyword for the grammar in 13.10 Relational Operators
            // RelationalExpression[In, Yield, Await] :
            // [+In] RelationalExpression[+In, ?Yield, ?Await] in ShiftExpression[?Yield, ?Await]
            if kind == Kind::In && !self.ctx.has_in() {
                break;
            }

            if matches!(kind, Kind::In | Kind::Instanceof)
                && self.cur_token().escaped()
                && self.cur_token().is_on_new_line()
            {
                break;
            }

            if matches!(kind, Kind::As | Kind::Satisfies) {
                if self.cur_token().is_on_new_line() {
                    break;
                }
                self.bump_any();
                let type_annotation = self.parse_ts_type();
                let span = self.end_span(lhs_start);
                lhs = if kind == Kind::As {
                    if !self.is_ts {
                        self.error(diagnostics::as_in_ts(span));
                    }
                    Expression::new_ts_as_expression(span, lhs, type_annotation, self)
                } else {
                    if !self.is_ts {
                        self.error(diagnostics::satisfies_in_ts(span));
                    }
                    Expression::new_ts_satisfies_expression(span, lhs, type_annotation, self)
                };
                // Assertions must be erasable without changing how the surrounding operators bind.
                // See <https://github.com/microsoft/TypeScript/issues/63527>.
                if let Some(last_precedence) = last_operand_precedence {
                    let next_kind = self.re_lex_right_angle();
                    if let Some(next_precedence) = kind_to_precedence(next_kind)
                        && (next_precedence > last_precedence
                            || (next_kind == Kind::Star2 && next_precedence == last_precedence))
                    {
                        break;
                    }
                }
                continue;
            }

            self.bump_any(); // bump operator
            let rhs_start = self.cur_start();
            let rhs = self.parse_binary_expression_or_higher(left_precedence);

            lhs = if kind.is_logical_operator() {
                let span = self.end_span(lhs_start);
                let op = map_logical_operator(kind);
                // check mixed coalesce
                if op == LogicalOperator::Coalesce {
                    let is_unparenthesized_logical = |expr: &Expression<'a>, start: u32| {
                        matches!(expr, Expression::LogicalExpression(expr)
                            if expr.span.start == start
                                && matches!(expr.operator, LogicalOperator::And | LogicalOperator::Or))
                    };
                    if is_unparenthesized_logical(&lhs, lhs_start)
                        || is_unparenthesized_logical(&rhs, rhs_start)
                    {
                        self.error(diagnostics::mixed_coalesce(span));
                    }
                }
                Expression::new_logical_expression(span, lhs, op, rhs, self)
            } else {
                // The precedence table contains only binary/logical operators and `as`/`satisfies`.
                // The other categories have already been handled above.
                debug_assert!(kind.is_binary_operator());
                let span = self.end_span(lhs_start);
                let op = map_binary_operator(kind);
                if op == BinaryOperator::Exponential && !lhs_parenthesized {
                    let mut operand = &lhs;
                    loop {
                        operand = match operand {
                            Expression::TSAsExpression(expr) => &expr.expression,
                            Expression::TSSatisfiesExpression(expr) => &expr.expression,
                            _ => break,
                        };
                    }
                    let diagnostic = match operand {
                        Expression::AwaitExpression(_) => Some(
                            diagnostics::unary_exponentiation_left_operand("await", operand.span()),
                        ),
                        Expression::UnaryExpression(unary) => {
                            Some(diagnostics::unary_exponentiation_left_operand(
                                unary.operator.as_str(),
                                operand.span(),
                            ))
                        }
                        Expression::TSTypeAssertion(_) => Some(
                            diagnostics::type_assertion_exponentiation_left_operand(operand.span()),
                        ),
                        _ => None,
                    };
                    if let Some(diagnostic) = diagnostic {
                        self.error(diagnostic);
                    }
                }
                Expression::new_binary_expression(span, lhs, op, rhs, self)
            };
            last_operand_precedence = Some(left_precedence);
        }

        lhs
    }

    /// Section 13.14 Conditional Expression
    /// `ConditionalExpression`[In, Yield, Await] :
    ///     `ShortCircuitExpression`[?In, ?Yield, ?Await]
    ///     `ShortCircuitExpression`[?In, ?Yield, ?Await] ? `AssignmentExpression`[+In, ?Yield, ?Await] : `AssignmentExpression`[?In, ?Yield, ?Await]
    #[expect(clippy::inline_always)]
    #[inline(always)]
    fn parse_conditional_expression_rest(
        &mut self,
        lhs_start: u32,
        lhs: Expression<'a>,
        allow_return_type_in_arrow_function: bool,
    ) -> Expression<'a> {
        let question_span = self.token.span();
        if !self.eat(Kind::Question) {
            return lhs;
        }
        self.parse_conditional_expression_after_question(
            lhs_start,
            lhs,
            question_span,
            allow_return_type_in_arrow_function,
        )
    }

    /// Parse the rest of a `ConditionalExpression` whose `?` has been consumed.
    #[expect(clippy::inline_always)]
    #[inline(always)]
    pub(super) fn parse_conditional_expression_after_question(
        &mut self,
        lhs_start: u32,
        lhs: Expression<'a>,
        question_span: Span,
        allow_return_type_in_arrow_function: bool,
    ) -> Expression<'a> {
        let consequent = self.context_add(Context::In, |p| {
            p.parse_assignment_expression_or_higher_impl(
                /* allow_return_type_in_arrow_function */ false,
            )
        });
        self.expect_conditional_alternative(question_span);
        let alternate =
            self.parse_assignment_expression_or_higher_impl(allow_return_type_in_arrow_function);
        Expression::new_conditional_expression(
            self.end_span(lhs_start),
            lhs,
            consequent,
            alternate,
            self,
        )
    }

    /// `AssignmentExpression`[In, Yield, Await] :
    pub(crate) fn parse_assignment_expression_or_higher(&mut self) -> Expression<'a> {
        self.parse_assignment_expression_or_higher_impl(
            /* allow_return_type_in_arrow_function */ true,
        )
    }

    pub(crate) fn parse_assignment_expression_or_higher_impl(
        &mut self,
        allow_return_type_in_arrow_function: bool,
    ) -> Expression<'a> {
        let no_side_effects_comments =
            self.lexer.trivia_builder.previous_token_no_side_effects_comments();
        let start = self.cur_start();
        let lhs_parenthesized = self.at(Kind::LParen);
        let kind = self.cur_kind();
        let lhs = if matches!(kind, Kind::Ident | Kind::This) || kind.is_literal() {
            let pure_comments = self.lexer.trivia_builder.previous_token_pure_comments();
            let primary = match kind {
                Kind::Ident => {
                    let (span, name) = self.parse_identifier_kind(Kind::Ident);
                    // Only allocate an identifier reference once the following token
                    // establishes that this is an expression rather than an arrow head.
                    if self.at(Kind::Arrow) {
                        let binding = BindingIdentifier::new(span, name, self);
                        let mut arrow_expr = self.parse_simple_arrow_function_expression(
                            start,
                            binding,
                            /* async */ false,
                            allow_return_type_in_arrow_function,
                        );
                        if let Some(comments) = no_side_effects_comments
                            && let Expression::ArrowFunctionExpression(func) = &mut arrow_expr
                        {
                            func.pure = true;
                            self.lexer
                                .trivia_builder
                                .mark_no_side_effects_comments_applied(comments);
                        }
                        return arrow_expr;
                    }
                    Expression::new_identifier(span, name, self)
                }
                Kind::This => self.parse_this_expression(),
                _ => self.parse_literal_expression(),
            };
            // The leaf is complete when the next token is an expression delimiter.
            if matches!(
                self.cur_kind(),
                Kind::Comma
                    | Kind::RParen
                    | Kind::RBrack
                    | Kind::RCurly
                    | Kind::Semicolon
                    | Kind::Colon
            ) {
                return primary;
            }
            let lhs = self.parse_primary_expression_rest(start, primary, pure_comments);
            if kind_to_precedence(self.cur_kind()).is_none() {
                lhs
            } else {
                self.parse_binary_expression_rest(start, lhs, false, Precedence::Comma)
            }
        } else {
            // [+Yield] YieldExpression
            if self.is_yield_expression() {
                return self.parse_yield_expression();
            }
            'parse_lhs: {
                // `() => {}`, `(x) => {}`, `async x => {}`, `<T>(x) => {}`
                let arrow_expr = match kind {
                    Kind::LParen => {
                        let pure_comments =
                            self.lexer.trivia_builder.previous_token_pure_comments();
                        let (expression, is_arrow) = self
                            .parse_parenthesized_expression_or_arrow_function(
                                allow_return_type_in_arrow_function,
                                no_side_effects_comments,
                            );
                        if !is_arrow {
                            break 'parse_lhs self.parse_cover_expression_rest(
                                start,
                                expression,
                                pure_comments,
                                /* lhs_parenthesized */ true,
                            );
                        }
                        Some(expression)
                    }
                    Kind::Async => {
                        let pure_comments =
                            self.lexer.trivia_builder.previous_token_pure_comments();
                        match self.try_parse_async_arrow_function_or_call(
                            allow_return_type_in_arrow_function,
                        ) {
                            Some((expression, /* is_arrow */ false)) => {
                                break 'parse_lhs self.parse_cover_expression_rest(
                                    start,
                                    expression,
                                    pure_comments,
                                    /* lhs_parenthesized */ false,
                                );
                            }
                            Some((expression, _)) => Some(expression),
                            None => None,
                        }
                    }
                    // `<div />`, `<T,>(x) => {}`
                    Kind::LAngle if self.source_type.is_jsx() => {
                        // In a JSX file, `<` can only start JSX.
                        // Checking here skips the checkpoint which TSX needs.
                        let (expression, is_arrow) = if self.is_ts {
                            self.parse_jsx_expression_or_generic_arrow_function(
                                allow_return_type_in_arrow_function,
                            )
                        } else {
                            (self.parse_jsx_operand(), false)
                        };
                        if !is_arrow {
                            break 'parse_lhs if kind_to_precedence(self.cur_kind()).is_none() {
                                expression
                            } else {
                                self.parse_binary_expression_rest(
                                    start,
                                    expression,
                                    /* lhs_parenthesized */ false,
                                    Precedence::Comma,
                                )
                            };
                        }
                        Some(expression)
                    }
                    // `<T>(x) => {}` in TS. JSX and TSX files take the branch above.
                    // In JS, `<` here is a syntax error, so it's not worth checking `is_ts` first.
                    Kind::LAngle => self.try_parse_generic_arrow_function_expression(
                        allow_return_type_in_arrow_function,
                    ),
                    _ => None,
                };
                if let Some(mut arrow_expr) = arrow_expr {
                    if let Some(comments) = no_side_effects_comments
                        && let Expression::ArrowFunctionExpression(func) = &mut arrow_expr
                    {
                        func.pure = true;
                        self.lexer.trivia_builder.mark_no_side_effects_comments_applied(comments);
                    }
                    return arrow_expr;
                }
                self.parse_binary_expression_or_higher(Precedence::Comma)
            }
        };
        let lhs_parenthesized_span = lhs_parenthesized.then(|| self.end_span(start));
        let kind = self.cur_kind();

        // `x => {}`
        if kind == Kind::Arrow
            && let Expression::Identifier(ident) = &lhs
        {
            let binding = BindingIdentifier::new(ident.span, ident.name, self);
            let mut arrow_expr = self.parse_simple_arrow_function_expression(
                start,
                binding,
                /* async */ false,
                allow_return_type_in_arrow_function,
            );
            if let Some(comments) = no_side_effects_comments
                && let Expression::ArrowFunctionExpression(func) = &mut arrow_expr
            {
                func.pure = true;
                self.lexer.trivia_builder.mark_no_side_effects_comments_applied(comments);
            }
            return arrow_expr;
        }

        if kind.is_assignment_operator() {
            return self.parse_assignment_expression_recursive(
                start,
                lhs,
                lhs_parenthesized_span,
                allow_return_type_in_arrow_function,
            );
        }

        let mut expr = if self.at(Kind::Question) {
            self.parse_conditional_expression_rest(start, lhs, allow_return_type_in_arrow_function)
        } else {
            lhs
        };

        if let Some(comments) = no_side_effects_comments {
            self.apply_no_side_effects_comments_to_function(comments, &mut expr);
        }

        expr
    }

    /// Parse what follows the primary expression that a cover grammar produced:
    /// a parenthesized expression, or the call `async(…)`.
    #[inline(never)]
    fn parse_cover_expression_rest(
        &mut self,
        start: u32,
        primary: Expression<'a>,
        pure_comments: Option<(u32, NonZeroU32)>,
        lhs_parenthesized: bool,
    ) -> Expression<'a> {
        let lhs = self.parse_primary_expression_rest(start, primary, pure_comments);
        if kind_to_precedence(self.cur_kind()).is_none() {
            lhs
        } else {
            self.parse_binary_expression_rest(start, lhs, lhs_parenthesized, Precedence::Comma)
        }
    }

    /// Parse the rest of an `AssignmentExpression` that starts with `primary`, which must not
    /// be parenthesized and cannot be the parameter of an arrow function.
    pub(super) fn parse_assignment_expression_rest(
        &mut self,
        start: u32,
        primary: Expression<'a>,
        pure_comments: Option<(u32, NonZeroU32)>,
    ) -> Expression<'a> {
        let lhs = self.parse_primary_expression_rest(start, primary, pure_comments);
        let lhs = if kind_to_precedence(self.cur_kind()).is_none() {
            lhs
        } else {
            self.parse_binary_expression_rest(start, lhs, false, Precedence::Comma)
        };
        let kind = self.cur_kind();
        if kind.is_assignment_operator() {
            return self.parse_assignment_expression_recursive(
                start, lhs, None, /* allow_return_type_in_arrow_function */ true,
            );
        }
        if kind == Kind::Question {
            return self.parse_conditional_expression_rest(
                start, lhs, /* allow_return_type_in_arrow_function */ true,
            );
        }
        lhs
    }

    #[cold]
    #[inline(never)]
    fn apply_pure_comments_to_call(
        &mut self,
        comments: (u32, NonZeroU32),
        expr: &mut Expression<'a>,
        primary: Address,
    ) {
        if Self::set_pure_on_call_or_new_expr(expr, primary) {
            self.lexer.trivia_builder.mark_pure_comments_applied(comments);
        }
    }

    #[cold]
    #[inline(never)]
    fn apply_no_side_effects_comments_to_function(
        &mut self,
        comments: (u32, NonZeroU32),
        expr: &mut Expression<'a>,
    ) {
        if Self::set_pure_on_function_expr(expr) {
            self.lexer.trivia_builder.mark_no_side_effects_comments_applied(comments);
        }
    }

    /// Mark the call or `new` that a pure annotation before `expr` refers to.
    ///
    /// `primary` is the address of the primary expression at the start of `expr`. The member
    /// accesses and calls parsed after it are walked from the outside in, so an unparenthesized
    /// member chain applies the annotation to its innermost call (`/* #__PURE__ */ a().b` marks
    /// `a()`), as Rollup, Terser, and SWC do. The walk stops at the primary, whose own member
    /// accesses are not looked through; see [`Self::set_pure_on_lone_call`].
    fn set_pure_on_call_or_new_expr(expr: &mut Expression<'a>, primary: Address) -> bool {
        let mut expr = expr;
        loop {
            if expr.address() == primary {
                return Self::set_pure_on_lone_call(expr);
            }
            expr = match expr {
                Expression::CallExpression(call_expr) => {
                    call_expr.pure = true;
                    return true;
                }
                Expression::NewExpression(new_expr) => {
                    new_expr.pure = true;
                    return true;
                }
                expr @ match_member_expression!(Expression) => {
                    expr.to_member_expression_mut().object_mut()
                }
                Expression::ChainExpression(chain_expr) => match &mut chain_expr.expression {
                    ChainElement::CallExpression(call_expr) => {
                        call_expr.pure = true;
                        return true;
                    }
                    element @ match_member_expression!(ChainElement) => {
                        element.to_member_expression_mut().object_mut()
                    }
                    ChainElement::TSNonNullExpression(non_null_expr) => {
                        &mut non_null_expr.expression
                    }
                },
                // Step through one wrapper at a time, so the walk cannot skip past the primary
                // (`(a().b)!.c`).
                Expression::ParenthesizedExpression(e) => &mut e.expression,
                Expression::TSAsExpression(e) => &mut e.expression,
                Expression::TSSatisfiesExpression(e) => &mut e.expression,
                Expression::TSInstantiationExpression(e) => &mut e.expression,
                Expression::TSNonNullExpression(e) => &mut e.expression,
                Expression::TSTypeAssertion(e) => &mut e.expression,
                _ => return false,
            };
        }
    }

    /// Mark `expr`, the primary expression that a pure annotation precedes, if it is a call
    /// or `new`.
    ///
    /// A parenthesized primary is unwrapped, but member accesses inside it are not looked
    /// through. The annotation precedes `(`, so it applies only when the parentheses contain
    /// nothing but a call: `/* #__PURE__ */ (a().b)` does not mark `a()`.
    /// <https://github.com/javascript-compiler-hints/compiler-notations-spec/blob/main/pure-notation/pure-notation-spec.md>
    /// The primary is matched by node, not by `ParenthesizedExpression`, so this also works with
    /// `preserve_parens: false`. An unparenthesized primary is never a member access or call,
    /// so the same rule applies to it.
    fn set_pure_on_lone_call(expr: &mut Expression<'a>) -> bool {
        match expr.get_inner_expression_mut() {
            Expression::CallExpression(call_expr) => {
                call_expr.pure = true;
                true
            }
            Expression::NewExpression(new_expr) => {
                new_expr.pure = true;
                true
            }
            Expression::ChainExpression(chain_expr) => match &mut chain_expr.expression {
                ChainElement::CallExpression(call_expr) => {
                    call_expr.pure = true;
                    true
                }
                // `(a?.()!)`
                ChainElement::TSNonNullExpression(non_null_expr) => {
                    Self::set_pure_on_lone_call(&mut non_null_expr.expression)
                }
                _ => false,
            },
            _ => false,
        }
    }

    pub(crate) fn set_pure_on_function_expr(expr: &mut Expression<'a>) -> bool {
        match expr {
            Expression::FunctionExpression(func) => {
                func.pure = true;
                true
            }
            Expression::ArrowFunctionExpression(func) => {
                func.pure = true;
                true
            }
            _ => false,
        }
    }

    fn parse_assignment_expression_recursive(
        &mut self,
        start: u32,
        lhs: Expression<'a>,
        left_parenthesized_span: Option<Span>,
        allow_return_type_in_arrow_function: bool,
    ) -> Expression<'a> {
        let operator = map_assignment_operator(self.cur_kind());
        // 13.15.5 Destructuring Assignment
        // LeftHandSideExpression = AssignmentExpression
        // is converted to
        // AssignmentPattern[Yield, Await] :
        //    ObjectAssignmentPattern
        //    ArrayAssignmentPattern
        if let Some(span) = left_parenthesized_span {
            //  `({}) = x;`, `([]) = x;`
            if matches!(lhs, Expression::ObjectExpression(_) | Expression::ArrayExpression(_)) {
                return self.fatal_error(diagnostics::invalid_assignment(span));
            }
        }
        // A destructuring pattern target is only valid with `=`, not a compound operator.
        if operator != AssignmentOperator::Assign
            && matches!(lhs, Expression::ObjectExpression(_) | Expression::ArrayExpression(_))
        {
            self.error(diagnostics::assignment_is_not_simple(lhs.span()));
        }
        let left = AssignmentTarget::cover(lhs, self);
        self.bump_any();
        let right =
            self.parse_assignment_expression_or_higher_impl(allow_return_type_in_arrow_function);
        Expression::new_assignment_expression(self.end_span(start), operator, left, right, self)
    }

    /// Section 13.16 Sequence Expression
    fn parse_sequence_expression(
        &mut self,
        start: u32,
        first_expression: Expression<'a>,
    ) -> Expression<'a> {
        let mut first = Some(first_expression);
        let expressions = self.collect_list(|p| {
            first
                .take()
                .or_else(|| p.eat(Kind::Comma).then(|| p.parse_assignment_expression_or_higher()))
        });
        Expression::new_sequence_expression(self.end_span(start), expressions, self)
    }

    /// Check if the current `await` token is unambiguously an await expression.
    ///
    /// Based on Babel's `isAmbiguousPrefixOrIdentifier` (inverted) and
    /// TypeScript's `nextTokenIsIdentifierOrKeywordOrLiteralOnSameLine`.
    ///
    /// Returns `true` when await is definitely an await expression (not ambiguous).
    ///
    /// Unambiguous cases (returns `true`):
    /// - Next token is identifier, keyword, or literal on same line, except the cases below
    /// - Next token is `~`, or `!` in JavaScript, on same line
    ///
    /// Ambiguous cases (returns `false`):
    /// - Line break after `await` (could be ASI)
    /// - Next token is `+` `-` (could be binary operator or unary prefix)
    /// - Next token is `(` `[` (could be call/member or grouping/array)
    /// - Next token is template literal
    /// - Next token is `of` (for-await-of ambiguity: `for (await of [])`)
    /// - Next tokens form an `await using` declaration
    /// - Next token is `/` (division or regex literal)
    /// - Next token cannot start an expression (`)`, `}`, `;`, etc.)
    fn is_unambiguous_await(&mut self) -> bool {
        let token = self.lexer.peek_token();

        // Line break after await makes it ambiguous (could be ASI)
        if token.is_on_new_line() {
            return false;
        }

        let kind = token.kind();

        // Special case: `await of` is ambiguous (for-await-of loop)
        if kind == Kind::Of {
            return false;
        }

        // Only reserve `await using` for a declaration when a binding identifier follows.
        if kind == Kind::Using && self.is_using_statement() {
            return false;
        }

        // `!` and `~` cannot follow an identifier, except a TypeScript non-null assertion `await!`.
        if kind == Kind::Tilde || (kind == Kind::Bang && !self.is_ts) {
            return true;
        }

        // Returns true for identifiers, keywords, and literals (not binary operators)
        kind.is_after_await_or_yield()
    }

    /// ``AwaitExpression`[Yield]` :
    ///     await `UnaryExpression`[?Yield, +Await]
    fn parse_await_expression(&mut self, lhs_start: u32) -> Expression<'a> {
        // Case 1: In await context (async function, module top-level, unambiguous mode top-level)
        // Always parse as await expression
        if self.ctx.has_await() {
            let start = self.cur_start();
            let await_token = self.cur_token();
            self.bump_any(); // consume `await`
            // In a list that may be the parameters of an arrow function, `(await) => {}`,
            // `await` without an operand is the name of a parameter. Report it as such, as
            // parsing the list as parameters would, and carry on with the identifier.
            if matches!(
                self.cur_kind(),
                Kind::RParen | Kind::RBrack | Kind::RCurly | Kind::Comma | Kind::Colon | Kind::Eq
            ) && self.state.cover_depth > 0
            {
                return self.parse_await_as_identifier(await_token);
            }
            let argument = self.parse_unary_expression_or_higher(self.cur_start());
            return Expression::new_await_expression(self.end_span(start), argument, self);
        }

        // An async arrow function that this may be a parameter of reserves `await`.
        self.state.mentions_await = true;

        // Case 2: Not in await context, but unambiguously an await expression
        // Parse as await expression and report error for better diagnostics
        // This matches Babel's behavior: report "await only allowed in async" error
        //
        // At top level in unambiguous mode: unambiguous await upgrades the file to ESM
        // (like Babel's `sawUnambiguousESM`). We defer the error with `error_on_script` -
        // it will be discarded when we upgrade to ESM.
        //
        // Inside a function: await is always invalid in non-async functions, even in ESM.
        // Report error immediately.
        if self.is_unambiguous_await() {
            let start = self.cur_start();

            if self.ctx.has_top_level() {
                // At top level - upgrade to ESM immediately (like Babel's `sawUnambiguousESM`)
                self.module_record_builder.set_module_syntax();
                // Defer error - will be discarded when we upgrade to ESM
                self.error_on_script(diagnostics::await_expression(self.cur_token().span()));
            } else {
                // Inside a function - await is always invalid in non-async function
                self.error(diagnostics::await_expression(self.cur_token().span()));
            }

            self.bump_any(); // consume `await`
            // Parse argument with await context enabled for this expression
            self.ctx = self.ctx.and_await(true);
            let argument = self.parse_unary_expression_or_higher(self.cur_start());
            self.ctx = self.ctx.and_await(false);
            return Expression::new_await_expression(self.end_span(start), argument, self);
        }

        // Case 3: Ambiguous - parse `await` as identifier
        // This applies to scripts where `await` might be identifier or keyword
        // If the source turns out to be a module, the statement is parsed again (`top_level_await.rs`)
        self.parse_update_expression(lhs_start)
    }

    #[cold]
    #[inline(never)]
    fn parse_await_as_identifier(&mut self, await_token: crate::lexer::Token) -> Expression<'a> {
        let span = await_token.span();
        self.error(diagnostics::identifier_async("await", span));
        let name = if await_token.escaped() {
            self.lexer.get_string(await_token)
        } else {
            self.token_source(&await_token)
        };
        Expression::new_identifier(span, self.ident(name), self)
    }

    fn parse_decorated_expression(&mut self) -> Expression<'a> {
        let start = self.cur_start();
        let decorators = self.parse_decorators();
        let modifiers = self.parse_modifiers(false, false);
        if self.at(Kind::Class) {
            self.parse_class_expression(start, &modifiers, decorators)
        } else {
            self.unexpected()
        }
    }

    pub(crate) fn parse_decorators(&mut self) -> ArenaVec<'a, Decorator<'a>> {
        self.collect_list(|p| p.at(Kind::At).then(|| p.parse_decorator()))
    }

    /// `Decorator`[Yield, Await]:
    ///   @ `DecoratorMemberExpression`[?Yield, ?Await]
    ///   @ `DecoratorParenthesizedExpression`[?Yield, ?Await]
    ///   @ `DecoratorCallExpression`[?Yield, ?Await]
    ///
    /// `DecoratorMemberExpression`[Yield, Await]:
    ///   `IdentifierReference`[?Yield, ?Await]
    ///   `DecoratorMemberExpression`[?Yield, ?Await] . `IdentifierName`
    ///   `DecoratorMemberExpression`[?Yield, ?Await] . `PrivateIdentifier`
    ///
    /// `DecoratorCallExpression`[Yield, Await]:
    ///   `DecoratorMemberExpression`[?Yield, ?Await] `Arguments`[?Yield, ?Await]
    ///
    /// `DecoratorParenthesizedExpression`[Yield, Await]:
    ///   ( `Expression`[+In, ?Yield, ?Await] )
    ///
    /// The expression is parsed as a `LeftHandSideExpression` (with `[` excluded by
    /// [`Context::Decorator`]) and then checked against the grammar above.
    pub(crate) fn parse_decorator(&mut self) -> Decorator<'a> {
        let start = self.cur_start();
        self.bump_any(); // bump @
        let expr_start = self.cur_start();
        let is_parenthesized = self.at(Kind::LParen);
        let expr = self.context_add(Context::Decorator, Self::parse_lhs_expression_or_higher);
        // TypeScript's parser accepts any `LeftHandSideExpression` here and only its type checker
        // reports TS1497, which `experimentalDecorators` code such as
        // `@http.controller('hooks').middleware(M)` relies on. The parser cannot tell the two
        // decorator modes apart, so only enforce the grammar outside TypeScript.
        if !self.is_ts && !self.has_fatal_error() {
            self.check_decorator_expression(&expr, expr_start, is_parenthesized);
        }
        Decorator::new(self.end_span(start), expr, self)
    }

    /// Report a decorator expression that is not a `DecoratorMemberExpression`,
    /// `DecoratorCallExpression` or `DecoratorParenthesizedExpression`.
    fn check_decorator_expression(
        &mut self,
        expr: &Expression<'a>,
        expr_start: u32,
        is_parenthesized: bool,
    ) {
        // Optional chains are already reported while parsing.
        if matches!(expr, Expression::ChainExpression(_)) {
            return;
        }
        let error = if is_parenthesized {
            // `@(expr)` is valid only when nothing follows the closing `)`. Without `preserve_parens`,
            // the parenthesized expression starts after `(`, while a suffixed one such as `(a)(b)`
            // starts at `(`.
            let is_parenthesized_head = |e: &Expression<'a>| {
                matches!(e, Expression::ParenthesizedExpression(_)) || e.span().start != expr_start
            };
            match expr {
                expr if is_parenthesized_head(expr) => return,
                Expression::CallExpression(call) if is_parenthesized_head(&call.callee) => {
                    diagnostics::decorator_arguments_outside_parentheses(expr.span())
                }
                _ => diagnostics::decorator_expression_not_parenthesized(expr.span()),
            }
        } else {
            let is_valid = match expr {
                Expression::CallExpression(call) => call.callee.is_decorator_member_expression(),
                expr => expr.is_decorator_member_expression(),
            };
            if is_valid {
                return;
            }
            diagnostics::decorator_expression_not_parenthesized(expr.span())
        };
        self.error(error);
    }

    fn is_yield_expression(&mut self) -> bool {
        if self.at(Kind::Yield) {
            if self.ctx.has_yield() {
                return true;
            }
            // Outside a generator, `yield` is an identifier, but parse a `YieldExpression` anyway
            // when an operand follows on the same line, to report it. In a `for` head, where `in`
            // is not an operator, `of` is the delimiter of `for (yield of xs)` instead.
            let token = self.lexer.peek_token();
            let kind = token.kind();
            return !token.is_on_new_line()
                && kind.is_after_await_or_yield()
                && (kind != Kind::Of || self.ctx.has_in());
        }
        false
    }
}
