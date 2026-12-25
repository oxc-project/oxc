use cow_utils::CowUtils;
use lazy_regex::Regex;
use smallvec::SmallVec;
use std::borrow::Cow;

use oxc_allocator::GetAddress;
use oxc_ast::{
    AstKind,
    ast::{
        Argument, CallExpression, Expression, ImportDeclaration, ImportDeclarationSpecifier,
        match_member_expression,
    },
};
use oxc_semantic::{AstNode, ReferenceId, Semantic, SymbolId};
use oxc_str::CompactStr;

use crate::utils::jest::parse_jest_fn::is_inner_call;
pub use crate::utils::jest::parse_jest_fn::{
    ExpectError, KnownMemberExpressionParentKind, KnownMemberExpressionProperty,
    MemberExpressionElement, ParsedExpectFnCall, ParsedGeneralJestFnCall,
    ParsedJestFnCall as ParsedJestFnCallNew, parse_jest_fn_call, validate_expect_type_of_call,
};
use crate::{LintContext, ast_util::get_symbol_id_of_variable};
pub use padding::{PaddingConfig, PaddingStatement, check_padding};

mod padding;
mod parse_jest_fn;

const JEST_METHOD_NAMES: [&str; 19] = [
    "afterAll",
    "afterEach",
    "beforeAll",
    "beforeEach",
    "bench",
    "describe",
    "expect",
    "expectTypeOf",
    "fdescribe",
    "fit",
    "it",
    "jest",
    "pending",
    "suite",
    "test",
    "vi",
    "xdescribe",
    "xit",
    "xtest",
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum JestFnKind {
    Expect,
    ExpectTypeOf,
    General(JestGeneralFnKind),
    VitestFixture,
    Unknown,
}

impl JestFnKind {
    pub fn from(name: &str) -> Self {
        match name {
            "expect" => Self::Expect,
            "expectTypeOf" => Self::ExpectTypeOf,
            "vi" | "vitest" => Self::General(JestGeneralFnKind::Vitest),
            "bench" => Self::General(JestGeneralFnKind::Bench),
            "jest" => Self::General(JestGeneralFnKind::Jest),
            "describe" | "fdescribe" | "xdescribe" | "suite" => {
                Self::General(JestGeneralFnKind::Describe)
            }
            "fit" | "it" | "test" | "xit" | "xtest" => Self::General(JestGeneralFnKind::Test),
            "beforeAll" | "beforeEach" | "afterAll" | "afterEach" => {
                Self::General(JestGeneralFnKind::Hook)
            }
            _ => Self::Unknown,
        }
    }

    pub fn to_general(self) -> Option<JestGeneralFnKind> {
        match self {
            Self::General(kind) => Some(kind),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum JestGeneralFnKind {
    Hook,
    Describe,
    Test,
    Jest,
    Vitest,
    Bench,
}

/// <https://jestjs.io/docs/configuration#testmatch-arraystring>
pub fn is_jest_file(ctx: &LintContext) -> bool {
    if ctx.file_path().components().any(|c| match c {
        std::path::Component::Normal(p) => p == std::ffi::OsStr::new("__tests__"),
        _ => false,
    }) {
        return true;
    }

    let file_path = ctx.file_path().to_string_lossy();
    [
        "spec.js", "spec.jsx", "spec.ts", "spec.tsx", "spec.mjs", "spec.cjs", "spec.mts",
        "spec.cts", "test.js", "test.jsx", "test.ts", "test.tsx", "test.mjs", "test.cjs",
        "test.mts", "test.cts",
    ]
    .iter()
    .any(|ext| file_path.ends_with(ext))
}

/// Finds the last directly represented function or arrow argument, skipping spreads and wrappers.
pub fn find_test_callback<'a>(call_expr: &'a CallExpression<'a>) -> Option<&'a Expression<'a>> {
    call_expr
        .arguments
        .iter()
        .rev()
        .filter_map(Argument::as_expression)
        .find(|expr| expr.is_function())
}

pub fn is_type_of_jest_fn_call<'a>(
    call_expr: &'a CallExpression<'a>,
    possible_jest_node: &PossibleJestNode<'a, '_>,
    ctx: &LintContext<'a>,
    kinds: &[JestFnKind],
) -> bool {
    if !kinds.iter().any(|kind| matches!(kind, JestFnKind::Expect | JestFnKind::ExpectTypeOf))
        && is_inner_call(possible_jest_node.node, ctx)
    {
        return false;
    }

    let jest_fn_call = parse_jest_fn_call(call_expr, possible_jest_node, ctx);
    if let Some(jest_fn_call) = jest_fn_call {
        let kind = jest_fn_call.kind();
        if kinds.contains(&kind) {
            return true;
        }
    }

    false
}

pub fn parse_general_jest_fn_call<'a>(
    call_expr: &'a CallExpression<'a>,
    possible_jest_node: &PossibleJestNode<'a, '_>,
    ctx: &LintContext<'a>,
) -> Option<ParsedGeneralJestFnCall<'a>> {
    if is_inner_call(possible_jest_node.node, ctx) {
        return None;
    }

    let jest_fn_call = parse_jest_fn_call(call_expr, possible_jest_node, ctx)?;

    if let ParsedJestFnCallNew::GeneralJest(jest_fn_call) = jest_fn_call {
        return Some(jest_fn_call);
    }
    None
}

pub fn parse_expect_jest_fn_call<'a>(
    call_expr: &'a CallExpression<'a>,
    possible_jest_node: &PossibleJestNode<'a, '_>,
    ctx: &LintContext<'a>,
) -> Option<ParsedExpectFnCall<'a>> {
    let jest_fn_call = parse_jest_fn_call(call_expr, possible_jest_node, ctx)?;

    if let ParsedJestFnCallNew::Expect(jest_fn_call) = jest_fn_call {
        return Some(jest_fn_call);
    }
    None
}

pub struct PossibleJestNode<'a, 'b> {
    pub node: &'b AstNode<'a>,
    /// Canonical imported name, like `Some("test")`, otherwise `None`.
    pub original: Option<&'a str>,
}

impl<'a, 'b> PossibleJestNode<'a, 'b> {
    /// Resolve a call rooted in a Jest/Vitest global, import, or extended Vitest `test`.
    ///
    /// This does not allocate or scan other calls in the file. Rules using `Rule::run` should
    /// apply their syntactic checks before resolving a potential test-framework call.
    pub fn from_call_expression(
        node: &'b AstNode<'a>,
        call_expr: &'a CallExpression<'a>,
        ctx: &LintContext<'a>,
    ) -> Option<Self> {
        let mut expr = &call_expr.callee;
        let ident = loop {
            expr = match expr {
                Expression::Identifier(ident) => break ident,
                Expression::StaticMemberExpression(member) => &member.object,
                Expression::ComputedMemberExpression(member) => &member.object,
                Expression::CallExpression(call) => &call.callee,
                Expression::TaggedTemplateExpression(tagged) => &tagged.tag,
                _ => return None,
            };
        };

        let reference = ctx.scoping().get_reference(ident.reference_id());
        let original = if let Some(symbol_id) = reference.symbol_id() {
            if !ctx.scoping().symbol_flags(symbol_id).is_import() {
                if !ctx.frameworks().is_vitest() {
                    return None;
                }
                return Some(Self {
                    node,
                    original: Some(resolve_extended_vitest_test(ctx.semantic(), symbol_id)?),
                });
            }
            let declaration_id = ctx.scoping().symbol_declaration(symbol_id);
            let AstKind::ImportDeclaration(import_decl) = ctx.nodes().parent_kind(declaration_id)
            else {
                return None;
            };
            if !matches!(
                import_decl.source.value.as_str(),
                Some("@jest/globals" | "vitest" | "vite-plus/test" | "@effect/vitest")
            ) {
                return None;
            }
            find_original_name(import_decl, ident.name.as_str())
        } else {
            if !JEST_METHOD_NAMES.contains(&ident.name.as_str()) {
                return None;
            }
            None
        };

        Some(Self { node, original })
    }
}

/// Collect all possible Jest fn Call Expression,
/// for `expect(1).toBe(1)`, the result will be a collection of node `expect(1)` and node `expect(1).toBe(1)`.
pub fn collect_possible_jest_call_node<'a, 'c>(
    ctx: &'c LintContext<'a>,
) -> Vec<PossibleJestNode<'a, 'c>> {
    iter_possible_jest_call_node(ctx).collect()
}

/// Iterate over all possible Jest fn Call Expression,
/// for `expect(1).toBe(1)`, the result will be an iter over node `expect(1)` and node `expect(1).toBe(1)`.
pub fn iter_possible_jest_call_node<'a, 'c>(
    ctx: &'c LintContext<'a>,
) -> impl Iterator<Item = PossibleJestNode<'a, 'c>> + 'c {
    iter_possible_jest_call_node_with_wrappers(ctx, false)
}

/// Optionally walk through parentheses and transparent TypeScript wrappers around Vitest type assertions.
pub fn iter_possible_jest_call_node_with_wrappers<'a, 'c>(
    ctx: &'c LintContext<'a>,
    follow_type_assertion_wrappers: bool,
) -> impl Iterator<Item = PossibleJestNode<'a, 'c>> + 'c {
    let semantic = ctx.semantic();

    // get the longest valid chain of Jest Call Expression
    ctx.test_framework_references().iter().flat_map(move |&(reference_id, original)| {
        let mut id = semantic.scoping().get_reference(reference_id).node_id();
        let follow_wrappers = follow_type_assertion_wrappers
            && original.or_else(|| {
                semantic.nodes().kind(id).as_identifier_reference().map(|ident| ident.name.as_str())
            }) == Some("expectTypeOf");
        std::iter::from_fn(move || {
            loop {
                let parent = semantic.nodes().parent_node(id);
                let parent_kind = parent.kind();
                if let AstKind::CallExpression(call_expr) = parent_kind
                    && call_expr.callee.address() == semantic.nodes().get_node(id).address()
                {
                    id = parent.id();
                    return Some(PossibleJestNode { node: parent, original });
                } else if matches!(
                    parent_kind,
                    AstKind::StaticMemberExpression(_)
                        | AstKind::TaggedTemplateExpression(_)
                        | AstKind::ComputedMemberExpression(_)
                ) || (follow_wrappers
                    && type_assertion_wrapper_expression(parent_kind).is_some_and(|inner| {
                        inner.address() == semantic.nodes().get_node(id).address()
                    }))
                {
                    id = parent.id();
                } else {
                    return None;
                }
            }
        })
    })
}

/// The parent-node counterpart to `Expression::get_inner_expression` for type assertions.
pub fn type_assertion_wrapper_expression(kind: AstKind<'_>) -> Option<&Expression<'_>> {
    Some(match kind {
        AstKind::ParenthesizedExpression(wrapper) => &wrapper.expression,
        AstKind::TSAsExpression(wrapper) => &wrapper.expression,
        AstKind::TSSatisfiesExpression(wrapper) => &wrapper.expression,
        AstKind::TSInstantiationExpression(wrapper) => &wrapper.expression,
        AstKind::TSNonNullExpression(wrapper) => &wrapper.expression,
        AstKind::TSTypeAssertion(wrapper) => &wrapper.expression,
        _ => return None,
    })
}

/// Reference to a Jest/Vitest binding, with its canonical imported name (`None` for globals).
pub type TestFrameworkReference<'a> = (ReferenceId, Option<&'a str>);

/// Collect the references to imported test functions, followed by those to global test functions.
///
/// Prefer [`LintContext::test_framework_references`], which caches the result.
pub fn collect_test_framework_references<'a>(
    semantic: &Semantic<'a>,
    resolve_extended: bool,
) -> Vec<TestFrameworkReference<'a>> {
    // Some people may write codes like below, we need lookup imported test function and global test function.
    // ```
    // import { jest as Jest } from '@jest/globals';
    // Jest.setTimeout(800);
    // test('test', () => {
    //     expect(1 + 2).toEqual(3);
    // });
    // ```
    collect_ids_referenced_to_import(semantic, resolve_extended)
        .chain(
            collect_ids_referenced_to_global(semantic)
                // set the original of global test function to None
                .map(|id| (id, None)),
        )
        .collect()
}

fn collect_ids_referenced_to_import<'a, 'c>(
    semantic: &'c Semantic<'a>,
    resolve_extended: bool,
) -> impl Iterator<Item = (ReferenceId, Option<&'a str>)> + 'c {
    semantic
        .scoping()
        .resolved_references()
        .enumerate()
        .filter_map(move |(symbol_id, reference_ids)| {
            let symbol_id = SymbolId::from_usize(symbol_id);
            let original = if semantic.scoping().symbol_flags(symbol_id).is_import() {
                let id = semantic.scoping().symbol_declaration(symbol_id);
                let AstKind::ImportDeclaration(import_decl) = semantic.nodes().parent_kind(id)
                else {
                    return None;
                };
                let name = semantic.scoping().symbol_name(symbol_id);

                if !matches!(
                    import_decl.source.value.as_str(),
                    Some("@jest/globals" | "vitest" | "vite-plus/test" | "@effect/vitest")
                ) {
                    return None;
                }
                find_original_name(import_decl, name)
            } else {
                if !resolve_extended {
                    return None;
                }
                Some(resolve_extended_vitest_test(semantic, symbol_id)?)
            };

            Some(reference_ids.iter().map(move |&reference_id| (reference_id, original)))
        })
        .flatten()
}

/// Resolve a derived test binding to its original Vitest import name.
fn resolve_extended_vitest_test<'a>(
    semantic: &Semantic<'a>,
    mut symbol_id: SymbolId,
) -> Option<&'a str> {
    // Arbitrarily bound iterations to 100 to prevent infinite loops in cyclical cases
    for _ in 0..100 {
        let declarator = semantic.symbol_declaration(symbol_id).kind().as_variable_declarator()?;
        if !declarator.id.is_binding_identifier() {
            return None;
        }
        let Expression::CallExpression(call) = declarator.init.as_ref()? else {
            return None;
        };
        let Expression::StaticMemberExpression(member) = &call.callee else {
            return None;
        };
        if member.property.name != "extend" {
            return None;
        }
        let Expression::Identifier(base) = &member.object else {
            return None;
        };
        symbol_id = get_symbol_id_of_variable(base, semantic)?;
        if semantic.scoping().symbol_flags(symbol_id).is_import() {
            let declaration_id = semantic.scoping().symbol_declaration(symbol_id);
            let import_decl =
                semantic.nodes().parent_kind(declaration_id).as_import_declaration()?;
            if !matches!(
                import_decl.source.value.as_str(),
                Some("vitest" | "vite-plus/test" | "@effect/vitest")
            ) {
                return None;
            }
            return find_original_name(import_decl, base.name.as_str())
                .filter(|name| matches!(*name, "test" | "it"));
        }
    }
    None
}

/// Find name in the Import Declaration, not use name because of lifetime not long enough.
fn find_original_name<'a>(import_decl: &'a ImportDeclaration<'a>, name: &str) -> Option<&'a str> {
    import_decl.specifiers.iter().flatten().find_map(|specifier| match specifier {
        ImportDeclarationSpecifier::ImportSpecifier(import_specifier) => {
            if import_specifier.local.name.as_str() == name {
                return Some(import_specifier.imported.name().as_str());
            }
            None
        }
        _ => None,
    })
}

fn collect_ids_referenced_to_global<'c>(
    semantic: &'c Semantic,
) -> impl Iterator<Item = ReferenceId> + 'c + use<'c> {
    semantic
        .scoping()
        .root_unresolved_references()
        .iter()
        .filter(|(name, _)| JEST_METHOD_NAMES.contains(&name.as_str()))
        .flat_map(|(_, reference_ids)| reference_ids.iter().copied())
}

/// join name of the expression. e.g.
/// `expect(foo).toBe(bar)`  -> "expect.toBe"
/// `new Foo().bar` -> "Foo.bar"
pub fn get_node_name<'a>(expr: &'a Expression<'a>) -> CompactStr {
    let chain = get_node_name_vec(expr);
    chain.join(".").into()
}

pub fn get_node_name_vec<'a>(expr: &'a Expression<'a>) -> SmallVec<[Cow<'a, str>; 4]> {
    let mut chain = SmallVec::new();
    extend_node_names(expr, &mut chain);
    chain
}

// Keep non-UTF-8 segments as escaped Debug text.
// Dropping them could make an unrelated property chain match a known Jest name.
fn extend_node_names<'a>(expr: &'a Expression<'a>, chain: &mut SmallVec<[Cow<'a, str>; 4]>) {
    match expr {
        Expression::Identifier(ident) => chain.push(Cow::Borrowed(ident.name.as_str())),
        Expression::StringLiteral(string_literal) => {
            chain.push(
                string_literal.value.as_str().map_or_else(
                    || Cow::Owned(format!("{:?}", string_literal.value)),
                    Cow::Borrowed,
                ),
            );
        }
        Expression::TemplateLiteral(template_literal) => {
            if let Some(quasi) = template_literal.single_quasi() {
                chain.push(
                    quasi.as_str().map_or_else(|| Cow::Owned(format!("{quasi:?}")), Cow::Borrowed),
                );
            }
        }
        Expression::TaggedTemplateExpression(tagged_expr) => {
            extend_node_names(&tagged_expr.tag, chain);
        }
        Expression::CallExpression(call_expr) => extend_node_names(&call_expr.callee, chain),
        match_member_expression!(Expression) => {
            let member_expr = expr.to_member_expression();
            extend_node_names(member_expr.object(), chain);
            if let Some(name) = member_expr.static_property_name() {
                chain.push(
                    name.as_str().map_or_else(|| Cow::Owned(format!("{name:?}")), Cow::Borrowed),
                );
            }
        }
        Expression::NewExpression(new_expr) => extend_node_names(&new_expr.callee, chain),
        _ => {}
    }
}

pub fn is_equality_matcher(matcher: &KnownMemberExpressionProperty) -> bool {
    matcher.is_name_equal("toBe")
        || matcher.is_name_equal("toEqual")
        || matcher.is_name_equal("toStrictEqual")
}

/// Checks if node names returned by getNodeName matches any of the given star patterns
pub fn matches_assert_function_name(name: &str, patterns: &[Regex]) -> bool {
    patterns.iter().any(|pattern| pattern.is_match(name))
}

pub fn convert_pattern(pattern: &str) -> CompactStr {
    // Pre-process pattern, e.g.
    // request.*.expect -> request.[a-z\\d]*.expect
    // request.**.expect -> request.[a-z\\d\\.]*.expect
    // request.**.expect* -> request.[a-z\\d\\.]*.expect[a-z\\d]*
    let pattern = pattern
        .split('.')
        .map(|p| {
            if p == "**" {
                CompactStr::from("[a-z\\d\\.]*")
            } else {
                p.cow_replace('*', "[a-z\\d]*").into()
            }
        })
        .collect::<Vec<_>>()
        .join("\\.");

    // 'a.b.c' -> /^a\.b\.c(\.|$)/iu
    format!("(?ui)^{pattern}(\\.|$)").into()
}

#[cfg(test)]
mod test {
    use std::{rc::Rc, sync::Arc};

    use oxc_allocator::Allocator;
    use oxc_parser::Source;
    use oxc_semantic::SemanticBuilder;
    use oxc_span::SourceType;

    use crate::{
        ContextHost, ModuleRecord,
        context::{ContextSubHost, ContextSubHostOptions},
        options::LintOptions,
    };

    #[test]
    fn test_is_jest_file() {
        let allocator = Allocator::default();

        let build_ctx = |path: &'static str| {
            let source_type = SourceType::default();
            let parser_ret = Source::from_str("", source_type, &allocator).parse();
            let program = allocator.alloc(parser_ret.program);
            let semantic = SemanticBuilder::new_linter().build(program).semantic;
            Rc::new(ContextHost::new(
                path,
                vec![ContextSubHost::new(
                    semantic,
                    Arc::new(ModuleRecord::default()),
                    0,
                    ContextSubHostOptions::default(),
                )],
                &allocator,
                LintOptions::default(),
                Arc::default(),
            ))
            .spawn_for_test()
        };

        let ctx = build_ctx("foo.js");
        assert!(!super::is_jest_file(&ctx));

        let ctx = build_ctx("foo.test.js");
        assert!(super::is_jest_file(&ctx));

        let ctx = build_ctx("__tests__/foo/test.spec.js");
        assert!(super::is_jest_file(&ctx));
    }
}
