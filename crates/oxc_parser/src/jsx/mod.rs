//! [JSX](https://facebook.github.io/jsx)

use oxc_allocator::{Allocator, ArenaBox, ArenaVec, Dummy};
use oxc_ast::ast::*;
use oxc_span::{GetSpan, Span};
use oxc_str::Str;

use crate::{
    Context, ParserConfig as Config, ParserImpl, cursor::ParserCheckpoint, diagnostics,
    js::Tristate, lexer::Kind,
};

/// Represents either a closing JSX element or fragment.
enum JSXClosing<'a> {
    /// [`JSXClosingElement`]
    Element(ArenaBox<'a, JSXClosingElement<'a>>),
    /// [`JSXClosingFragment`]
    Fragment(JSXClosingFragment),
}

impl<'a> Dummy<'a> for JSXClosing<'a> {
    fn dummy(allocator: &'a Allocator) -> Self {
        JSXClosing::Fragment(Dummy::dummy(allocator))
    }
}

impl<'a, C: Config> ParserImpl<'a, C> {
    pub(crate) fn parse_jsx_expression(&mut self) -> Expression<'a> {
        let start = self.cur_start();
        self.bump_any(); // bump `<`
        self.parse_jsx_expression_after_l_angle(start)
    }

    /// Parse a JSX element or fragment whose `<` has been consumed.
    fn parse_jsx_expression_after_l_angle(&mut self, start: u32) -> Expression<'a> {
        let kind = self.cur_kind();
        let expr = if kind == Kind::RAngle {
            Expression::JSXFragment(self.parse_jsx_fragment(start, false))
        } else if kind.is_identifier_or_keyword() {
            Expression::JSXElement(self.parse_jsx_element(start, false))
        } else {
            return self.unexpected();
        };
        self.check_adjacent_jsx_elements();
        expr
    }

    /// A top-level JSX element/fragment immediately followed by `<` is a second,
    /// adjacent JSX element that isn't wrapped in an enclosing tag, e.g.
    /// `<div></div><span></span>`.
    #[inline]
    fn check_adjacent_jsx_elements(&mut self) {
        if self.at(Kind::LAngle) && self.fatal_error.is_none() {
            self.set_fatal_error(diagnostics::adjacent_jsx_elements(self.cur_token().span()));
        }
    }

    /// Parse the JSX element or fragment, or the arrow function with type parameters,
    /// that the `<` at the start of an `AssignmentExpression` begins in a TSX file.
    ///
    /// ```text
    /// JSXFragment       : `<` `>` JSXChildren? `<` `/` `>`
    /// JSXOpeningElement : `<` JSXElementName TypeArguments? JSXAttributes? `/`? `>`
    /// ArrowFunction     : `<` TypeParameter (`,` TypeParameter)* `,`? `>` ArrowFormalParameters `=>` ConciseBody
    /// TypeParameter     : `const`? BindingIdentifier (`extends` Type)? (`=` Type)?
    /// ```
    ///
    /// The two differ at the token after the name, which a JSX element reads anyway, see
    /// [`Self::is_generic_arrow_function_expression_after_jsx_name`]. So parse `<` and the name
    /// as JSX, and go back to `<` only if `,`, `=` or `extends` follows the name and the name
    /// can be an identifier here, which a reserved `await` or `yield` can't. Every other JSX
    /// element or fragment is parsed without reading a token twice.
    ///
    /// Returns the expression, and whether it is an arrow function.
    pub(crate) fn parse_jsx_expression_or_generic_arrow_function(
        &mut self,
        allow_return_type_in_arrow_function: bool,
    ) -> (Expression<'a>, bool) {
        debug_assert!(self.at(Kind::LAngle) && self.source_type.is_jsx() && self.is_ts);
        let checkpoint = self.checkpoint();
        let start = self.cur_start();
        self.bump_any(); // `<`
        let kind = self.cur_kind();

        // `<T`: an element name, or the name of a type parameter.
        if kind.is_binding_identifier() {
            let (name_span, name, contains_dash) = self.bump_jsx_identifier();
            // Only these tokens can follow the name of a type parameter and not that of an element.
            if matches!(self.cur_kind(), Kind::Comma | Kind::Eq | Kind::Extends)
                && !contains_dash
                && kind.is_identifier_reference(self.ctx.has_yield(), self.ctx.has_await())
            {
                let arrow = self.is_generic_arrow_function_expression_after_jsx_name();
                return self.parse_generic_arrow_function_or_jsx_expression(
                    checkpoint,
                    arrow,
                    allow_return_type_in_arrow_function,
                );
            }
            // It is an element name. No node has been created for it until now.
            let identifier = JSXIdentifier::new(name_span, name, self);
            let name = self.parse_jsx_element_name_rest(name_span.start, identifier, contains_dash);
            let element = self.parse_jsx_element_rest(start, name, false);
            self.check_adjacent_jsx_elements();
            return (Expression::JSXElement(element), false);
        }

        // `<const T,>() => …`, or an element named `const`.
        if kind == Kind::Const {
            self.bump_any(); // `const`
            self.bump_any(); // the name
            let arrow = self.is_generic_arrow_function_expression_after_jsx_name();
            return self.parse_generic_arrow_function_or_jsx_expression(
                checkpoint,
                arrow,
                allow_return_type_in_arrow_function,
            );
        }

        // `<>`, or a name which cannot be the name of a type parameter: `<this.a />`.
        (self.parse_jsx_expression_after_l_angle(start), false)
    }

    /// Go back to the `<` at `checkpoint`, and parse the arrow function whose type parameters
    /// it starts according to `arrow`. If it does not start one, parse a JSX element.
    fn parse_generic_arrow_function_or_jsx_expression(
        &mut self,
        checkpoint: ParserCheckpoint<'a>,
        arrow: Tristate,
        allow_return_type_in_arrow_function: bool,
    ) -> (Expression<'a>, bool) {
        self.rewind(checkpoint);
        match self
            .parse_generic_arrow_function_expression(arrow, allow_return_type_in_arrow_function)
        {
            Some(arrow) => (arrow, true),
            None => (self.parse_jsx_expression(), false),
        }
    }

    /// `JSXFragment` :
    ///   < > `JSXChildren_opt` < / >
    fn parse_jsx_fragment(
        &mut self,
        start: u32,
        in_jsx_child: bool,
    ) -> ArenaBox<'a, JSXFragment<'a>> {
        debug_assert!(self.at(Kind::RAngle));
        self.advance_for_jsx_child();
        let opening_fragment = JSXOpeningFragment::new(self.end_span(start), self);
        let (children, closing) = self.parse_jsx_children_and_closing(in_jsx_child);
        let closing_fragment = match closing {
            JSXClosing::Fragment(f) => f,
            JSXClosing::Element(e) => {
                // Got a closing element when expecting a closing fragment
                self.error(diagnostics::jsx_fragment_no_match(
                    opening_fragment.span,
                    e.name.span(),
                ));
                JSXClosingFragment::new(e.span, self)
            }
        };
        JSXFragment::boxed(self.end_span(start), opening_fragment, children, closing_fragment, self)
    }

    /// `JSXElement` :
    ///   `JSXSelfClosingElement`
    ///   `JSXOpeningElement` `JSXChildren_opt` `JSXClosingElement`
    /// `in_jsx_child`:
    ///     used for telling `JSXClosingElement` to parse the next jsx child or not
    ///     true when inside jsx element, false when at top level expression
    fn parse_jsx_element(
        &mut self,
        start: u32,
        in_jsx_child: bool,
    ) -> ArenaBox<'a, JSXElement<'a>> {
        let name = self.parse_jsx_element_name();
        self.parse_jsx_element_rest(start, name, in_jsx_child)
    }

    /// Parse the rest of a `JSXElement` after the `JSXElementName` of its opening element.
    fn parse_jsx_element_rest(
        &mut self,
        start: u32,
        name: JSXElementName<'a>,
        in_jsx_child: bool,
    ) -> ArenaBox<'a, JSXElement<'a>> {
        let (opening_element, self_closing) =
            self.parse_jsx_opening_element(start, name, in_jsx_child);
        let (children, closing_element) = if self_closing {
            (ArenaVec::new_in(self), None)
        } else {
            let (children, closing) = self.parse_jsx_children_and_closing(in_jsx_child);
            let closing_element = match closing {
                JSXClosing::Element(e) => {
                    if !Self::jsx_element_name_eq(&opening_element.name, &e.name) {
                        self.error(diagnostics::jsx_element_no_match(
                            opening_element.name.span(),
                            e.name.span(),
                            opening_element.name.span().source_text(self.source_text),
                        ));
                    }
                    e
                }
                JSXClosing::Fragment(f) => {
                    // Got a closing fragment when expecting a closing element
                    return self.fatal_error(diagnostics::jsx_element_no_match(
                        opening_element.name.span(),
                        f.span,
                        opening_element.name.span().source_text(self.source_text),
                    ));
                }
            };
            (children, Some(closing_element))
        };
        JSXElement::boxed(self.end_span(start), opening_element, children, closing_element, self)
    }

    /// `JSXOpeningElement` :
    /// < `JSXElementName` `JSXAttributes_opt` >
    ///
    /// The cursor is after `name`.
    fn parse_jsx_opening_element(
        &mut self,
        start: u32,
        name: JSXElementName<'a>,
        in_jsx_child: bool,
    ) -> (
        ArenaBox<'a, JSXOpeningElement<'a>>,
        bool, // `true` if self-closing
    ) {
        // <Component<TsType> for tsx
        let type_arguments = if self.is_ts { self.try_parse_type_arguments() } else { None };
        let attributes = self.parse_jsx_attributes();
        let self_closing = self.eat(Kind::Slash);
        if !self_closing || in_jsx_child {
            self.expect_jsx_child(Kind::RAngle);
        } else {
            self.expect(Kind::RAngle);
        }
        let elem =
            JSXOpeningElement::boxed(self.end_span(start), name, type_arguments, attributes, self);
        (elem, self_closing)
    }

    /// `JSXElementName` :
    ///   `JSXIdentifier`
    ///   `JSXNamespacedName`
    ///   `JSXMemberExpression`
    fn parse_jsx_element_name(&mut self) -> JSXElementName<'a> {
        let start = self.cur_start();
        let (identifier, contains_dash) = self.parse_jsx_identifier();
        self.parse_jsx_element_name_rest(start, identifier, contains_dash)
    }

    /// Parse the rest of a `JSXElementName` after its first `JSXIdentifier`, which starts
    /// at `start`.
    #[expect(clippy::inline_always)]
    #[inline(always)] // One body for the two ways the first identifier is read.
    fn parse_jsx_element_name_rest(
        &mut self,
        start: u32,
        identifier: JSXIdentifier<'a>,
        contains_dash: bool,
    ) -> JSXElementName<'a> {
        // <namespace:property />
        if self.eat(Kind::Colon) {
            let (property, _) = self.parse_jsx_identifier();
            return JSXElementName::new_namespaced_name(
                self.end_span(start),
                identifier,
                property,
                self,
            );
        }

        // <member.foo.bar />
        if self.at(Kind::Dot) {
            return JSXElementName::MemberExpression(
                self.parse_jsx_member_expression(start, &identifier),
            );
        }

        // Determine if this JSX element name is a reference (component) or an intrinsic element.
        // References (components) are:
        // - ASCII names that start with uppercase letter, `_` or `$`: `<Foo>`, `<_foo>`, `<$foo>`
        // - All non-ASCII names (e.g., Unicode identifiers like `<테스트>`)
        // - Names without hyphens (hyphenated names like `<my-element>` are custom elements)
        // https://babeljs.io/repl#?code_lz=DwMQ9mAED0B8DcAoYAzCMHIPpqnJwAJLhkkA&presets=react
        //
        // In case of a fatal error in `parse_jsx_identifier`, `name` is an empty string,
        // so `!contains_dash` check must be first to avoid a panic in `name.as_bytes()[0]`.
        //
        // The identifier has already been validated by `parse_jsx_identifier`,
        // so for ASCII characters we know it can only be `a-z`, `A-Z`, `_` or `$`.
        // The 3-arm match below compiles down to a single `cmp` instruction.
        // https://godbolt.org/z/jq3Gd7YrP
        let name = identifier.name.as_str();
        let is_reference = !contains_dash // Exclude hyphenated custom elements
            && match name.as_bytes()[0] {
                // Non-ASCII characters are always treated as references
                b if !b.is_ascii() => true,
                // Matches A-Z, _, $
                b if b < b'a' => true,
                // Matches a-z
                _ => false
            };

        if is_reference {
            JSXElementName::new_identifier_reference(
                identifier.span,
                self.ident(identifier.name.as_str()),
                self,
            )
        } else if name == "this" {
            JSXElementName::new_this_expression(identifier.span, self)
        } else {
            JSXElementName::Identifier(self.alloc(identifier))
        }
    }

    /// `JSXMemberExpression` :
    /// `JSXIdentifier` . `JSXIdentifier`
    /// `JSXMemberExpression` . `JSXIdentifier`
    fn parse_jsx_member_expression(
        &mut self,
        start: u32,
        object: &JSXIdentifier<'a>,
    ) -> ArenaBox<'a, JSXMemberExpression<'a>> {
        let mut object = if object.name == "this" {
            JSXMemberExpressionObject::new_this_expression(object.span, self)
        } else {
            JSXMemberExpressionObject::new_identifier_reference(
                object.span,
                self.ident(object.name.as_str()),
                self,
            )
        };

        let mut span = Span::new(start, 0);
        let mut property = None;

        while self.eat(Kind::Dot) && self.fatal_error.is_none() {
            // <foo.bar.baz>
            if let Some(prop) = property {
                object = JSXMemberExpressionObject::new_member_expression(span, object, prop, self);
            }

            // <foo.bar>
            let (ident, contains_dash) = self.parse_jsx_identifier();
            // `<foo.bar- />` is a syntax error.
            if contains_dash {
                let error = diagnostics::identifier_expected_jsx_no_hyphen(ident.span);
                return self.fatal_error(error);
            }
            property = Some(ident);
            span = self.end_span(span.start);
        }

        if let Some(property) = property {
            return JSXMemberExpression::boxed(self.end_span(span.start), object, property, self);
        }

        self.unexpected()
    }

    /// `JSXChildren` :
    ///   `JSXChild` `JSXChildren_opt`
    /// Parses children and the closing element/fragment in one pass.
    /// Returns `(children, closing)` where closing is either a `JSXClosingElement` or `JSXClosingFragment`.
    fn parse_jsx_children_and_closing(
        &mut self,
        in_jsx_child: bool,
    ) -> (ArenaVec<'a, JSXChild<'a>>, JSXClosing<'a>) {
        let mut closing = None;
        let children = self.collect_list(|p| {
            if p.fatal_error.is_some() {
                // Return dummy closing fragment on fatal error
                let fragment = JSXClosingFragment::new(p.cur_token().span(), p);
                closing = Some(JSXClosing::Fragment(fragment));
                return None;
            }

            let child = match p.cur_kind() {
                Kind::LAngle => {
                    let start = p.cur_start();
                    p.bump_any(); // bump `<`
                    let kind = p.cur_kind();

                    // <> open nested fragment
                    if kind == Kind::RAngle {
                        JSXChild::Fragment(p.parse_jsx_fragment(start, true))
                    } else if kind == Kind::Ident || kind.is_any_keyword() {
                        // <ident open nested element
                        JSXChild::Element(p.parse_jsx_element(start, true))
                    } else if kind == Kind::Slash {
                        // </ closing tag - parse it inline and return
                        p.bump_any(); // bump `/`
                        closing = Some(p.parse_jsx_closing_inline(start, in_jsx_child));
                        return None;
                    } else {
                        // Unexpected token after `<`
                        closing = Some(p.unexpected());
                        return None;
                    }
                }
                Kind::LCurly => {
                    let start = p.cur_start();
                    p.bump_any(); // bump `{`

                    // {...expr}
                    if p.eat(Kind::Dot3) {
                        JSXChild::Spread(p.parse_jsx_spread_child(start))
                    } else {
                        // {expr}
                        JSXChild::ExpressionContainer(
                            p.parse_jsx_expression_container(start, /* in_jsx_child */ true),
                        )
                    }
                }
                // text
                Kind::JSXText => JSXChild::Text(p.parse_jsx_text()),
                _ => {
                    // Unexpected token in JSX children
                    closing = Some(p.unexpected());
                    return None;
                }
            };
            Some(child)
        });
        (children, closing.unwrap())
    }

    /// Parses the closing element or fragment after `</` has been consumed.
    fn parse_jsx_closing_inline(
        &mut self,
        open_angle_start: u32,
        in_jsx_child: bool,
    ) -> JSXClosing<'a> {
        if self.at(Kind::RAngle) {
            // Closing fragment: </>
            if in_jsx_child {
                self.advance_for_jsx_child();
            } else {
                self.advance(Kind::RAngle);
            }
            JSXClosing::Fragment(JSXClosingFragment::new(self.end_span(open_angle_start), self))
        } else {
            // Closing element: </name>
            let name = self.parse_jsx_element_name();
            if in_jsx_child {
                self.expect_jsx_child(Kind::RAngle);
            } else {
                self.expect(Kind::RAngle);
            }
            JSXClosing::Element(JSXClosingElement::boxed(
                self.end_span(open_angle_start),
                name,
                self,
            ))
        }
    }

    ///   { `JSXChildExpression_opt` }
    fn parse_jsx_expression_container(
        &mut self,
        start: u32,
        in_jsx_child: bool,
    ) -> ArenaBox<'a, JSXExpressionContainer<'a>> {
        let expr = if self.at(Kind::RCurly) {
            if in_jsx_child {
                self.advance_for_jsx_child();
            } else {
                self.advance(Kind::RCurly);
            }
            let span = self.end_span(start);

            // Empty expression is not allowed in JSX attribute value
            // e.g. `<C attr={} />`
            if !in_jsx_child {
                self.error(diagnostics::jsx_attribute_value_empty_expression(span));
            }

            // Handle comment between curly braces (ex. `{/* comment */}`)
            //                                            ^^^^^^^^^^^^^ span
            JSXExpression::new_empty_expression(Span::new(span.start + 1, span.end - 1), self)
        } else {
            let expr_start = self.cur_start();
            let expr = JSXExpression::from(self.context_add(Context::In, Self::parse_expr));
            // JSX expressions may not use an unparenthesized comma operator.
            if matches!(&expr, JSXExpression::SequenceExpression(sequence) if sequence.span.start == expr_start)
            {
                self.error(diagnostics::jsx_expressions_may_not_use_the_comma_operator(
                    expr.span(),
                ));
            }
            if in_jsx_child {
                self.expect_jsx_child(Kind::RCurly);
            } else {
                self.expect(Kind::RCurly);
            }
            expr
        };

        JSXExpressionContainer::boxed(self.end_span(start), expr, self)
    }

    /// `JSXChildExpression` :
    ///   { ... `AssignmentExpression` }
    fn parse_jsx_spread_child(&mut self, start: u32) -> ArenaBox<'a, JSXSpreadChild<'a>> {
        let expr = self.context_add(Context::In, Self::parse_expr);
        self.expect_jsx_child(Kind::RCurly);
        JSXSpreadChild::boxed(self.end_span(start), expr, self)
    }

    /// `JSXAttributes` :
    ///   `JSXSpreadAttribute` `JSXAttributes_opt`
    ///   `JSXAttribute` `JSXAttributes_opt`
    fn parse_jsx_attributes(&mut self) -> ArenaVec<'a, JSXAttributeItem<'a>> {
        self.collect_list(|p| {
            let kind = p.cur_kind();
            if matches!(kind, Kind::LAngle | Kind::RAngle | Kind::Slash) || p.fatal_error.is_some()
            {
                return None;
            }
            let attribute = match kind {
                Kind::LCurly => JSXAttributeItem::SpreadAttribute(p.parse_jsx_spread_attribute()),
                _ => JSXAttributeItem::Attribute(p.parse_jsx_attribute()),
            };
            Some(attribute)
        })
    }

    /// `JSXAttribute` :
    ///   `JSXAttributeName` `JSXAttributeInitializer_opt`
    fn parse_jsx_attribute(&mut self) -> ArenaBox<'a, JSXAttribute<'a>> {
        let start = self.cur_start();
        let name = self.parse_jsx_attribute_name();
        let value = if self.at(Kind::Eq) {
            self.advance_for_jsx_attribute_value();
            Some(self.parse_jsx_attribute_value())
        } else {
            None
        };
        JSXAttribute::boxed(self.end_span(start), name, value, self)
    }

    /// `JSXSpreadAttribute` :
    ///   { ... `AssignmentExpression` }
    fn parse_jsx_spread_attribute(&mut self) -> ArenaBox<'a, JSXSpreadAttribute<'a>> {
        let start = self.cur_start();
        self.bump_any(); // bump `{`
        self.expect(Kind::Dot3);
        let argument = self.context(
            Context::In,
            Context::Decorator,
            Self::parse_assignment_expression_or_higher,
        );
        self.expect(Kind::RCurly);
        JSXSpreadAttribute::boxed(self.end_span(start), argument, self)
    }

    /// `JSXAttributeName` :
    ///   `JSXIdentifier`
    ///   `JSXNamespacedName`
    fn parse_jsx_attribute_name(&mut self) -> JSXAttributeName<'a> {
        let start = self.cur_start();
        let (identifier, _) = self.parse_jsx_identifier();

        if self.eat(Kind::Colon) {
            let (property, _) = self.parse_jsx_identifier();
            return JSXAttributeName::new_namespaced_name(
                self.end_span(start),
                identifier,
                property,
                self,
            );
        }

        JSXAttributeName::Identifier(self.alloc(identifier))
    }

    fn parse_jsx_attribute_value(&mut self) -> JSXAttributeValue<'a> {
        match self.cur_kind() {
            Kind::Str => {
                let str_lit = self.parse_known_literal_string();
                JSXAttributeValue::StringLiteral(self.alloc(str_lit))
            }
            Kind::LCurly => {
                let start = self.cur_start();
                self.bump_any(); // bump `{`

                let expr =
                    self.parse_jsx_expression_container(start, /* in_jsx_child */ false);
                JSXAttributeValue::ExpressionContainer(expr)
            }
            Kind::LAngle => match self.parse_jsx_expression() {
                Expression::JSXFragment(fragment) => JSXAttributeValue::Fragment(fragment),
                Expression::JSXElement(element) => JSXAttributeValue::Element(element),
                _ => self.unexpected(),
            },
            _ => self.unexpected(),
        }
    }

    /// `JSXIdentifier` :
    ///   `IdentifierStart`
    ///   `JSXIdentifier` `IdentifierPart`
    ///   `JSXIdentifier` [no `WhiteSpace` or Comment here] -
    fn parse_jsx_identifier(
        &mut self,
    ) -> (
        JSXIdentifier<'a>, // JSX identifier
        bool,              // `true` if contains `-`, or if parsing failed (see below)
    ) {
        let kind = self.cur_kind();
        if kind != Kind::Ident && !kind.is_any_keyword() {
            // Return `contains_dash = true`, so that `parse_jsx_element_name` does not read the first byte
            // of the dummy identifier's empty name. `parse_jsx_member_expression` treats a dash as an error,
            // but on this path its `fatal_error` call is a no-op, because a fatal error has already been recorded.
            return (self.unexpected(), true);
        }
        let (span, name, contains_dash) = self.bump_jsx_identifier();
        (JSXIdentifier::new(span, name, self), contains_dash)
    }

    /// Consume the `JSXIdentifier` at the cursor, which is at an identifier or keyword.
    ///
    /// Returns its span and its name, and `true` if it contains `-`. No node is created.
    #[expect(clippy::inline_always)]
    #[inline(always)] // A piece of `parse_jsx_identifier`, not a call from it.
    fn bump_jsx_identifier(&mut self) -> (Span, &'a str, bool) {
        debug_assert!(self.at(Kind::Ident) || self.cur_kind().is_any_keyword());
        // Re-lexing a dashed name replaces the token, so read its escaped flag first
        let escaped = self.cur_token().escaped();
        // Currently at a valid normal Ident or Keyword, keep on lexing for `-` in `<component-name />`
        let contains_dash = self.continue_lex_jsx_identifier();
        let span = self.cur_token().span();
        let name = self.cur_src();
        // `bump_any` reports an escaped keyword
        if escaped && !self.cur_kind().is_any_keyword() {
            self.error(diagnostics::escaped_jsx_identifier(span));
        }
        self.bump_any();
        (span, name, contains_dash)
    }

    fn parse_jsx_text(&mut self) -> ArenaBox<'a, JSXText<'a>> {
        let span = self.cur_token().span();
        // `JSXText` has no escapes, so its value is its source text.
        let raw = Str::from(self.cur_src());
        self.advance(Kind::JSXText);
        JSXText::boxed(span, raw, Some(raw), self)
    }

    fn jsx_element_name_eq(lhs: &JSXElementName<'a>, rhs: &JSXElementName<'a>) -> bool {
        match (lhs, rhs) {
            (JSXElementName::Identifier(lhs), JSXElementName::Identifier(rhs)) => {
                lhs.name == rhs.name
            }
            (
                JSXElementName::IdentifierReference(lhs),
                JSXElementName::IdentifierReference(rhs),
            ) => lhs.name == rhs.name,
            (JSXElementName::NamespacedName(lhs), JSXElementName::NamespacedName(rhs)) => {
                lhs.namespace.name == rhs.namespace.name && lhs.name.name == rhs.name.name
            }
            (JSXElementName::MemberExpression(lhs), JSXElementName::MemberExpression(rhs)) => {
                Self::jsx_member_expression_eq(lhs, rhs)
            }
            (JSXElementName::ThisExpression(_), JSXElementName::ThisExpression(_)) => true,
            _ => false,
        }
    }

    fn jsx_member_expression_eq(
        lhs: &JSXMemberExpression<'a>,
        rhs: &JSXMemberExpression<'a>,
    ) -> bool {
        if lhs.property.name != rhs.property.name {
            return false;
        }
        match (&lhs.object, &rhs.object) {
            (
                JSXMemberExpressionObject::IdentifierReference(lhs),
                JSXMemberExpressionObject::IdentifierReference(rhs),
            ) => lhs.name == rhs.name,
            (
                JSXMemberExpressionObject::MemberExpression(lhs),
                JSXMemberExpressionObject::MemberExpression(rhs),
            ) => Self::jsx_member_expression_eq(lhs, rhs),
            (
                JSXMemberExpressionObject::ThisExpression(_),
                JSXMemberExpressionObject::ThisExpression(_),
            ) => true,
            _ => false,
        }
    }
}
