use std::path::{Path, PathBuf};

use oxc_ast::{AstKind, ast::Expression};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;

use crate::{AstNode, context::LintContext, rule::Rule};

fn no_relative_packages_diagnostic(span: Span, specifier: &str, package: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn("Relative import from another package is not allowed")
        .with_help(format!("Import from package `{package}` by name instead of `{specifier}`"))
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct NoRelativePackages;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Forbids importing another package through a relative path. Imports, re-exports
    /// and `import()` are checked; `require()` is not.
    ///
    /// ### Why is this bad?
    ///
    /// It bypasses the other package's public entry point and breaks once the package
    /// is published or moved. This is common in workspaces, where a sibling can be reached
    /// as `../package` although `package` is correct.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// // in packages/foo/index.js
    /// import bar from '../bar'; // Import sibling package using relative path
    /// import entry from '../../entry.js'; // Import from parent package using relative path
    /// // in entry.js
    /// import bar from './packages/bar'; // Import child package using relative path
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// // in packages/foo/index.js
    /// import bar from 'bar'; // Import sibling package using package name
    /// // in entry.js
    /// import bar from 'bar'; // Import sibling package using package name
    /// ```
    NoRelativePackages,
    import,
    restriction,
    version = "next",
    short_description = "Disallow importing packages through relative paths.",
);

impl Rule for NoRelativePackages {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let (specifier, span) = match node.kind() {
            AstKind::ImportDeclaration(import) if !import.import_kind.is_type() => {
                (import.source.value, import.source.span)
            }
            AstKind::ExportFromDeclaration(export) if !export.export_kind.is_type() => {
                (export.source.value, export.source.span)
            }
            AstKind::ExportAllDeclaration(export) if !export.export_kind.is_type() => {
                (export.source.value, export.source.span)
            }
            AstKind::ImportExpression(import) => match &import.source {
                Expression::StringLiteral(source) => (source.value, source.span),
                _ => return,
            },
            _ => return,
        };
        let Some(specifier) = specifier.as_str() else {
            return;
        };
        if !matches!(specifier.split('/').next(), Some("." | "..")) {
            return;
        }
        let Some(imported_package) =
            resolve(ctx, specifier).and_then(|target| package_name(&target))
        else {
            return;
        };
        if package_name(ctx.file_path()).is_some_and(|name| name != imported_package) {
            ctx.diagnostic(no_relative_packages_diagnostic(span, specifier, &imported_package));
        }
    }
}

/// File or directory a relative `specifier` points to.
fn resolve(ctx: &LintContext<'_>, specifier: &str) -> Option<PathBuf> {
    if let Some(module) = ctx.module_record().get_loaded_module(specifier) {
        return Some(module.resolved_absolute_path.clone());
    }
    // The module graph holds no dynamic imports and no non-JavaScript files.
    let target = ctx.file_path().parent()?.join(specifier);
    ["", ".js", ".jsx", ".mjs", ".cjs", ".ts", ".tsx", ".json"].iter().find_map(|extension| {
        let mut candidate = target.clone().into_os_string();
        candidate.push(extension);
        PathBuf::from(candidate).canonicalize().ok()
    })
}

/// Name of the package owning `file`: the closest `package.json` above it that has a `name`.
fn package_name(file: &Path) -> Option<String> {
    file.ancestors().find_map(|dir| {
        let text = std::fs::read_to_string(dir.join("package.json")).ok()?;
        let json: serde_json::Value =
            serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
        Some(json.get("name")?.as_str()?.to_string())
    })
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        "import bar from 'bar'",
        "import bar from '@scope/bar'",
        "import foo from './index.js'",
        "import foo from '.'",
        "import foo from '../package-scoped/index.js'",
        "import foo from '../not/a/file/path.js'",
        "import foo from '/absolute/path/foo'",
        "import type { Foo } from '../package-named'",
        "export type { Foo } from '../package-named'",
        "export type * from '../package-named'",
        "export const foo = 1",
        "const bar = require('../package-named')",
        "const bar = import('bar')",
        "const bar = import(name)",
        "import a from '\\uD800'",
        "import a from '../../../../../../../../../../../..'",
    ];

    let fail = vec![
        "const bar = import('../package-named')",
        "const bar = import('../package-named/index')",
        "import data from '../package-named/package.json'",
        "import '../package-named/style.css'",
        "import bom from '../bom-package'",
        "import { type Foo } from '../package-named'",
        "import foo from '../package-named'",
        "import foo from '../package-named/index.js'",
        "import '../package-named'",
        "export { foo } from '../package-named'",
        "export * from '../package-named'",
        "import a from '../package-named'\nimport b from '../package-named'",
    ];

    Tester::new(NoRelativePackages::NAME, NoRelativePackages::PLUGIN, pass, fail)
        .change_rule_path("package-scoped/importer.ts")
        .with_import_plugin(true)
        .test_and_snapshot();

    let pass = vec!["import foo from './index.js'"];
    let fail = vec!["import foo from '../../package-named'"];

    Tester::new(NoRelativePackages::NAME, NoRelativePackages::PLUGIN, pass, fail)
        .change_rule_path("named-parent/unnamed/importer.ts")
        .with_import_plugin(true)
        .with_snapshot_suffix("unnamed_package")
        .test_and_snapshot();
}
