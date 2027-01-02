use oxc_ast::{
    AstKind,
    ast::{ImportAttributeKey, ImportDeclarationSpecifier, ModuleExportName, StringLiteral},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};
use oxc_syntax::identifier::{is_identifier_name, is_identifier_part};

use crate::{AstNode, context::LintContext, rule::Rule};

fn prefer_identifier_import_export_specifiers_diagnostic(
    span: Span,
    identifier: &str,
    literal: &str,
) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!(
        "Prefer identifier `{identifier}` over string literal `{literal}`."
    ))
    .with_help(format!("Replace `{literal}` with `{identifier}`."))
    .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct PreferIdentifierImportExportSpecifiers;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Prefer identifier syntax over string-literal syntax in import and export specifiers and
    /// import attribute keys when the string is a valid identifier name.
    ///
    /// ### Why is this bad?
    ///
    /// String literals in import/export specifiers and import attribute keys are only necessary
    /// when the name cannot be written as a valid identifier (for example, names containing spaces
    /// or hyphens). Using string literals for valid identifier names adds unnecessary noise and
    /// makes module declarations harder to read.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// <!-- oxfmt-ignore-start -->
    /// ```js
    /// import { "foo" as foo } from "foo";
    /// export { foo as "bar" };
    /// export { "baz" as qux } from "bar";
    /// export * as "ns" from "baz";
    /// import data from "data.json" with { "type": "json" };
    /// ```
    /// <!-- oxfmt-ignore-end -->
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// import { foo as foo } from "foo";
    /// export { foo as bar };
    /// export { baz as qux } from "bar";
    /// export * as ns from "baz";
    /// import data from "data.json" with { type: "json" };
    /// import { "a string" as aString } from "qux";
    /// ```
    PreferIdentifierImportExportSpecifiers,
    unicorn,
    style,
    recommended,
    fix,
    version = "next",
    short_description = "Prefer identifiers over string literals in import and export specifiers.",
);

impl Rule for PreferIdentifierImportExportSpecifiers {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        match node.kind() {
            AstKind::ImportDeclaration(import_decl) => {
                let Some(specifiers) = &import_decl.specifiers else {
                    return;
                };
                for specifier in specifiers {
                    if let ImportDeclarationSpecifier::ImportSpecifier(specifier) = specifier {
                        check_module_export_name(&specifier.imported, ctx);
                    }
                }
            }
            AstKind::ExportNamedDeclaration(export_decl) => {
                for specifier in &export_decl.specifiers {
                    check_module_export_name(&specifier.exported, ctx);
                }
            }
            AstKind::ExportFromDeclaration(export_decl) => {
                for specifier in &export_decl.specifiers {
                    check_module_export_name(&specifier.local, ctx);
                    if specifier.local.span() != specifier.exported.span() {
                        check_module_export_name(&specifier.exported, ctx);
                    }
                }
            }
            AstKind::ExportAllDeclaration(export_decl) => {
                if let Some(exported) = &export_decl.exported {
                    check_module_export_name(exported, ctx);
                }
            }
            AstKind::WithClause(with_clause) => {
                for entry in &with_clause.with_entries {
                    if let ImportAttributeKey::StringLiteral(string_literal) = &entry.key {
                        check_string_literal(string_literal, ctx);
                    }
                }
            }
            _ => {}
        }
    }
}

fn check_module_export_name(name: &ModuleExportName<'_>, ctx: &LintContext<'_>) {
    if let ModuleExportName::StringLiteral(string_literal) = name {
        check_string_literal(string_literal, ctx);
    }
}

fn check_string_literal(string_literal: &StringLiteral<'_>, ctx: &LintContext<'_>) {
    let Some(identifier) = string_literal.value.as_str() else {
        return;
    };

    if !is_identifier_name(identifier) {
        return;
    }

    let span = string_literal.span;
    let literal = ctx.source_range(span);
    ctx.diagnostic_with_fix(
        prefer_identifier_import_export_specifiers_diagnostic(span, identifier, literal),
        |fixer| fixer.replace(span, build_replacement(ctx.source_text(), span, identifier)),
    );
}

fn build_replacement(source_text: &str, span: Span, identifier: &str) -> String {
    let needs_leading_space =
        source_text[..span.start as usize].chars().next_back().is_some_and(is_identifier_part);
    let needs_trailing_space = source_text[span.end as usize..]
        .chars()
        .next()
        .is_some_and(|c| is_identifier_part(c) || c == '\\');

    let mut replacement = String::with_capacity(
        identifier.len() + usize::from(needs_leading_space) + usize::from(needs_trailing_space),
    );
    if needs_leading_space {
        replacement.push(' ');
    }
    replacement.push_str(identifier);
    if needs_trailing_space {
        replacement.push(' ');
    }
    replacement
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        r#"import "foo";"#,
        r#"import foo from "foo";"#,
        r#"import * as foo from "foo";"#,
        r#"import {foo} from "foo";"#,
        r#"import {foo as bar} from "foo";"#,
        r#"import {"a string" as aString} from "foo";"#,
        r#"import {"foo-bar" as fooBar} from "foo";"#,
        r#"import {"" as empty} from "foo";"#,
        "const foo = 1;\nexport {foo};",
        "const foo = 1;\nexport {foo as bar};",
        r#"export {foo} from "foo";"#,
        r#"export {foo as bar} from "foo";"#,
        "const foo = 1;\nexport {foo as \"a string\"};",
        "const foo = 1;\nexport {foo as \"foo-bar\"};",
        r#"export {"a string" as aString} from "foo";"#,
        r#"export {"foo-bar" as fooBar} from "foo";"#,
        r#"export {"" as empty} from "foo";"#,
        r#"export * from "foo";"#,
        r#"export * as foo from "foo";"#,
        r#"export * as "a string" from "foo";"#,
        r#"import foo from "foo" with {type: "json"};"#,
        r#"import foo from "foo" with {"foo-bar": "json"};"#,
        r#"import foo from "foo" with {"": "json"};"#,
        r#"import foo from "foo" with {"0": "json"};"#,
        r#"export {foo} from "foo" with {"a string": "x"};"#,
        r#"import {"\u{1F600}" as emoji} from "foo";"#,
        r#"import foo from "foo" with {"\uD800": "json"};"#,
    ];

    let fail = vec![
        r#"import {"foo" as foo} from "foo";"#,
        r#"import {"default" as defaultExport} from "foo";"#,
        r#"import {"foo" as foo, "bar" as bar} from "foo";"#,
        r#"import {"foo" as foo} from "foo" with {type: "json"};"#,
        r#"import {"foo"as foo} from "foo";"#,
        r#"import {"\u0066oo" as foo} from "foo";"#,
        "const foo = 1;\nexport {foo as \"bar\"};",
        "const foo = 1;\nexport {foo as \"default\"};",
        "const foo = 1, baz = 2;\nexport {foo as \"bar\", baz as \"qux\"};",
        "const foo = 1;\nexport {foo as\"bar\"};",
        "const foo = 1;\nexport {foo as \"\\u0062ar\"};",
        r#"export {"foo" as bar} from "foo";"#,
        r#"export {"default" as defaultExport} from "foo";"#,
        r#"export {"foo" as bar, "baz" as qux} from "foo";"#,
        r#"export {"foo"} from "foo";"#,
        r#"export {"foo" as "bar"} from "foo";"#,
        r#"export {"foo"as bar} from "foo";"#,
        r#"export {"foo"as"bar"} from "foo";"#,
        r#"import type {"foo" as Foo} from "foo";"#,
        r#"export type {"foo" as Foo} from "foo";"#,
        r#"export * as "foo" from "foo";"#,
        r#"export * as"foo" from "foo";"#,
        r#"import foo from "foo" with {"type": "json"};"#,
        r#"export {foo} from "foo" with {"type": "json"};"#,
        r#"import foo from "foo" with{"type":"json"};"#,
        r#"import foo from "foo" with {"type": "json", "other": "x"};"#,
        r#"import {"if" as foo} from "foo";"#,
        r#"import {"yield" as foo} from "foo";"#,
        r#"import foo from "foo" with {"default": "json"};"#,
        r#"export {"foo" as "foo"} from "foo";"#,
        r#"export {"entryPoint"} from "./module.js";"#,
        r#"export * as"foo"from"foo";"#,
        r#"export * as "foo" from "foo" with {"type": "json"};"#,
        r#"import {type"foo" as Foo} from "foo";"#,
        r#"export {type"foo"as"bar"} from "foo";"#,
        r#"import {"foo"/*comment*/as foo} from "foo";"#,
        "const foo = 1;\nexport {foo as/*comment*/\"bar\"};",
        r#"import {"café" as cafe, "$" as dollar, "_" as underscore} from "foo";"#,
        r#"export {"a string" as "bar"} from "foo";"#,
        r#"export {"foo" as "a string"} from "foo";"#,
        r#"export {"type"} from "foo";"#,
        r#"import {"type" as t} from "foo";"#,
        r#"declare module "foo" with {"type": "json"} {}"#,
    ];

    let fix = vec![
        (r#"import {"foo" as foo} from "foo";"#, r#"import {foo as foo} from "foo";"#),
        (
            r#"import {"default" as defaultExport} from "foo";"#,
            r#"import {default as defaultExport} from "foo";"#,
        ),
        (
            r#"import {"foo" as foo, "bar" as bar} from "foo";"#,
            r#"import {foo as foo, bar as bar} from "foo";"#,
        ),
        (
            r#"import {"foo" as foo} from "foo" with {type: "json"};"#,
            r#"import {foo as foo} from "foo" with {type: "json"};"#,
        ),
        (r#"import {"foo"as foo} from "foo";"#, r#"import {foo as foo} from "foo";"#),
        (r#"import {"\u0066oo" as foo} from "foo";"#, r#"import {foo as foo} from "foo";"#),
        ("const foo = 1;\nexport {foo as \"bar\"};", "const foo = 1;\nexport {foo as bar};"),
        (
            "const foo = 1;\nexport {foo as \"default\"};",
            "const foo = 1;\nexport {foo as default};",
        ),
        (
            "const foo = 1, baz = 2;\nexport {foo as \"bar\", baz as \"qux\"};",
            "const foo = 1, baz = 2;\nexport {foo as bar, baz as qux};",
        ),
        ("const foo = 1;\nexport {foo as\"bar\"};", "const foo = 1;\nexport {foo as bar};"),
        ("const foo = 1;\nexport {foo as \"\\u0062ar\"};", "const foo = 1;\nexport {foo as bar};"),
        (r#"export {"foo" as bar} from "foo";"#, r#"export {foo as bar} from "foo";"#),
        (
            r#"export {"default" as defaultExport} from "foo";"#,
            r#"export {default as defaultExport} from "foo";"#,
        ),
        (
            r#"export {"foo" as bar, "baz" as qux} from "foo";"#,
            r#"export {foo as bar, baz as qux} from "foo";"#,
        ),
        (r#"export {"foo"} from "foo";"#, r#"export {foo} from "foo";"#),
        (r#"export {"foo" as "bar"} from "foo";"#, r#"export {foo as bar} from "foo";"#),
        (r#"export {"foo"as bar} from "foo";"#, r#"export {foo as bar} from "foo";"#),
        (r#"export {"foo"as"bar"} from "foo";"#, r#"export {foo as bar} from "foo";"#),
        (r#"import type {"foo" as Foo} from "foo";"#, r#"import type {foo as Foo} from "foo";"#),
        (r#"export type {"foo" as Foo} from "foo";"#, r#"export type {foo as Foo} from "foo";"#),
        (r#"export * as "foo" from "foo";"#, r#"export * as foo from "foo";"#),
        (r#"export * as"foo" from "foo";"#, r#"export * as foo from "foo";"#),
        (
            r#"import foo from "foo" with {"type": "json"};"#,
            r#"import foo from "foo" with {type: "json"};"#,
        ),
        (
            r#"export {foo} from "foo" with {"type": "json"};"#,
            r#"export {foo} from "foo" with {type: "json"};"#,
        ),
        (
            r#"import foo from "foo" with{"type":"json"};"#,
            r#"import foo from "foo" with{type:"json"};"#,
        ),
        (
            r#"import foo from "foo" with {"type": "json", "other": "x"};"#,
            r#"import foo from "foo" with {type: "json", other: "x"};"#,
        ),
        (r#"import {"if" as foo} from "foo";"#, r#"import {if as foo} from "foo";"#),
        (r#"import {"yield" as foo} from "foo";"#, r#"import {yield as foo} from "foo";"#),
        (
            r#"import foo from "foo" with {"default": "json"};"#,
            r#"import foo from "foo" with {default: "json"};"#,
        ),
        (r#"export {"foo" as "foo"} from "foo";"#, r#"export {foo as foo} from "foo";"#),
        (
            r#"export {"entryPoint"} from "./module.js";"#,
            r#"export {entryPoint} from "./module.js";"#,
        ),
        (r#"export * as"foo"from"foo";"#, r#"export * as foo from"foo";"#),
        (
            r#"export * as "foo" from "foo" with {"type": "json"};"#,
            r#"export * as foo from "foo" with {type: "json"};"#,
        ),
        (r#"import {type"foo" as Foo} from "foo";"#, r#"import {type foo as Foo} from "foo";"#),
        (r#"export {type"foo"as"bar"} from "foo";"#, r#"export {type foo as bar} from "foo";"#),
        (
            r#"import {"foo"/*comment*/as foo} from "foo";"#,
            r#"import {foo/*comment*/as foo} from "foo";"#,
        ),
        (
            "const foo = 1;\nexport {foo as/*comment*/\"bar\"};",
            "const foo = 1;\nexport {foo as/*comment*/bar};",
        ),
        (
            r#"import {"café" as cafe, "$" as dollar, "_" as underscore} from "foo";"#,
            r#"import {café as cafe, $ as dollar, _ as underscore} from "foo";"#,
        ),
        (
            r#"export {"a string" as "bar"} from "foo";"#,
            r#"export {"a string" as bar} from "foo";"#,
        ),
        (
            r#"export {"foo" as "a string"} from "foo";"#,
            r#"export {foo as "a string"} from "foo";"#,
        ),
        (r#"export {"type"} from "foo";"#, r#"export {type} from "foo";"#),
        (r#"import {"type" as t} from "foo";"#, r#"import {type as t} from "foo";"#),
        (
            r#"declare module "foo" with {"type": "json"} {}"#,
            r#"declare module "foo" with {type: "json"} {}"#,
        ),
    ];

    Tester::new(
        PreferIdentifierImportExportSpecifiers::NAME,
        PreferIdentifierImportExportSpecifiers::PLUGIN,
        pass,
        fail,
    )
    .expect_fix(fix)
    .test_and_snapshot();
}
