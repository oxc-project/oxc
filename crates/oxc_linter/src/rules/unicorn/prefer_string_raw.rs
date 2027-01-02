use cow_utils::CowUtils;
use oxc_allocator::{GetAddress, UnstableAddress};
use oxc_ast::{
    AstKind,
    ast::{
        AccessorPropertyType, Expression, ImportAttributeKey, JSXAttributeValue,
        MethodDefinitionType, ModuleExportName, PropertyDefinitionType, PropertyKey,
        TSEnumMemberName, TSLiteral, TSType, TSTypeName,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};
use oxc_syntax::keyword::RESERVED_KEYWORDS;

use crate::{
    AstNode,
    ast_util::{could_be_asi_hazard, outermost_paren_parent},
    context::LintContext,
    fixer::RuleFixer,
    rule::Rule,
};

fn prefer_string_raw(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(r"`String.raw` should be used to avoid escaping `\`.").with_label(span)
}

fn unnecessary_string_raw(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(
        r"Using `String.raw` is unnecessary as the string does not contain any `\`.",
    )
    .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct PreferStringRaw;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Prefers use of `String.raw` to avoid escaping `\`, and disallows unnecessary `String.raw` when the string contains no `\`.
    ///
    /// ### Why is this bad?
    ///
    /// Excessive backslashes can make string values less readable which can be avoided by using `String.raw`.
    /// Conversely, using `String.raw` when there are no backslashes adds noise without benefit.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// const file = "C:\\windows\\style\\path\\to\\file.js";
    /// const regexp = new RegExp('foo\\.bar');
    /// const temp = `C:\\windows\\temp\\myapp-${process.pid}.log`;
    /// const noBackslash = String.raw`foobar`;
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// const file = String.raw`C:\windows\style\path\to\file.js`;
    /// const regexp = new RegExp(String.raw`foo\.bar`);
    /// const temp = String.raw`C:\windows\temp\myapp-${process.pid}.log`;
    /// const noBackslash = 'foobar';
    /// ```
    PreferStringRaw,
    unicorn,
    style,
    recommended,
    conditional_fix,
    version = "0.12.0",
    short_description = "Prefers use of `String.raw` to avoid escaping `\\`.",
);

fn unescape_backslash(input: &str, quote: Option<char>) -> String {
    let mut result = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '\\'
            && let Some(&next) = chars.peek()
            && (next == '\\' || quote.is_some_and(|q| next == q))
        {
            result.push(next);
            chars.next();
            continue;
        }

        result.push(c);
    }

    result
}

impl Rule for PreferStringRaw {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        match node.kind() {
            AstKind::StringLiteral(string_literal) => {
                check_string_literal(node, string_literal, ctx);
            }
            AstKind::TemplateLiteral(template_literal) => {
                check_template_literal(node, template_literal, ctx);
            }
            AstKind::TaggedTemplateExpression(tagged) => {
                check_tagged_template_expression(node, tagged, ctx);
            }
            _ => {}
        }
    }

    fn should_run(&self, ctx: &crate::context::ContextHost) -> bool {
        !ctx.source_type().is_typescript_definition()
    }
}

fn check_string_literal<'a>(
    node: &AstNode<'a>,
    string_literal: &oxc_ast::ast::StringLiteral<'a>,
    ctx: &LintContext<'a>,
) {
    if is_string_literal_required(
        node,
        string_literal.span,
        Some(string_literal.unstable_address()),
        ctx,
    ) || is_const_assertion(node, ctx)
        || is_jest_inline_snapshot(node, string_literal.span, ctx)
    {
        return;
    }

    let raw = ctx.source_range(string_literal.span);

    // Must contain escaped backslashes to be worth converting
    if !raw.contains(r"\\") {
        return;
    }

    let Some(value) = string_literal.value.as_str() else {
        return;
    };

    // Cannot use String.raw if the value ends with an odd number of backslashes,
    // as the final backslash would escape the closing backtick.
    if has_odd_trailing_backslashes(value) {
        return;
    }

    // Cannot use String.raw if the value contains backticks (would need escaping)
    // or template literal syntax ${...} (would be interpreted as interpolation)
    if value.contains('`') || value.contains("${") {
        return;
    }

    let quote = raw.chars().next().unwrap_or('"');
    let trimmed = ctx.source_range(string_literal.span.shrink(1));
    let unescaped = unescape_backslash(trimmed, Some(quote));

    if unescaped != value {
        return;
    }

    ctx.diagnostic_with_fix(prefer_string_raw(string_literal.span), |fixer| {
        let before = ctx.source_range(Span::new(0, string_literal.span.start));
        let mut fix = format!("String.raw`{unescaped}`");
        if ends_with_keyword(before) {
            fix = format!(" {fix}");
        }
        fixer.replace(string_literal.span, fix)
    });
}

fn check_template_literal<'a>(
    node: &AstNode<'a>,
    template_literal: &oxc_ast::ast::TemplateLiteral<'a>,
    ctx: &LintContext<'a>,
) {
    if let AstKind::TaggedTemplateExpression(tagged) = ctx.nodes().parent_kind(node.id())
        && tagged.quasi.span == template_literal.span
    {
        return;
    }

    if is_string_literal_required(node, template_literal.span, None, ctx)
        || is_const_assertion(node, ctx)
        || is_jest_inline_snapshot(node, template_literal.span, ctx)
    {
        return;
    }

    let mut has_escaped_backslash = false;
    for quasi in &template_literal.quasis {
        let Some(cooked) = quasi.value.cooked.and_then(oxc_str::JSStr::as_str) else {
            return;
        };
        let raw = quasi.value.raw.as_str();
        if cooked == raw {
            continue;
        }
        if cooked.ends_with('\\') || unescape_backslash(raw, None) != cooked {
            return;
        }
        has_escaped_backslash = true;
    }

    if !has_escaped_backslash {
        return;
    }

    ctx.diagnostic_with_fix(prefer_string_raw(template_literal.span), |fixer| {
        let fixer = fixer.for_multifix();
        let mut fixes = fixer.new_fix_with_capacity(template_literal.quasis.len() + 1);

        let before = ctx.source_range(Span::new(0, template_literal.span.start));
        let prefix = if ends_with_keyword(before) { " String.raw" } else { "String.raw" };
        fixes.push(fixer.insert_text_before(template_literal, prefix));

        for quasi in &template_literal.quasis {
            let Some(cooked) = quasi.value.cooked.and_then(oxc_str::JSStr::as_str) else {
                continue;
            };
            if cooked != quasi.value.raw.as_str() {
                fixes.push(fixer.replace(quasi.span, cooked.to_string()));
            }
        }

        fixes.with_message("Use `String.raw`.")
    });
}

fn check_tagged_template_expression<'a>(
    node: &AstNode<'a>,
    tagged: &oxc_ast::ast::TaggedTemplateExpression<'a>,
    ctx: &LintContext<'a>,
) {
    let Expression::StaticMemberExpression(member_expr) = tagged.tag.get_inner_expression() else {
        return;
    };
    if member_expr.optional || member_expr.property.name != "raw" {
        return;
    }
    let Expression::Identifier(ident) = member_expr.object.get_inner_expression() else {
        return;
    };
    if ident.name != "String" || !ctx.is_reference_to_global_variable(ident) {
        return;
    }

    if tagged.quasi.quasis.iter().any(|q| q.value.raw.contains('\\')) {
        return;
    }

    // The tag is removed as a whole, so a comment inside it would be dropped.
    if ctx.has_comments_between(tagged.tag.span()) {
        ctx.diagnostic(unnecessary_string_raw(tagged.tag.span()));
        return;
    }

    let raw_quasi = ctx.source_range(tagged.quasi.span);
    let keep_template = !tagged.quasi.expressions.is_empty()
        || raw_quasi.contains(['\n', '\r', '\u{2028}', '\u{2029}']);
    let replacement = if keep_template {
        raw_quasi.to_string()
    } else {
        let inner = &raw_quasi[1..raw_quasi.len() - 1];
        format!("'{}'", inner.cow_replace('\'', r"\'"))
    };

    ctx.diagnostic_with_fix(unnecessary_string_raw(tagged.tag.span()), |fixer| {
        build_unnecessary_string_raw_fix(node, tagged, &replacement, keep_template, ctx, fixer)
    });
}

fn build_unnecessary_string_raw_fix<'a>(
    node: &AstNode<'a>,
    tagged: &oxc_ast::ast::TaggedTemplateExpression<'a>,
    replacement: &str,
    keep_template: bool,
    ctx: &LintContext<'a>,
    fixer: RuleFixer<'_, 'a>,
) -> crate::fixer::RuleFix {
    let fixer = fixer.for_multifix();
    let mut fixes = fixer.new_fix_with_capacity(4);

    if keep_template && could_be_asi_hazard(node, ctx) {
        fixes.push(fixer.insert_text_before(tagged, ";"));
    }

    // If removing `String.raw` would leave a newline right after `return`, `throw`, or `yield`,
    // wrap the argument (or yield expression) in parentheses to prevent ASI.
    if let Some((wrap_span, needs_parens)) = get_keyword_newline_wrap_span(node, tagged, ctx)
        && needs_parens
    {
        fixes.push(fixer.insert_text_before_range(wrap_span, "("));
        fixes.push(fixer.insert_text_after_range(wrap_span, ")"));
    }

    // Remove the tag (and any parentheses directly around `String.raw`, e.g. `(String.raw)`).
    fixes.push(fixer.delete_range(tagged.tag.span()));
    fixes.push(fixer.replace(tagged.quasi.span, replacement.to_string()));

    fixes.with_message("Remove unnecessary `String.raw`.")
}

/// Returns `(span_to_wrap, needs_parens)` if `tagged` is at the start of a `return`, `throw`,
/// or `yield` argument and there is a newline between `tagged.tag` and `tagged.quasi`.
fn get_keyword_newline_wrap_span<'a>(
    node: &AstNode<'a>,
    tagged: &oxc_ast::ast::TaggedTemplateExpression<'a>,
    ctx: &LintContext<'a>,
) -> Option<(Span, bool)> {
    let between_tag_and_quasi =
        ctx.source_range(Span::new(tagged.tag.span().end, tagged.quasi.span.start));
    if !between_tag_and_quasi.contains(['\n', '\r', '\u{2028}', '\u{2029}']) {
        return None;
    }

    // Walk up while `tagged` stays at the start of its parent expression.
    let mut current = node;
    let mut already_parenthesized = false;
    loop {
        let parent = ctx.nodes().parent_node(current.id());
        match parent.kind() {
            AstKind::ParenthesizedExpression(_) => {
                already_parenthesized = true;
                current = parent;
            }
            AstKind::ReturnStatement(ret) => {
                let arg = ret.argument.as_ref()?;
                return (arg.span().start == current.span().start)
                    .then_some((arg.span(), !already_parenthesized));
            }
            AstKind::ThrowStatement(throw_stmt) => {
                return (throw_stmt.argument.span().start == current.span().start)
                    .then_some((throw_stmt.argument.span(), !already_parenthesized));
            }
            AstKind::YieldExpression(yield_expr) => {
                let arg = yield_expr.argument.as_ref()?;
                return (arg.span().start == current.span().start)
                    .then_some((tagged.span, !already_parenthesized));
            }
            AstKind::BinaryExpression(_)
            | AstKind::LogicalExpression(_)
            | AstKind::ConditionalExpression(_)
            | AstKind::StaticMemberExpression(_)
            | AstKind::ComputedMemberExpression(_)
            | AstKind::CallExpression(_)
            | AstKind::ChainExpression(_)
            | AstKind::TSAsExpression(_)
            | AstKind::TSSatisfiesExpression(_)
            | AstKind::TSNonNullExpression(_) => {
                if parent.span().start != current.span().start {
                    return None;
                }
                current = parent;
            }
            _ => return None,
        }
    }
}

fn is_const_assertion<'a>(node: &AstNode<'a>, ctx: &LintContext<'a>) -> bool {
    let Some(parent) = outermost_paren_parent(node, ctx.semantic()) else {
        return false;
    };
    let type_annotation = match parent.kind() {
        AstKind::TSAsExpression(expr) => &expr.type_annotation,
        AstKind::TSTypeAssertion(expr) => &expr.type_annotation,
        _ => return false,
    };
    matches!(
        type_annotation,
        TSType::TSTypeReference(type_ref)
            if matches!(&type_ref.type_name, TSTypeName::IdentifierReference(ident) if ident.name == "const")
    )
}

fn is_jest_inline_snapshot<'a>(node: &AstNode<'a>, span: Span, ctx: &LintContext<'a>) -> bool {
    let AstKind::CallExpression(call_expr) = ctx.nodes().parent_kind(node.id()) else {
        return false;
    };
    if call_expr.optional || call_expr.arguments.len() != 1 {
        return false;
    }
    if call_expr.arguments[0].span() != span {
        return false;
    }
    let Expression::StaticMemberExpression(member_expr) = &call_expr.callee else {
        return false;
    };
    if member_expr.optional || member_expr.property.name != "toMatchInlineSnapshot" {
        return false;
    }
    let Expression::CallExpression(expect_call) = &member_expr.object else {
        return false;
    };
    if expect_call.optional || expect_call.arguments.len() != 1 {
        return false;
    }
    matches!(&expect_call.callee, Expression::Identifier(ident) if ident.name == "expect")
}

fn is_string_literal_required<'a>(
    node: &AstNode<'a>,
    span: Span,
    string_address: Option<oxc_allocator::Address>,
    ctx: &LintContext<'a>,
) -> bool {
    let parent_node = ctx.nodes().parent_node(node.id());

    match parent_node.kind() {
        AstKind::TSLiteralType(ts_literal_type) => match &ts_literal_type.literal {
            TSLiteral::StringLiteral(lit) => {
                string_address.is_some_and(|addr| lit.address() == addr)
            }
            TSLiteral::TemplateLiteral(lit) => lit.span == span,
            _ => false,
        },
        AstKind::Directive(_) => true,
        AstKind::ImportDeclaration(decl) => span == decl.source.span,
        AstKind::ExportFromDeclaration(decl) => span == decl.source.span,
        AstKind::ExportAllDeclaration(decl) => {
            span == decl.source.span
                || matches!(&decl.exported, Some(ModuleExportName::StringLiteral(lit)) if lit.span == span)
        }
        AstKind::ImportAttribute(attr) => {
            attr.value.span == span
                || matches!(&attr.key, ImportAttributeKey::StringLiteral(lit) if lit.span == span)
        }
        AstKind::ImportSpecifier(spec) => {
            matches!(&spec.imported, ModuleExportName::StringLiteral(lit) if lit.span == span)
        }
        AstKind::ExportSpecifier(spec) => {
            matches!(&spec.local, ModuleExportName::StringLiteral(lit) if lit.span == span)
                || matches!(&spec.exported, ModuleExportName::StringLiteral(lit) if lit.span == span)
        }
        AstKind::ObjectProperty(prop) => {
            matches!(&prop.key, PropertyKey::StaticStringLiteral(key) if key.span == span)
        }
        AstKind::ObjectMethodProperty(prop) => {
            matches!(&prop.key, PropertyKey::StaticStringLiteral(key) if key.span == span)
        }
        AstKind::PropertyDefinition(prop) => {
            prop.key.span() == span
                && (prop.r#type == PropertyDefinitionType::TSAbstractPropertyDefinition
                    || matches!(&prop.key, PropertyKey::StaticStringLiteral(_)))
        }
        AstKind::MethodDefinition(method) => {
            method.key.span() == span
                && (method.r#type == MethodDefinitionType::TSAbstractMethodDefinition
                    || matches!(&method.key, PropertyKey::StaticStringLiteral(_)))
        }
        AstKind::AccessorProperty(prop) => {
            prop.key.span() == span
                && (prop.r#type == AccessorPropertyType::TSAbstractAccessorProperty
                    || matches!(&prop.key, PropertyKey::StaticStringLiteral(_)))
        }
        AstKind::TSPropertySignature(prop) => prop.key.span() == span,
        AstKind::TSMethodSignature(method) => method.key.span() == span,
        AstKind::JSXAttribute(attr) => {
            matches!(&attr.value, Some(JSXAttributeValue::StringLiteral(value)) if value.span == span)
        }
        AstKind::TSEnumMember(member) => {
            member.initializer.as_ref().is_some_and(|init| init.span() == span)
                || matches!(&member.id, TSEnumMemberName::String(id) if id.span == span)
        }
        AstKind::TSExternalModuleDeclaration(decl) => decl.id.span == span,
        AstKind::TSExternalModuleReference(ref_node) => ref_node.expression.span == span,
        AstKind::TSImportType(import_type) => import_type.source.span == span,
        _ => false,
    }
}

/// Returns true if the string ends with an odd number of backslashes.
/// This is used to detect cases where using String.raw would be invalid,
/// as an odd number of trailing backslashes would escape the closing backtick.
fn has_odd_trailing_backslashes(s: &str) -> bool {
    let count = s.chars().rev().take_while(|&c| c == '\\').count();
    count % 2 == 1
}

fn ends_with_keyword(source: &str) -> bool {
    source.ends_with("of") || RESERVED_KEYWORDS.iter().any(|&keyword| source.ends_with(keyword))
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass: Vec<&str> = vec![
        r"const file = String.raw`C:\windows\style\path\to\file.js`;",
        r"const regexp = new RegExp(String.raw`foo\.bar`);",
        r"a = '\''",
        r"'a\\b'",
        r#"import foo from "./foo\\bar.js";"#,
        r#"export {foo} from "./foo\\bar.js";"#,
        r#"export * from "./foo\\bar.js";"#,
        r"import 'm' with {'a\\b': 'v'};",
        r"import 'm' with {k: 'a\\b'};",
        r"import {'a\\b' as s} from 'm';",
        r"export {'a\\b' as s} from 'm';",
        r"export {s as 'a\\b'} from 'm';",
        r"export * as 'a\\b' from 'm';",
        r"a = {'a\\b': 1}",
        r"class C { 'a\\b' = 1 }",
        r"class C { 'a\\b'() {} }",
        r"class C { accessor 'a\\b' = 1 }",
        r"abstract class C { abstract 'a\\b': number }",
        r"abstract class C { abstract ['a\\b']: number }",
        r"abstract class C { abstract 'a\\b'(): void }",
        r"abstract class C { abstract ['a\\b'](): void }",
        r"abstract class C { abstract accessor 'a\\b': number }",
        r"abstract class C { abstract accessor ['a\\b']: number }",
        r"interface I { ['a\\b']: number }",
        r"interface I { ['a\\b'](): void }",
        r"declare module 'a\\b' {}",
        r"import type T = require('a\\b');",
        r"type T = import('a\\b');",
        r"type Path = `a\\b`;",
        r"enum Paths { File = `a\\b` }",
        r"const path = 'a\\b' as const;",
        r"const path = `a\\b` as const;",
        r"expect(foo).toMatchInlineSnapshot('a\\b')",
        r"expect(foo).toMatchInlineSnapshot(`a\\b`)",
        "
            a = '\\\\a \\
                b'
         ",
        r"a = 'a\\b\u{51}c'",
        "a = 'a\\\\b`'",
        "a = 'a\\\\b${foo}'",
        r#"<Component attribute="a\\b" />"#,
        r#"
             enum Files {
                Foo = "C:\\\\path\\\\to\\\\foo.js",
             }
        "#,
        r#"
             enum Foo {
                "\\\\a\\\\b" = "baz",
             }
        "#,
        r"const a = 'a\\';",
        // Non-ASCII characters with trailing backslash - should NOT be fixed
        // (regression test for byte-length vs char-length bug)
        r"const a = 'c:\\someöäü\\';",
        r"const a = 'c:\\日本語\\';",
        // String literals in type annotations should not be changed (String.raw is not valid in type positions)
        r#"declare const POSIX_REGEX_SOURCE: { ascii: "\\x00-\\x7F"; };"#,
        r#"type Foo = { path: "C:\\windows\\path"; };"#,
        r#"interface Bar { regex: "foo\\.bar"; }"#,
        r#"interface EventSchemas { "foo\\bar": Record<string, any>; }"#,
        r#"interface Methods { "foo\\bar"(): void; }"#,
        r#"const o = { "a\\b"() {} };"#,
        r#"let x: "a\\b";"#,
        r"const o = { newline: 'a\\b\nc', trail: 'a\\', interpolation: 'a\\b${foo}', tick: 'a\\b`' };",
        // TemplateLiteral valid cases
        "a = `a`",
        "a = `${foo}`",
        "a = `a${100}b`",
        r"a = `a\t${foo.bar}b\\c`",
        r"a = `${foo}\\a${bar}\``",
        r"a = `a\${`",
        r"a = `a$\{`",
        r"a = `${a}\'${b}\\`",
        r#"a = `\"a\\b`"#,
        r"a = `\\a${foo}b\\${foo}`",
        r"a = String.raw`a\\b`",
        "a = `\\\\a \\\nb`",
        // Unnecessary String.raw valid cases
        "a = foo`ab`",
        "a = foo().bar`ab`",
        "a = foo.bar()`ab`",
        r#"a = String["raw"]`ab`"#,
        "a = foo.raw`ab`",
        "a = String.foo`ab`",
        r"a = String.raw`a\b`",
        r"a = String.raw`a\b${foo}cd`",
        r"a = String.raw`ab${foo}c\nd`",
        "const String = { raw() {} }; a = String.raw`abc`;",
    ];

    let fail = vec![
        r#"const file = "C:\\windows\\style\\path\\to\\file.js";"#,
        r"const regexp = new RegExp('foo\\.bar');",
        r"a = 'a\\b'",
        r"a = {['a\\b']: b}",
        r"function a() {return'a\\b'}",
        r"function* a() {yield'a\\b'}",
        r"function a() {throw'a\\b'}",
        r"if (typeof'a\\b' === 'string') {}",
        r"const a = () => void'a\\b';",
        r"const foo = 'foo \\x46';",
        r"for (const f of'a\\b') {}",
        // Non-ASCII characters without trailing backslash - should be fixed
        r"const a = 'c:\\someöäü\\path';",
        r#"export const o = { b: "a\\b" };"#,
        r#"export const s = "a\\b";"#,
        r#"export const p = { "k": "a\\b" };"#,
        r#"const o = { 0: "a\\b", [key]: "a\\b", [0]: "a\\b", 1n: "a\\b", ["k"]: "a\\b" };"#,
        r#"const o = { "a\\b": "c\\d", ["a\\b"]: "c\\d" };"#,
        r"const o = { blank: ' \\t' };",
        r"class C { ['a\\b'] = 1 }",
        r"class C { ['a\\b']() {} }",
        r"class C { accessor ['a\\b'] = 1 }",
        r#"expect('a\\b').toMatchInlineSnapshot("")"#,
        r"expect(`a\\b`).toMatchInlineSnapshot(``)",
        // TemplateLiteral invalid cases
        r"a = `a\\b`",
        r"function a() {return`a\\b${foo}cd`}",
        r"a = {[`a\\b${foo}cd${foo.bar}e\\f`]: b}",
        r"a = `a${foo}${foo.bar}b\\c`",
        r#"a = `a\\b${"c\\d"}e`"#,
        "a = `\\\\a\nb`",
        r"a = `a\\b${ foo /* bar */}c\\d`",
        // Unnecessary String.raw invalid cases
        "a = String.raw`abc`",
        "a = String.raw`ab${foo}cd`",
        r#"a = String.raw`ab"c`"#,
        "a = String.raw`ab'c`",
        "a = String.raw`ab\nc`",
        "a = String.raw`ab\rc`",
        "a = String.raw`ab\u{2028}c`",
        "a\nString.raw`abc`",
        "a\nString.raw`a${b}`",
        "function foo() { return String.raw`abc` }",
        "function foo() { return String.raw\n`abc` }",
        "function foo() { return (String.raw\n`abc`) }",
        "function foo() { return (String.raw)\n`abc` }",
        "function read(ready) { return String.raw\n`x` && ready; }",
        "function read(ready) { throw String.raw\n`x` && ready; }",
        "function* read(ready) { yield String.raw\n`x` && ready; }",
        "String /* keep */ .raw`abc`;",
    ];

    let fix = vec![
        (
            r#"const file = "C:\\windows\\style\\path\\to\\file.js";"#,
            r"const file = String.raw`C:\windows\style\path\to\file.js`;",
        ),
        (
            r"const regexp = new RegExp('foo\\.bar');",
            r"const regexp = new RegExp(String.raw`foo\.bar`);",
        ),
        (r"a = 'a\\b'", r"a = String.raw`a\b`"),
        (r"a = {['a\\b']: b}", r"a = {[String.raw`a\b`]: b}"),
        (r"function a() {return'a\\b'}", r"function a() {return String.raw`a\b`}"),
        (r"const foo = 'foo \\x46';", r"const foo = String.raw`foo \x46`;"),
        (r"for (const f of'a\\b') {}", r"for (const f of String.raw`a\b`) {}"),
        (r"function* a() {yield'a\\b'}", r"function* a() {yield String.raw`a\b`}"),
        (r"function a() {throw'a\\b'}", r"function a() {throw String.raw`a\b`}"),
        (r"if (typeof'a\\b' === 'string') {}", r"if (typeof String.raw`a\b` === 'string') {}"),
        (r"const a = () => void'a\\b';", r"const a = () => void String.raw`a\b`;"),
        // Non-ASCII characters
        (r"const a = 'c:\\someöäü\\path';", r"const a = String.raw`c:\someöäü\path`;"),
        (r#"export const o = { b: "a\\b" };"#, r"export const o = { b: String.raw`a\b` };"),
        (r#"export const s = "a\\b";"#, r"export const s = String.raw`a\b`;"),
        (r#"export const p = { "k": "a\\b" };"#, r#"export const p = { "k": String.raw`a\b` };"#),
        (
            r#"const o = { 0: "a\\b", [key]: "a\\b", [0]: "a\\b", 1n: "a\\b", ["k"]: "a\\b" };"#,
            r#"const o = { 0: String.raw`a\b`, [key]: String.raw`a\b`, [0]: String.raw`a\b`, 1n: String.raw`a\b`, ["k"]: String.raw`a\b` };"#,
        ),
        (
            r#"const o = { "a\\b": "c\\d", ["a\\b"]: "c\\d" };"#,
            r#"const o = { "a\\b": String.raw`c\d`, [String.raw`a\b`]: String.raw`c\d` };"#,
        ),
        (r"const o = { blank: ' \\t' };", r"const o = { blank: String.raw` \t` };"),
        (r"class C { ['a\\b'] = 1 }", r"class C { [String.raw`a\b`] = 1 }"),
        (r"class C { ['a\\b']() {} }", r"class C { [String.raw`a\b`]() {} }"),
        (r"class C { accessor ['a\\b'] = 1 }", r"class C { accessor [String.raw`a\b`] = 1 }"),
        // TemplateLiteral fixes
        (r"a = `a\\b`", r"a = String.raw`a\b`"),
        (r"function a() {return`a\\b${foo}cd`}", r"function a() {return String.raw`a\b${foo}cd`}"),
        (
            r"a = {[`a\\b${foo}cd${foo.bar}e\\f`]: b}",
            r"a = {[String.raw`a\b${foo}cd${foo.bar}e\f`]: b}",
        ),
        (r"a = `a${foo}${foo.bar}b\\c`", r"a = String.raw`a${foo}${foo.bar}b\c`"),
        (r#"a = `a\\b${"c\\d"}e`"#, r"a = String.raw`a\b${String.raw`c\d`}e`"),
        ("a = `\\\\a\nb`", "a = String.raw`\\a\nb`"),
        (r"a = `a\\b${ foo /* bar */}c\\d`", r"a = String.raw`a\b${ foo /* bar */}c\d`"),
        // Unnecessary String.raw fixes
        ("a = String.raw`abc`", "a = 'abc'"),
        ("a = String.raw`ab${foo}cd`", "a = `ab${foo}cd`"),
        (r#"a = String.raw`ab"c`"#, r#"a = 'ab"c'"#),
        ("a = String.raw`ab'c`", r"a = 'ab\'c'"),
        ("a = String.raw`ab\nc`", "a = `ab\nc`"),
        ("a = String.raw`ab\rc`", "a = `ab\rc`"),
        ("a = String.raw`ab\u{2028}c`", "a = `ab\u{2028}c`"),
        ("a\nString.raw`abc`", "a\n'abc'"),
        ("a\nString.raw`a${b}`", "a\n;`a${b}`"),
        ("function foo() { return String.raw`abc` }", "function foo() { return 'abc' }"),
        ("function foo() { return String.raw\n`abc` }", "function foo() { return (\n'abc') }"),
        ("function foo() { return (String.raw\n`abc`) }", "function foo() { return (\n'abc') }"),
        ("function foo() { return (String.raw)\n`abc` }", "function foo() { return (\n'abc') }"),
        (
            "function read(ready) { return String.raw\n`x` && ready; }",
            "function read(ready) { return (\n'x' && ready); }",
        ),
        (
            "function read(ready) { throw String.raw\n`x` && ready; }",
            "function read(ready) { throw (\n'x' && ready); }",
        ),
        (
            "function* read(ready) { yield String.raw\n`x` && ready; }",
            "function* read(ready) { yield (\n'x') && ready; }",
        ),
        // Comment inside tag: report only, no fix
        ("String /* keep */ .raw`abc`;", "String /* keep */ .raw`abc`;"),
    ];

    Tester::new(PreferStringRaw::NAME, PreferStringRaw::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();

    let dts_pass = vec![r#"declare const POSIX_REGEX_SOURCE: { ascii: "\\x00-\\x7F"; };"#];
    let dts_fail: Vec<&str> = vec![];

    Tester::new(PreferStringRaw::NAME, PreferStringRaw::PLUGIN, dts_pass, dts_fail)
        .change_rule_path("test.d.ts")
        .intentionally_allow_no_fix_tests()
        .test();

    // `.ts` file test for `<const>` angle-bracket assertion (not valid in `.tsx`).
    let ts_pass = vec![r"const path = <const>'a\\b';", r"const path = <const>`a\\b`;"];
    let ts_fail: Vec<&str> = vec![];

    Tester::new(PreferStringRaw::NAME, PreferStringRaw::PLUGIN, ts_pass, ts_fail)
        .change_rule_path("test.ts")
        .intentionally_allow_no_fix_tests()
        .test();
}
