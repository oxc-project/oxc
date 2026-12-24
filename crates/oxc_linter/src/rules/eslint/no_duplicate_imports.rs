use rustc_hash::FxHashMap;
use schemars::JsonSchema;
use serde::Deserialize;
use smallvec::SmallVec;

use oxc_ast::ast::{ImportDeclarationSpecifier, ImportPhase, Statement};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;
use oxc_syntax::{identifier::is_white_space, line_terminator::is_line_terminator};

use crate::{
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
};

fn no_duplicate_imports_diagnostic(
    module_name: &str,
    span: Span,
    previous_span: Span,
) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("'{module_name}' import is duplicated"))
        .with_help("Merge the duplicated import into a single import statement")
        .with_labels([
            span.label("This import is duplicated"),
            previous_span.label("Can be merged with this import"),
        ])
}

fn no_duplicate_exports_diagnostic(
    module_name: &str,
    span: Span,
    previous_span: Span,
) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("'{module_name}' export is duplicated"))
        .with_help("Merge the duplicated exports into a single export statement")
        .with_labels([
            span.label("This export is duplicated"),
            previous_span.label("Can be merged with this"),
        ])
}

fn duplicate_import_export_diagnostic(
    module_name: &str,
    current: &Declaration,
    previous: &Declaration,
    is_export: bool,
) -> OxcDiagnostic {
    let (message, label, previous_label) = if is_export {
        (
            "export is duplicated as import",
            "This export is duplicated",
            "Previous import from this module",
        )
    } else {
        (
            "import is duplicated as export",
            "This import is duplicated",
            "Previous export from this module",
        )
    };
    let help = if current.kind == SpecifierKind::SideEffect
        || previous.kind == SpecifierKind::SideEffect
    {
        "Remove the redundant declaration if the other statement already loads this module."
    } else {
        "Import the bindings together and re-export them locally."
    };
    OxcDiagnostic::warn(format!("'{module_name}' {message}"))
        .with_help(help)
        .with_labels([current.span.label(label), previous.span.label(previous_label)])
}

#[derive(Debug, Default, Clone, JsonSchema, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct NoDuplicateImports {
    /// When `true`, check re-exports such as `export { foo } from "module"` against
    /// earlier imports and re-exports from the same module. Also check imports
    /// against earlier re-exports.
    ///
    /// Examples of **incorrect** code when `includeExports` is set to `true`:
    /// ```js
    /// import { merge } from 'module';
    ///
    /// export { find } from 'module'; // re-export which is an import and an export.
    /// ```
    ///
    /// Examples of **correct** code when `includeExports` is set to `true`:
    ///
    /// If re-exporting from an imported module, you should add the imports to the
    /// `import` statement, and export that directly, not use `export ... from`.
    /// ```js
    /// import { merge } from "lodash-es";
    /// export { merge as lodashMerge }
    /// ```
    ///
    /// ```js
    /// import { merge, find } from 'module';
    ///
    /// // cannot be merged with the above import
    /// export * as something from 'module';
    ///
    /// // cannot be written differently
    /// export * from 'module';
    /// ```
    include_exports: bool,
    /// When `true`, check `import type` and `export type` declarations separately from
    /// value declarations. Inline type specifiers such as `import { type Foo }` belong
    /// to the value declaration group.
    ///
    /// Examples of **correct** code when `allowSeparateTypeImports` is set to `true`:
    /// ```js
    /// import { foo } from "module";
    /// import type { Bar } from "module";
    /// ```
    ///
    /// ```js
    /// import { type Foo } from "module";
    /// import type { Bar } from "module";
    /// ```
    allow_separate_type_imports: bool,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallow duplicate module imports.
    ///
    /// ### Why is this bad?
    ///
    /// Using a single import statement per module will make the code clearer because you can see
    /// everything being imported from that module on one line.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    ///
    /// In the following example the module import on line 1 is repeated on line 3. These can be
    /// combined to make the list of imports more succinct.
    /// ```js
    /// import { merge } from 'module';
    /// import something from 'another-module';
    /// import { find } from 'module';
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// import { merge, find } from 'module';
    /// import something from 'another-module';
    /// ```
    NoDuplicateImports,
    eslint,
    style,
    pending,
    config = NoDuplicateImports,
    version = "0.13.2",
    short_description = "Disallow duplicate module imports.",
);

impl Rule for NoDuplicateImports {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run_once(&self, ctx: &LintContext) {
        if ctx.module_record().requested_modules.is_empty() {
            return;
        }

        let mut modules: FxHashMap<(&str, bool), ModuleDeclarations> = FxHashMap::default();
        for statement in &ctx.nodes().program().body {
            let (source, kind, is_type, is_export) = match statement {
                Statement::ImportDeclaration(import)
                    if ctx.row_context().read(import).phase != Some(ImportPhase::Source) =>
                {
                    let kind = match ctx
                        .row_context()
                        .read(import)
                        .specifiers
                        .as_ref()
                        .and_then(|specifiers| specifiers.last())
                    {
                        Some(ImportDeclarationSpecifier::ImportSpecifier(_)) => {
                            SpecifierKind::Named
                        }
                        Some(ImportDeclarationSpecifier::ImportNamespaceSpecifier(_)) => {
                            SpecifierKind::Namespace
                        }
                        Some(ImportDeclarationSpecifier::ImportDefaultSpecifier(_)) => {
                            SpecifierKind::Default
                        }
                        None => SpecifierKind::SideEffect,
                    };
                    (
                        &ctx.row_context().read(import).source,
                        kind,
                        ctx.row_context().read(import).import_kind.is_type(),
                        false,
                    )
                }
                Statement::ExportFromDeclaration(export) if self.include_exports => {
                    let kind = if export.specifiers.is_empty() {
                        SpecifierKind::SideEffect
                    } else {
                        SpecifierKind::Named
                    };
                    (&export.source, kind, export.export_kind.is_type(), true)
                }
                Statement::ExportAllDeclaration(export) if self.include_exports => {
                    let kind = if export.exported.is_some() {
                        SpecifierKind::Namespace
                    } else {
                        SpecifierKind::ExportAll
                    };
                    (&export.source, kind, export.export_kind.is_type(), true)
                }
                _ => continue,
            };

            let Some(module) = source.value.as_str() else { continue };
            let module = module.trim_matches(|c| is_white_space(c) || is_line_terminator(c));
            if module.is_empty() {
                continue;
            }

            let current = Declaration { kind, is_type, span: source.span };
            let declarations =
                modules.entry((module, self.allow_separate_type_imports && is_type)).or_default();
            let (same, other) = if is_export {
                (&mut declarations.exports, &declarations.imports)
            } else {
                (&mut declarations.imports, &declarations.exports)
            };

            if let Some(previous) = same.iter().find(|previous| current.can_merge(previous)) {
                ctx.diagnostic(if is_export {
                    no_duplicate_exports_diagnostic(module, current.span, previous.span)
                } else {
                    no_duplicate_imports_diagnostic(module, current.span, previous.span)
                });
            }
            if let Some(previous) = other.iter().find(|previous| current.can_merge(previous)) {
                ctx.diagnostic(duplicate_import_export_diagnostic(
                    module, &current, previous, is_export,
                ));
            }
            if !same.iter().any(|seen| seen.kind == kind && seen.is_type == is_type) {
                same.push(current);
            }
        }
    }
}

#[derive(Default)]
struct ModuleDeclarations {
    imports: SmallVec<[Declaration; 1]>,
    exports: SmallVec<[Declaration; 1]>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SpecifierKind {
    Named,
    Default,
    Namespace,
    SideEffect,
    ExportAll,
}

struct Declaration {
    kind: SpecifierKind,
    is_type: bool,
    span: Span,
}

impl Declaration {
    fn can_merge(&self, other: &Self) -> bool {
        use SpecifierKind::{Default, ExportAll, Named, Namespace, SideEffect};

        match (self.kind, other.kind) {
            (SideEffect, _) | (_, SideEffect) | (ExportAll, ExportAll) => true,
            (ExportAll, _) | (_, ExportAll) | (Named, Namespace) | (Namespace, Named) => false,
            (Default, Named) | (Named, Default) => !(self.is_type && other.is_type),
            _ => true,
        }
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        (
            r#"import os from "os";
            import fs from "fs";"#,
            None,
        ),
        (r#"import { merge } from "lodash-es";"#, None),
        (r#"import _, { merge } from "lodash-es";"#, None),
        (r#"import * as Foobar from "async";"#, None),
        (r#"import "foo""#, None),
        (
            r#"import os from "os";
            export { something } from "os";"#,
            None,
        ),
        (
            r#"import * as bar from "os";
            import { baz } from "os";"#,
            None,
        ),
        (
            r#"import foo, * as bar from "os";
            import { baz } from "os";"#,
            None,
        ),
        (
            r#"import foo, { bar } from "os";
            import * as baz from "os";"#,
            None,
        ),
        (
            r#"import os from "os";
            export { hello } from "hello";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import os from "os";
            export * from "hello";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import os from "os";
            export { hello as hi } from "hello";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import os from "os";
            export default function(){};"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import { merge } from "lodash-es";
            export { merge as lodashMerge }"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"export { something } from "os";
            export * as os from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import { something } from "os";
            export * as os from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import * as os from "os";
            export { something } from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import os from "os";
            export * from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"export { something } from "os";
            export * from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import type { Os } from "os";
            import type { Fs } from "fs";"#,
            None,
        ),
        (
            r#"import { type Os } from "os";
            import type { Fs } from "fs";"#,
            None,
        ),
        (r#"import type { Merge } from "lodash-es";"#, None),
        (r#"import _, { type Merge } from "lodash-es";"#, None),
        (r#"import type * as Foobar from "async";"#, None),
        (
            r#"import type Os from "os";
            export type { Something } from "os";"#,
            None,
        ),
        (
            r#"import type Os from "os";
            export { type Something } from "os";"#,
            None,
        ),
        (
            r#"import type * as Bar from "os";
            import { type Baz } from "os";"#,
            None,
        ),
        (
            r#"import foo, * as bar from "os";
            import { type Baz } from "os";"#,
            None,
        ),
        (
            r#"import foo, { type bar } from "os";
            import type * as Baz from "os";"#,
            None,
        ),
        (
            r#"import type { Merge } from "lodash-es";
            import type _ from "lodash-es";"#,
            None,
        ),
        (
            r#"import type Os from "os";
            export { type Hello } from "hello";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import type Os from "os";
            export type * from "hello";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import type Os from "os";
            export { type Hello as Hi } from "hello";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import type Os from "os";
            export default function(){};"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import { type Merge } from "lodash-es";
            export { Merge as lodashMerge }"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"export type { Something } from "os";
            export * as os from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import { type Something } from "os";
            export * as os from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import type * as Os from "os";
            export { something } from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import type Os from "os";
            export * from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import type Os from "os";
            export type { Something } from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import { M, MC } from "./types.ts";
            export { M, MC };"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import type { M, MC } from "./types.ts";
            export type { M, MC };"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"export type { Something } from "os";
            export * from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import { foo, type Bar } from "module";"#,
            Some(serde_json::json!([{ "allowSeparateTypeImports": true }])),
        ),
        (
            r#"import { foo } from "module";
            import type { Bar } from "module";"#,
            Some(serde_json::json!([{ "allowSeparateTypeImports": true }])),
        ),
        (
            r#"import { type Foo } from "module";
            import type { Bar } from "module";"#,
            Some(serde_json::json!([{ "allowSeparateTypeImports": true }])),
        ),
        (
            r#"import { foo, type Bar } from "module";
            export { type Baz } from "module2";"#,
            Some(serde_json::json!([{ "allowSeparateTypeImports": true, "includeExports": true }])),
        ),
        (
            r#"import type { Foo } from "module";
            export { bar, type Baz } from "module";"#,
            Some(serde_json::json!([{ "allowSeparateTypeImports": true, "includeExports": true }])),
        ),
        (
            r#"import { type Foo } from "module";
            export type { Bar } from "module";"#,
            Some(serde_json::json!([{ "allowSeparateTypeImports": true, "includeExports": true }])),
        ),
        (
            r#"import type * as Foo from "module";
            export { type Bar } from "module";"#,
            Some(serde_json::json!([{ "allowSeparateTypeImports": true, "includeExports": true }])),
        ),
        (
            r#"import { type Foo } from "module";
            export type * as Bar from "module";"#,
            Some(serde_json::json!([{ "allowSeparateTypeImports": true, "includeExports": true }])),
        ),
        (
            r#"import { foo } from "module";
            import type Bar from "module";
            import type { Baz } from "module";"#,
            Some(serde_json::json!([{ "allowSeparateTypeImports": true }])),
        ),
        (
            r#"export { value1, value2 } from "some-module";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import source wasm from "module";
            import value from "module";"#,
            None,
        ),
        (
            r#"import source wasm from "module";
            export * as ns from "module";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import type { Foo } from "module";
            import "module";"#,
            Some(serde_json::json!([{ "allowSeparateTypeImports": true }])),
        ),
        (
            r#"import "module";
            import type { Foo } from "module";"#,
            Some(serde_json::json!([{ "allowSeparateTypeImports": true }])),
        ),
        (
            r#"import "os";
            export type { Os } from "os";"#,
            Some(serde_json::json!([{ "allowSeparateTypeImports": true, "includeExports": true }])),
        ),
        (
            r#"import "os";
            export type * from "os";"#,
            Some(serde_json::json!([{ "allowSeparateTypeImports": true, "includeExports": true }])),
        ),
        (
            r#"import { a } from "m";
            import b, * as ns from "m";"#,
            None,
        ),
        (
            r#"import * as ns from "m";
            import b, { a } from "m";"#,
            None,
        ),
        (
            r#"import "";
            import "";"#,
            None,
        ),
    ];

    let fail = vec![
        (
            r#"import "fs";
            import "fs""#,
            None,
        ),
        (
            r#"import { merge } from "lodash-es";
            import { find } from "lodash-es";"#,
            None,
        ),
        (
            r#"import { merge } from "lodash-es";
            import _ from "lodash-es";"#,
            None,
        ),
        (
            r#"import os from "os";
            import { something } from "os";
            import * as foobar from "os";"#,
            None,
        ),
        (
            r#"import * as modns from "lodash-es";
            import { merge } from "lodash-es";
            import { baz } from "lodash-es";"#,
            None,
        ),
        (
            r#"export { os } from "os";
            export { something } from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import os from "os";
            export { os as foobar } from "os";
            export { something } from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import os from "os";
            export { something } from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import os from "os";
            export * as os from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"export * as os from "os";
            import os from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import * as modns from "mod";
            export * as  modns from "mod";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"export * from "os";
            export * from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import "os";
            export * from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import { type Merge } from "lodash-es";
            import { type Find } from "lodash-es";"#,
            None,
        ),
        (
            r#"import { type Merge } from "lodash-es";
            import type { Find } from "lodash-es";"#,
            None,
        ),
        (
            r#"import type { Merge } from "lodash-es";
            import type { Find } from "lodash-es";"#,
            None,
        ),
        (
            r#"import type Os from "os";
            import type { Something } from "os";
            import type * as Foobar from "os";"#,
            None,
        ),
        (
            r#"import type * as Modns from "lodash-es";
            import type { Merge } from "lodash-es";
            import type { Baz } from "lodash-es";"#,
            None,
        ),
        (
            r#"import { type Foo } from "module";
            export type { Bar } from "module";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"export { os } from "os";
            export type { Something } from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"export type { Os } from "os";
            export type { Something } from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import type { Os } from "os";
            export type { Os as Foobar } from "os";
            export type { Something } from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import type { Os } from "os";
            export type { Something } from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import type Os from "os";
            export type * as Os from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import type * as Modns from "mod";
            export type * as Modns from "mod";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"export type * from "os";
            export type * from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import "os";
            export type { Os } from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            "import { someValue } from 'module';
            import { anotherValue } from 'module';",
            Some(serde_json::json!([{ "allowSeparateTypeImports": true }])),
        ),
        (
            r#"import type { Merge } from "lodash-es";
            import type { Find } from "lodash-es";"#,
            Some(serde_json::json!([{ "allowSeparateTypeImports": true }])),
        ),
        (
            "import { someValue, type Foo } from 'module';
            import type { SomeType } from 'module';
            import type { AnotherType } from 'module';",
            Some(serde_json::json!([{ "allowSeparateTypeImports": true }])),
        ),
        (
            "import { type Foo } from 'module';
            import { type Bar } from 'module';",
            Some(serde_json::json!([{ "allowSeparateTypeImports": true }])),
        ),
        (
            r#"export type { Foo } from "module";
            export type { Bar } from "module";"#,
            Some(serde_json::json!([{ "allowSeparateTypeImports": true, "includeExports": true }])),
        ),
        (
            r#"import { foo } from "module";
            import type { Bar } from "module";
            import { baz } from "module";"#,
            Some(serde_json::json!([{ "allowSeparateTypeImports": true }])),
        ),
        (
            r#"import type { Foo } from "module";
            import { bar } from "module";
            import { baz } from "module";"#,
            Some(serde_json::json!([{ "allowSeparateTypeImports": true }])),
        ),
        (
            r#"import type { Foo } from "module";
            import { bar } from "module";
            export type { Baz } from "module";"#,
            Some(serde_json::json!([{ "allowSeparateTypeImports": true, "includeExports": true }])),
        ),
        (
            r#"export { foo } from "module";
            import type { Bar } from "module";
            export { baz } from "module";"#,
            Some(serde_json::json!([{ "allowSeparateTypeImports": true, "includeExports": true }])),
        ),
        (
            r#"import { type Foo } from "module";
            export { type Bar } from "module";
            export { type Baz } from "module";"#,
            Some(serde_json::json!([{ "allowSeparateTypeImports": true, "includeExports": true }])),
        ),
        (
            r#"import { type Foo } from "module";
            export { type Bar } from "module";
            export { regular } from "module";"#,
            Some(serde_json::json!([{ "allowSeparateTypeImports": true, "includeExports": true }])),
        ),
        (
            r#"import { type Foo } from "module";
            import { regular } from "module";
            export { type Bar } from "module";
            export { regular as other } from "module";"#,
            Some(serde_json::json!([{ "allowSeparateTypeImports": true, "includeExports": true }])),
        ),
        (
            r#"import { foo } from "module";
            import "module";"#,
            None,
        ),
        (
            r#"import "module";
            import { foo } from "module";"#,
            None,
        ),
        (
            r#"import * as ns from "module";
            import "module";"#,
            None,
        ),
        (
            r#"import type { Foo } from "module";
            import "module";"#,
            None,
        ),
        (
            r#"import type { Foo } from "module";
            import "module";
            import "module";"#,
            Some(serde_json::json!([{ "allowSeparateTypeImports": true }])),
        ),
        (
            r#"import { foo } from "module";
            import "os";
            export * from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import { foo } from "module";
            import "os";
            export * as ns from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import { foo } from "module";
            import "os";
            export { bar } from "os";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import type A from "m";
            import type { B } from "m";
            import type { C } from "m";"#,
            Some(serde_json::json!([{ "allowSeparateTypeImports": true }])),
        ),
        (
            r#"import { a } from "m";
            import "m";
            import * as ns from "m";"#,
            None,
        ),
        (
            r#"export * from "m";
            import "m";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import "m";
            export { a, b } from "m";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"export * as a from "m";
            export * as b from "m";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import type Foo from "m";
            export { type Bar } from "m";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import {} from "m";
            export {} from "m";"#,
            Some(serde_json::json!([{ "includeExports": true }])),
        ),
        (
            r#"import " m ";
            import "m";"#,
            None,
        ),
    ];

    Tester::new(NoDuplicateImports::NAME, NoDuplicateImports::PLUGIN, pass, fail)
        .test_and_snapshot();
}
