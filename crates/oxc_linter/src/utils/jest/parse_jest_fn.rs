use std::{borrow::Cow, cmp::Ordering};

use cow_utils::CowUtils;

use oxc_allocator::{ArenaVec, GetAddress};
use oxc_ast::{
    AstKind,
    ast::{
        Argument, CallExpression, Expression, IdentifierName, IdentifierReference,
        MemberExpression, match_member_expression,
    },
};
use oxc_semantic::AstNode;
use oxc_span::Span;

use super::type_assertion_wrapper_expression;

use crate::{
    context::LintContext,
    utils::{
        jest::{JestFnKind, JestGeneralFnKind, PossibleJestNode},
        valid_vitest_fn::{is_extend_fixture, is_valid_vitest_call},
    },
};

pub fn parse_jest_fn_call<'a>(
    call_expr: &'a CallExpression<'a>,
    possible_jest_node: &PossibleJestNode<'a, '_>,
    ctx: &LintContext<'a>,
) -> Option<ParsedJestFnCall<'a>> {
    let original = possible_jest_node.original;
    let node = possible_jest_node.node;
    let callee = &call_expr.callee;
    // If bailed out, we're not jest function

    let resolved = resolve_to_jest_fn(call_expr, original)?;
    let name = resolved.original.unwrap_or(resolved.local);

    // Avoid building a node chain for unknown bare calls in non-test files.
    // The slow path would return:
    //   `setTimeout(...)` -> `Some(GeneralJest { kind: Unknown, members: [] })`
    //   `setTimeout(...).foo` -> `None`
    //
    // Test files still need the slow path because unknown roots are rejected by
    // `is_valid_jest_call` / `is_valid_vitest_call`. For example, `setTimeout`
    // should not be treated as a Vitest call just because it wraps an `expect`.
    // Leave `each` on the slow path so its special outer-call handling stays
    // centralized.
    if !ctx.frameworks().is_jest()
        && !ctx.frameworks().is_vitest()
        && matches!(callee, Expression::Identifier(_))
        && name != "each"
        && JestFnKind::from(name) == JestFnKind::Unknown
        && !super::JEST_METHOD_NAMES.contains(&name)
    {
        if matches!(
            ctx.nodes().parent_kind(node.id()),
            AstKind::CallExpression(_)
                | AstKind::StaticMemberExpression(_)
                | AstKind::ComputedMemberExpression(_)
        ) {
            return None;
        }
        return Some(ParsedJestFnCall::GeneralJest(ParsedGeneralJestFnCall {
            kind: JestFnKind::Unknown,
            members: Vec::new(),
            name: Cow::Borrowed(name),
            local: Cow::Borrowed(resolved.local),
        }));
    }

    let params = NodeChainParams {
        expr: callee,
        parent: None, // TODO: not really know how to convert type of call_expr to Expression, set to `None` temporarily.
        parent_kind: Some(KnownMemberExpressionParentKind::Call),
        grandparent_kind: None,
    };
    let mut chain = get_node_chain(&params, false);
    let all_member_expr_except_last =
        chain.iter().rev().skip(1).all(|member| {
            matches!(member.parent_kind, Some(KnownMemberExpressionParentKind::Member))
        });

    if let Some(last) = chain.last() {
        // If we're an `each()`, ensure we're the outer CallExpression (i.e `.each()()`)
        if last.is_name_equal("each")
            && !matches!(
                callee,
                Expression::CallExpression(_) | Expression::TaggedTemplateExpression(_)
            )
        {
            return None;
        }

        if matches!(callee, Expression::TaggedTemplateExpression(_)) && last.is_name_unequal("each")
        {
            return None;
        }

        let kind = JestFnKind::from(name);

        // Reuse the chain allocation for the remaining members.
        let head = chain.remove(0);
        let members = chain;

        if matches!(kind, JestFnKind::Expect | JestFnKind::ExpectTypeOf) {
            let options = ExpectFnCallOptions {
                call_expr,
                members,
                name,
                local: resolved.local,
                head,
                node,
                ctx,
            };
            return parse_jest_expect_fn_call(options, matches!(kind, JestFnKind::ExpectTypeOf));
        }

        // Ensure that we're at the "top" of the function call chain otherwise when
        // parsing e.g. x().y.z(), we'll incorrectly find & parse "x()" even though
        // the full chain is not a valid jest function call chain
        if matches!(
            ctx.nodes().parent_kind(node.id()),
            AstKind::CallExpression(_)
                | AstKind::StaticMemberExpression(_)
                | AstKind::ComputedMemberExpression(_)
        ) {
            return None;
        }

        if matches!(kind, JestFnKind::General(JestGeneralFnKind::Jest | JestGeneralFnKind::Vitest))
        {
            return parse_jest_jest_fn_call(members, name, resolved.local);
        }

        // Check every link in the chain except the last is a member expression
        if !all_member_expr_except_last {
            return None;
        }

        // Only test files need the string chain:
        //   `test.only(...)` validates as Jest/Vitest.
        //   `setTimeout(...)` is rejected as an unknown test-file root.
        // Non-test files do not consult the chain after this point.
        let is_jest = ctx.frameworks().is_jest();
        let is_vitest = ctx.frameworks().is_vitest();
        if is_jest || is_vitest {
            let mut call_chains = Vec::from([Cow::Borrowed(name)]);
            for member in &members {
                call_chains.push(member.name()?);
            }

            if !((is_jest && is_valid_jest_call(&call_chains))
                || (is_vitest && is_valid_vitest_call(&call_chains)))
            {
                return None;
            }

            if is_vitest && is_extend_fixture(&call_chains[1..]) {
                return Some(ParsedJestFnCall::Fixture(ParsedGeneralJestFnCall {
                    kind: JestFnKind::VitestFixture,
                    members,
                    name: Cow::Borrowed(name),
                    local: Cow::Borrowed(resolved.local),
                }));
            }
        }
        return Some(ParsedJestFnCall::GeneralJest(ParsedGeneralJestFnCall {
            kind,
            members,
            name: Cow::Borrowed(name),
            local: Cow::Borrowed(resolved.local),
        }));
    }

    None
}

fn parse_jest_expect_fn_call<'a>(
    options: ExpectFnCallOptions<'a, '_>,
    is_type_of: bool,
) -> Option<ParsedJestFnCall<'a>> {
    let ExpectFnCallOptions { call_expr, members, name, local, head, node, ctx } = options;
    let (modifiers, matcher, mut expect_error) =
        match find_modifiers_and_matcher(&members, ctx.frameworks().is_vitest()) {
            Ok((modifier, matcher)) => (modifier, matcher, None),
            Err(e) => (vec![], None, Some(e)),
        };

    // if the `expect` call chain is not valid, only report on the topmost node
    // since all members in the chain are likely to get flagged for some reason
    if expect_error.is_some() && !is_top_most_call_expr(node, ctx) {
        return None;
    }

    if matches!(expect_error, Some(ExpectError::MatcherNotFound)) {
        // If the parent is a member expression, we can assume that the matcher
        // is not called, so we can set the error to `MatcherNotCalled`.
        if matches!(
            ctx.nodes().parent_kind(node.id()),
            AstKind::StaticMemberExpression(_) | AstKind::ComputedMemberExpression(_)
        ) {
            expect_error = Some(ExpectError::MatcherNotCalled);
        }
    }

    let kind = if is_type_of { JestFnKind::ExpectTypeOf } else { JestFnKind::Expect };
    let expect_arguments = head.parent.and_then(|parent| {
        if let Expression::CallExpression(parent) = parent {
            return Some(&parent.arguments);
        }
        None
    });

    let matcher_arguments =
        matcher.and_then(|matcher| members.get(matcher)).map(|_| &call_expr.arguments);

    let parsed_expect_fn = ParsedExpectFnCall {
        kind,
        head,
        members,
        name: Cow::Borrowed(name),
        local: Cow::Borrowed(local),
        args: &call_expr.arguments,
        matcher_index: matcher,
        modifier_indices: modifiers,
        expect_error,
        expect_arguments,
        matcher_arguments,
    };

    Some(if is_type_of {
        ParsedJestFnCall::ExpectTypeOf(parsed_expect_fn)
    } else {
        ParsedJestFnCall::Expect(parsed_expect_fn)
    })
}

type ModifiersAndMatcherIndex = (Vec<usize>, Option<usize>);

/// Chai chainable properties that may appear between `expect(...)` and the
/// matcher in Vitest's Chai-based `expect`, e.g. `expect(x).to.be.deep.equal(y)`.
///
/// Mirrors `chaiChainableProperties` of `@vitest/eslint-plugin`.
static CHAI_CHAINABLE_PROPERTIES: &[&str] = &[
    "a",
    "all",
    "also",
    "an",
    "and",
    "any",
    "at",
    "be",
    "been",
    "but",
    "contain",
    "contains",
    "deep",
    "does",
    "has",
    "have",
    "include",
    "includes",
    "is",
    "itself",
    "length",
    "lengthOf",
    "nested",
    "of",
    "ordered",
    "own",
    "respondTo",
    "same",
    "still",
    "that",
    "to",
    "which",
    "with",
];

#[derive(PartialEq, Eq)]
pub enum ModifierName {
    Not,
    Rejects,
    Resolves,
}

impl ModifierName {
    pub fn from(name: &str) -> Option<Self> {
        match name {
            "not" => Some(Self::Not),
            "rejects" => Some(Self::Rejects),
            "resolves" => Some(Self::Resolves),
            _ => None,
        }
    }
}

fn find_modifiers_and_matcher(
    members: &[KnownMemberExpressionProperty],
    supports_chai_chains: bool,
) -> Result<ModifiersAndMatcherIndex, ExpectError> {
    let mut modifiers: Vec<usize> = vec![];

    for (index, member) in members.iter().enumerate() {
        // check if the member is being called, which means it is the matcher
        // (and also the end of the entire "expect" call chain)
        if matches!(member.parent_kind, Some(KnownMemberExpressionParentKind::Member))
            && matches!(member.grandparent_kind, Some(KnownMemberExpressionParentKind::Call))
        {
            let matcher = Some(index);
            return Ok((modifiers, matcher));
        }

        // Chai chainable properties are language-chain links, not modifiers,
        // so they are neither validated nor recorded.
        if supports_chai_chains
            && let Some(name) = member.name()
            && CHAI_CHAINABLE_PROPERTIES.binary_search(&name.as_ref()).is_ok()
        {
            continue;
        }

        // the first modifier can be any of the three modifiers
        if modifiers.is_empty() {
            if !member.is_name_in_modifiers(&[
                ModifierName::Not,
                ModifierName::Resolves,
                ModifierName::Rejects,
            ]) {
                return Err(ExpectError::ModifierUnknown);
            }
        } else if modifiers.len() == 1 {
            // the second modifier can only be "not"
            if !member.is_name_in_modifiers(&[ModifierName::Not]) {
                return Err(ExpectError::ModifierUnknown);
            }
            // and the first modifier has to be either "resolves" or "rejects"
            if !members[modifiers[0]]
                .is_name_in_modifiers(&[ModifierName::Resolves, ModifierName::Rejects])
            {
                return Err(ExpectError::ModifierUnknown);
            }
        } else {
            return Err(ExpectError::ModifierUnknown);
        }

        modifiers.push(index);
    }

    Err(ExpectError::MatcherNotFound)
}

/// Validate the matcher chain of a Vitest `expectTypeOf` call.
///
/// The call is identified by name: `possible_jest_node.original` when present, otherwise the
/// callee's first identifier. Returns `None` if that name is not `expectTypeOf` or the callee
/// chain cannot be resolved, and `Some(Ok(()))` for a call whose chain continues into an outer
/// call, which is validated instead.
pub fn validate_expect_type_of_call<'a>(
    call_expr: &'a CallExpression<'a>,
    possible_jest_node: &PossibleJestNode<'a, '_>,
    ctx: &LintContext<'a>,
) -> Option<Result<(), ExpectError>> {
    let name = possible_jest_node.original.or_else(|| {
        resolve_first_ident(&call_expr.callee, true).map(|ident| ident.name.as_str())
    })?;
    if name != "expectTypeOf" {
        return None;
    }

    let node = possible_jest_node.node;
    if has_outer_assertion_call(node, ctx) {
        return Some(Ok(()));
    }

    let chain = get_node_chain(
        &NodeChainParams {
            expr: &call_expr.callee,
            parent: None,
            parent_kind: Some(KnownMemberExpressionParentKind::Call),
            grandparent_kind: None,
        },
        true,
    );
    let (_, members) = chain.split_first()?;
    let result = validate_type_matcher_chain(members);
    if matches!(result, Err(ExpectError::MatcherNotFound)) {
        let mut parent = ctx.nodes().parent_node(node.id());
        while type_assertion_wrapper_expression(parent.kind()).is_some() {
            parent = ctx.nodes().parent_node(parent.id());
        }
        if matches!(
            parent.kind(),
            AstKind::StaticMemberExpression(_) | AstKind::ComputedMemberExpression(_)
        ) {
            return Some(Err(ExpectError::MatcherNotCalled));
        }
    }
    Some(result)
}

fn validate_type_matcher_chain(
    members: &[KnownMemberExpressionProperty],
) -> Result<(), ExpectError> {
    let mut seen_not = false;

    for member in members {
        let name = member.name();
        let name = name.as_deref();
        let is_type_modifier = matches!(
            name,
            Some(
                "asserts"
                    | "branded"
                    | "constructorParameters"
                    | "guards"
                    | "instance"
                    | "items"
                    | "not"
                    | "parameters"
                    | "resolves"
                    | "returns"
                    | "thisParameter"
            )
        );

        if matches!(member.parent_kind, Some(KnownMemberExpressionParentKind::Member))
            && matches!(member.grandparent_kind, Some(KnownMemberExpressionParentKind::Call))
        {
            return if is_type_modifier { Err(ExpectError::ModifierUnknown) } else { Ok(()) };
        }
        if !is_type_modifier {
            return Err(ExpectError::ModifierUnknown);
        }
        if name == Some("not") {
            if seen_not {
                return Err(ExpectError::ModifierUnknown);
            }
            seen_not = true;
        }
    }

    Err(ExpectError::MatcherNotFound)
}

fn has_outer_assertion_call<'a, 'b>(mut node: &'b AstNode<'a>, ctx: &'b LintContext<'a>) -> bool {
    loop {
        let parent = ctx.nodes().parent_node(node.id());
        let object = match parent.kind() {
            AstKind::CallExpression(call) => return call.callee.address() == node.address(),
            AstKind::StaticMemberExpression(member) => &member.object,
            AstKind::ComputedMemberExpression(member) => &member.object,
            kind => {
                let Some(inner) = type_assertion_wrapper_expression(kind) else { return false };
                inner
            }
        };
        if object.address() != node.address() {
            return false;
        }
        node = parent;
    }
}

fn is_top_most_call_expr<'a, 'b>(node: &'b AstNode<'a>, ctx: &'b LintContext<'a>) -> bool {
    let mut node = node;

    loop {
        let parent = ctx.nodes().parent_node(node.id());

        match parent.kind() {
            AstKind::CallExpression(_) => return false,
            AstKind::StaticMemberExpression(_) | AstKind::ComputedMemberExpression(_) => {
                node = parent;
            }
            _ => {
                return true;
            }
        }
    }
}

fn parse_jest_jest_fn_call<'a>(
    members: Vec<KnownMemberExpressionProperty<'a>>,
    name: &'a str,
    local: &'a str,
) -> Option<ParsedJestFnCall<'a>> {
    let lowercase_name = name.cow_to_ascii_lowercase();

    if !(lowercase_name == "jest" || lowercase_name == "vi" || lowercase_name == "vitest") {
        return None;
    }

    let kind =
        if lowercase_name == "jest" { JestGeneralFnKind::Jest } else { JestGeneralFnKind::Vitest };

    Some(ParsedJestFnCall::GeneralJest(ParsedGeneralJestFnCall {
        kind: JestFnKind::General(kind),
        members,
        name: Cow::Borrowed(name),
        local: Cow::Borrowed(local),
    }))
}

#[derive(Clone, Copy, Debug)]
pub enum ExpectError {
    ModifierUnknown,
    MatcherNotFound,
    MatcherNotCalled,
}

pub struct ExpectFnCallOptions<'a, 'b> {
    pub call_expr: &'a CallExpression<'a>,
    pub members: Vec<KnownMemberExpressionProperty<'a>>,
    pub name: &'a str,
    pub local: &'a str,
    pub head: KnownMemberExpressionProperty<'a>,
    pub node: &'b AstNode<'a>,
    pub ctx: &'b LintContext<'a>,
}

// If find a match in `VALID_JEST_FN_CALL_CHAINS`, return true.
fn is_valid_jest_call(members: &[Cow<str>]) -> bool {
    VALID_JEST_FN_CALL_CHAINS
        .binary_search_by(|chain| {
            chain
                .iter()
                .zip(members.iter())
                .find_map(|(&chain, member)| {
                    let ordering = chain.cmp(member.as_ref());
                    if ordering != Ordering::Equal {
                        return Some(ordering);
                    }
                    None
                })
                .unwrap_or(Ordering::Equal)
        })
        .is_ok()
}

fn resolve_to_jest_fn<'a>(
    call_expr: &'a CallExpression<'a>,
    original: Option<&'a str>,
) -> Option<ResolvedJestFn<'a>> {
    let ident = resolve_first_ident(&call_expr.callee, false)?;
    Some(ResolvedJestFn { local: ident.name.as_str(), original })
}

fn resolve_first_ident<'a>(
    expr: &'a Expression<'a>,
    unwrap_wrappers: bool,
) -> Option<&'a IdentifierReference<'a>> {
    let expr = if unwrap_wrappers { expr.get_inner_expression() } else { expr };
    match expr {
        Expression::Identifier(ident) => Some(ident),
        match_member_expression!(Expression) => {
            resolve_first_ident(expr.to_member_expression().object(), unwrap_wrappers)
        }
        Expression::CallExpression(call_expr) => {
            resolve_first_ident(&call_expr.callee, unwrap_wrappers)
        }
        Expression::TaggedTemplateExpression(tagged_expr) => {
            resolve_first_ident(&tagged_expr.tag, unwrap_wrappers)
        }
        _ => None,
    }
}

#[derive(Debug)]
pub enum ParsedJestFnCall<'a> {
    GeneralJest(ParsedGeneralJestFnCall<'a>),
    Expect(ParsedExpectFnCall<'a>),
    ExpectTypeOf(ParsedExpectFnCall<'a>),
    Fixture(ParsedGeneralJestFnCall<'a>),
}

impl ParsedJestFnCall<'_> {
    pub fn kind(&self) -> JestFnKind {
        match self {
            Self::GeneralJest(call) | Self::Fixture(call) => call.kind,
            Self::Expect(call) | Self::ExpectTypeOf(call) => call.kind,
        }
    }
}

#[derive(Debug)]
pub struct ParsedGeneralJestFnCall<'a> {
    pub kind: JestFnKind,
    pub members: Vec<KnownMemberExpressionProperty<'a>>,
    pub name: Cow<'a, str>,
    pub local: Cow<'a, str>,
}

#[derive(Debug)]
pub struct ParsedExpectFnCall<'a> {
    pub kind: JestFnKind,
    pub members: Vec<KnownMemberExpressionProperty<'a>>,
    pub name: Cow<'a, str>,
    pub local: Cow<'a, str>,
    pub head: KnownMemberExpressionProperty<'a>,
    /// this args changed bases on condition
    /// In `expect(fn).toBeCalledTimes(2)`, it will be `[2]`
    /// In `expect(fn)`, it will be `fn`
    pub args: &'a ArenaVec<'a, Argument<'a>>,
    // In `expect(1).not.resolved.toBe()`, "not", "resolved" will be modifier
    // it save a group of modifier index from members
    pub modifier_indices: Vec<usize>,
    // In `expect(1).toBe(2)`, "toBe" will be matcher
    // it save the matcher index from members
    pub matcher_index: Option<usize>,
    pub expect_error: Option<ExpectError>,

    /// the arguments passed to the expect function
    /// In `expect(1).toBe(2)`, it will be `[1]`
    pub expect_arguments: Option<&'a ArenaVec<'a, Argument<'a>>>,
    /// the arguments passed to the matcher function
    /// In `expect(1).toBe(2)`, it will be `[2]
    /// In `expect(1)`, it will be `None`
    pub matcher_arguments: Option<&'a ArenaVec<'a, Argument<'a>>>,
}

impl<'a> ParsedExpectFnCall<'a> {
    pub fn matcher(&self) -> Option<&KnownMemberExpressionProperty<'a>> {
        let matcher_index = self.matcher_index?;
        self.members.get(matcher_index)
    }

    /// The modifiers (`.not`, `.resolves`, `.rejects`) in the chain, in source order.
    pub fn modifiers(&self) -> impl Iterator<Item = &KnownMemberExpressionProperty<'a>> {
        self.modifier_indices.iter().filter_map(|i| self.members.get(*i))
    }
}

struct ResolvedJestFn<'a> {
    pub local: &'a str,
    pub original: Option<&'a str>,
}

#[derive(Clone, Copy, Debug)]
pub enum KnownMemberExpressionParentKind {
    Member,
    Call,
    TaggedTemplate,
}

#[derive(Debug)]
pub struct KnownMemberExpressionProperty<'a> {
    pub element: MemberExpressionElement<'a>,
    pub parent: Option<&'a Expression<'a>>,
    pub parent_kind: Option<KnownMemberExpressionParentKind>,
    pub grandparent_kind: Option<KnownMemberExpressionParentKind>,
    pub span: Span,
}

impl<'a> KnownMemberExpressionProperty<'a> {
    pub fn name(&self) -> Option<Cow<'a, str>> {
        match &self.element {
            MemberExpressionElement::Expression(expr) => match expr {
                Expression::Identifier(ident) => Some(Cow::Borrowed(ident.name.as_str())),
                Expression::StringLiteral(string_literal) => {
                    Some(Cow::Borrowed(string_literal.value.as_str()?))
                }
                Expression::TemplateLiteral(template_literal) => {
                    Some(Cow::Borrowed(template_literal.single_quasi()?.as_str()?))
                }
                _ => None,
            },
            MemberExpressionElement::IdentName(ident_name) => {
                Some(Cow::Borrowed(ident_name.name.as_str()))
            }
        }
    }

    pub fn is_name_equal(&self, name: &str) -> bool {
        self.name().is_some_and(|n| n == name)
    }

    pub fn is_name_unequal(&self, name: &str) -> bool {
        !self.is_name_equal(name)
    }

    pub fn is_name_in_modifiers(&self, modifiers: &[ModifierName]) -> bool {
        self.name().is_some_and(|name| {
            if let Some(modifier_name) = ModifierName::from(name.as_ref()) {
                return modifiers.contains(&modifier_name);
            }
            false
        })
    }
}

#[derive(Debug)]
pub enum MemberExpressionElement<'a> {
    Expression(&'a Expression<'a>),
    IdentName(&'a IdentifierName<'a>),
}

impl<'a> MemberExpressionElement<'a> {
    pub fn from_member_expr(
        member_expr: &'a MemberExpression<'a>,
    ) -> Option<(Span, MemberExpressionElement<'a>)> {
        match member_expr {
            MemberExpression::ComputedMemberExpression(expr) => {
                let span = match &expr.expression {
                    Expression::StringLiteral(lit) => lit.span,
                    Expression::TemplateLiteral(lit) if lit.single_quasi().is_some() => lit.span,
                    _ => return None,
                };
                Some((span, Self::Expression(&expr.expression)))
            }
            MemberExpression::StaticMemberExpression(expr) => {
                Some((expr.property.span, Self::IdentName(&expr.property)))
            }
            // Jest fn chains don't have private fields, just ignore it.
            MemberExpression::PrivateFieldExpression(_) => None,
        }
    }

    pub fn is_string_literal(&self) -> bool {
        matches!(
            self,
            Self::Expression(Expression::StringLiteral(_) | Expression::TemplateLiteral(_))
        )
    }
}

struct NodeChainParams<'a> {
    expr: &'a Expression<'a>,
    parent: Option<&'a Expression<'a>>,
    parent_kind: Option<KnownMemberExpressionParentKind>,
    grandparent_kind: Option<KnownMemberExpressionParentKind>,
}

/// Port from [eslint-plugin-jest](https://github.com/jest-community/eslint-plugin-jest/blob/a058f22f94774eeea7980ea2d1f24c6808bf3e2c/src/rules/utils/parseJestFnCall.ts#L36-L51)
fn get_node_chain<'a>(
    params: &NodeChainParams<'a>,
    unwrap_wrappers: bool,
) -> Vec<KnownMemberExpressionProperty<'a>> {
    let mut chain = Vec::new();
    recurse_extend_node_chain(params, &mut chain, unwrap_wrappers);
    chain
}

fn recurse_extend_node_chain<'a>(
    params: &NodeChainParams<'a>,
    chain: &mut Vec<KnownMemberExpressionProperty<'a>>,
    unwrap_wrappers: bool,
) {
    let NodeChainParams { expr, parent, parent_kind, grandparent_kind } = params;
    let expr = if unwrap_wrappers { expr.get_inner_expression() } else { expr };

    match expr {
        match_member_expression!(Expression) => {
            let member_expr = expr.to_member_expression();
            let params = NodeChainParams {
                expr: member_expr.object(),
                parent: Some(expr),
                parent_kind: Some(KnownMemberExpressionParentKind::Member),
                grandparent_kind: *parent_kind,
            };

            recurse_extend_node_chain(&params, chain, unwrap_wrappers);
            if let Some((span, element)) = MemberExpressionElement::from_member_expr(member_expr) {
                chain.push(KnownMemberExpressionProperty {
                    element,
                    parent: Some(expr),
                    parent_kind: Some(KnownMemberExpressionParentKind::Member),
                    grandparent_kind: *parent_kind,
                    span,
                });
            }
        }
        Expression::Identifier(ident) => {
            chain.push(KnownMemberExpressionProperty {
                element: MemberExpressionElement::Expression(expr),
                parent: *parent,
                parent_kind: *parent_kind,
                grandparent_kind: *grandparent_kind,
                span: ident.span,
            });
        }
        Expression::CallExpression(call_expr) => {
            let params = NodeChainParams {
                expr: &call_expr.callee,
                parent: Some(expr),
                parent_kind: Some(KnownMemberExpressionParentKind::Call),
                grandparent_kind: *parent_kind,
            };
            recurse_extend_node_chain(&params, chain, unwrap_wrappers);
        }
        Expression::TaggedTemplateExpression(tagged_expr) => {
            let params = NodeChainParams {
                expr: &tagged_expr.tag,
                parent: Some(expr),
                parent_kind: Some(KnownMemberExpressionParentKind::TaggedTemplate),
                grandparent_kind: *parent_kind,
            };
            recurse_extend_node_chain(&params, chain, unwrap_wrappers);
        }
        Expression::StringLiteral(string_literal) => {
            chain.push(KnownMemberExpressionProperty {
                element: MemberExpressionElement::Expression(expr),
                parent: *parent,
                parent_kind: *parent_kind,
                grandparent_kind: *grandparent_kind,
                span: string_literal.span,
            });
        }
        Expression::TemplateLiteral(template_literal)
            if template_literal.is_no_substitution_template() =>
        {
            chain.push(KnownMemberExpressionProperty {
                element: MemberExpressionElement::Expression(expr),
                parent: *parent,
                parent_kind: *parent_kind,
                grandparent_kind: *grandparent_kind,
                span: template_literal.span,
            });
        }
        _ => {}
    }
}

// sorted list for binary search.
static VALID_JEST_FN_CALL_CHAINS: &[[&str; 4]] = &[
    ["afterAll", "", "", ""],
    ["afterEach", "", "", ""],
    ["beforeAll", "", "", ""],
    ["beforeEach", "", "", ""],
    ["bench", "", "", ""],
    ["describe", "", "", ""],
    ["describe", "each", "", ""],
    ["describe", "only", "", ""],
    ["describe", "only", "each", ""],
    ["describe", "skip", "", ""],
    ["describe", "skip", "each", ""],
    ["fdescribe", "", "", ""],
    ["fdescribe", "each", "", ""],
    ["fit", "", "", ""],
    ["fit", "each", "", ""],
    ["fit", "failing", "", ""],
    ["fit", "fails", "", ""],
    ["it", "", "", ""],
    ["it", "concurrent", "", ""],
    ["it", "concurrent", "each", ""],
    ["it", "concurrent", "only", "each"],
    ["it", "concurrent", "skip", "each"],
    ["it", "each", "", ""],
    ["it", "failing", "", ""],
    ["it", "fails", "", ""],
    ["it", "only", "", ""],
    ["it", "only", "each", ""],
    ["it", "only", "failing", ""],
    ["it", "only", "fails", ""],
    ["it", "skip", "", ""],
    ["it", "skip", "each", ""],
    ["it", "skip", "failing", ""],
    ["it", "skip", "fails", ""],
    ["it", "todo", "", ""],
    ["test", "", "", ""],
    ["test", "concurrent", "", ""],
    ["test", "concurrent", "each", ""],
    ["test", "concurrent", "only", "each"],
    ["test", "concurrent", "skip", "each"],
    ["test", "each", "", ""],
    ["test", "failing", "", ""],
    ["test", "fails", "", ""],
    ["test", "only", "", ""],
    ["test", "only", "each", ""],
    ["test", "only", "failing", ""],
    ["test", "only", "fails", ""],
    ["test", "skip", "", ""],
    ["test", "skip", "each", ""],
    ["test", "skip", "failing", ""],
    ["test", "skip", "fails", ""],
    ["test", "todo", "", ""],
    ["xdescribe", "", "", ""],
    ["xdescribe", "each", "", ""],
    ["xit", "", "", ""],
    ["xit", "each", "", ""],
    ["xit", "failing", "", ""],
    ["xit", "fails", "", ""],
    ["xtest", "", "", ""],
    ["xtest", "each", "", ""],
    ["xtest", "failing", "", ""],
    ["xtest", "fails", "", ""],
];
