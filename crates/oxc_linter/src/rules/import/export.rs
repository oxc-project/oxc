use std::path::PathBuf;

use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::SmallVec;

use oxc_diagnostics::{LabeledSpan, OxcDiagnostic};
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;
use oxc_str::CompactStr;

use crate::{
    ModuleRecord,
    context::LintContext,
    module_record::{ExportEntry, ExportExportName},
    rule::Rule,
};

fn no_named_export(module_name: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("No named exports found in module '{module_name}'"))
        .with_help("Remove the `export *` re-export, or add named exports to the target module.")
        .with_label(span)
}

/// <https://github.com/import-js/eslint-plugin-import/blob/v2.29.1/docs/rules/export.md>
#[derive(Debug, Default, Clone)]
pub struct Export;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Reports funny business with exports, like repeated exports of names or defaults.
    ///
    /// ### Why is this bad?
    ///
    /// Having multiple exports of the same name can lead to ambiguity and confusion
    /// in the codebase. It makes it difficult to track which export is being used
    /// and can result in runtime errors if the wrong export is referenced.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// let foo;
    /// export { foo }; // Multiple exports of name 'foo'.
    /// export * from "./export-all"; // Conflicts if export-all.js also exports foo
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// let foo;
    /// export { foo as foo1 }; // Renamed export to avoid conflict
    /// export * from "./export-all"; // No conflict if export-all.js also exports foo
    /// ```
    Export,
    import,
    nursery,
    version = "0.0.21",
    short_description =
        "Reports funny business with exports, like repeated exports of names or defaults.",
);

impl Rule for Export {
    fn run_once(&self, ctx: &LintContext<'_>) {
        let module_record = ctx.module_record();
        let mut export_names: FxHashMap<(CompactStr, bool), ExportNameSpans> = FxHashMap::default();

        for export_entry in
            module_record.local_export_entries.iter().chain(&module_record.indirect_export_entries)
        {
            let Some((name, span)) = export_name(export_entry) else {
                continue;
            };

            let entry =
                export_names.entry((CompactStr::from(name), export_entry.is_type)).or_default();
            entry.spans.push(span);
            entry.has_specifier_or_star |= is_named_export_specifier(ctx, export_entry);
        }

        for star_export in &module_record.star_export_entries {
            if star_export.is_type {
                continue;
            }
            let Some(module_request) = &star_export.module_request else {
                continue;
            };
            let Some(remote_module_record) = module_record.get_loaded_module(module_request.name())
            else {
                continue;
            };

            let mut names = FxHashSet::default();
            let mut visited = FxHashSet::default();
            walk_exported_recursive(&remote_module_record, &mut names, &mut visited);

            if names.is_empty() {
                ctx.diagnostic(no_named_export(module_request.name(), module_request.span));
            }

            for name in names {
                let entry = export_names.entry((name, false)).or_default();
                entry.spans.push(star_export.span);
                entry.has_specifier_or_star = true;
            }
        }

        for ((name, _), entry) in export_names {
            if entry.spans.len() <= 1 || !entry.has_specifier_or_star {
                continue;
            }

            let labels = entry.spans.into_iter().map(LabeledSpan::underline).collect::<Vec<_>>();
            ctx.diagnostic(
                OxcDiagnostic::warn(format!("Multiple exports of name '{name}'."))
                    .with_help(
                        "Rename or remove the duplicate export so each name is exported only once.",
                    )
                    .with_labels(labels),
            );
        }
    }
}

#[derive(Default)]
struct ExportNameSpans {
    spans: SmallVec<[Span; 1]>,
    has_specifier_or_star: bool,
}

fn export_name(export_entry: &ExportEntry) -> Option<(&str, Span)> {
    match &export_entry.export_name {
        ExportExportName::Name(name) => Some((name.name(), name.span)),
        ExportExportName::Default(span) => Some(("default", *span)),
        ExportExportName::Null => None,
    }
}

fn is_named_export_specifier(ctx: &LintContext<'_>, export_entry: &ExportEntry) -> bool {
    // Resolved indirect exports use the import statement span, which can appear after the export.
    if export_entry.statement_span.start > export_entry.span.start {
        return true;
    }

    ctx.find_next_token_within(export_entry.statement_span.start, export_entry.span.start, "{")
        .is_some()
}

fn walk_exported_recursive(
    module_record: &ModuleRecord,
    result: &mut FxHashSet<CompactStr>,
    visited: &mut FxHashSet<PathBuf>,
) {
    let path = &module_record.resolved_absolute_path;
    if path.components().any(|c| match c {
        std::path::Component::Normal(p) => p == std::ffi::OsStr::new("node_modules"),
        _ => false,
    }) {
        return;
    }
    if !visited.insert(path.clone()) {
        return;
    }
    for name in module_record.exported_bindings.keys() {
        if name != "default" {
            result.insert(name.clone());
        }
    }
    for export_entry in &module_record.star_export_entries {
        let Some(module_request) = &export_entry.module_request else {
            continue;
        };
        let Some(remote_module_record) = module_record.get_loaded_module(module_request.name())
        else {
            continue;
        };
        walk_exported_recursive(&remote_module_record, result, visited);
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    {
        let pass = vec![
            (r#"import "./malformed.js""#),
            (r#"var foo = "foo"; export default foo;"#),
            (r#"export var foo = "foo"; export var bar = "bar";"#),
            (r#"export var foo = "foo", bar = "bar";"#),
            ("export var { foo, bar } = object;"),
            ("export var [ foo, bar ] = array;"),
            ("let foo; export { foo, foo as bar }"),
            (r#"let bar; export { bar }; export * from "./export-all""#),
            (r#"export * from "./export-all""#),
            (r#"export * from "./does-not-exist""#),
            (r#"export default foo; export * from "./bar""#),
            // SYNTAX_CASES doesn't need to be tested
            ("
                import * as A from './named-export-collision/a';
                import * as B from './named-export-collision/b';
                export { A, B };
            "),
            ("
                export * as A from './named-export-collision/a';
                export * as B from './named-export-collision/b';
            "),
            ("
                export * from './named-export-collision/a';
                export * from './sibling-with-names';
            "),
            "export * from './export-star-2/middle'; export * from './export-star-2/upstream';",
            "export type foo = string; export * from './sibling-with-names';",
            ("
                export default function foo(param: string): boolean;
                export default function foo(param: string, param1: number): boolean;
                export default function foo(param: string, param1?: number): boolean {
                    return param && param1;
                }
            // "),
            // Typescript
            ("
                export const Foo = 1;
                export type Foo = number;
            "),
            ("
                export const Foo = 1;
                export interface Foo {}
            "),
            ("
                export function fff(a: string);
                export function fff(a: number);
            "),
            ("
                export function fff(a: string);
                export function fff(a: number);
                export function fff(a: string|number) {};
            "),
            ("
                export const Bar = 1;
                export namespace Foo {
                export const Bar = 1;
                }
            "),
            ("
                export type Bar = string;
                export namespace Foo {
                export type Bar = string;
                }
            "),
            ("
                export const Bar = 1;
                export type Bar = string;
                export namespace Foo {
                export const Bar = 1;
                export type Bar = string;
                }
            "),
            ("
                export namespace Foo {
                export const Foo = 1;
                export namespace Bar {
                    export const Foo = 2;
                }
                export namespace Baz {
                    export const Foo = 3;
                }
                }
            "),
            ("
                export class Foo { }
                export namespace Foo { }
                export namespace Foo {
                export class Bar {}
                }
            "),
            ("
                export function Foo();
                export namespace Foo { }
            "),
            ("
                export function Foo(a: string);
                export namespace Foo { }
            "),
            ("
                export function Foo(a: string);
                export function Foo(a: number);
                export namespace Foo { }
            "),
            ("
                export enum Foo { }
                export namespace Foo { }
            "),
            (r#"export * from "./file1.ts""#),
            ("
                export * as A from './named-export-collision/a';
                export * as B from './named-export-collision/b';
            "),
            (r#"
                declare module "a" {
                    const Foo = 1;
                    export {Foo as default};
                }
                declare module "b" {
                const Bar = 2;
                export {Bar as default};
                }
            "#),
            (r#"
                declare module "a" {
                    const Foo = 1;
                    export {Foo as default};
                }
                const Bar = 2;
                export {Bar as default};
            "#),
            "export type * from './export-props.js'",
            "export const foo = 1;\nimport { foo } from 'mod';",
        ];
        let fail = vec![
            (r#"let foo; export { foo }; export * from "./export-all""#),
            "export * from './named-export-collision/a';\nexport * from './named-export-collision/b';",
            "export * from './sibling-with-names';\nexport * from './export-all';",
            "export const foo = 1;\nexport { foo };\nexport * from './export-all';",
            // (r#"export * from "./malformed.js""#),
            (r#"export * from "./default-export""#),
            (r#"export * from "./named-default-export""#),
            (r#"let foo; export { foo as "foo" }; export * from "./export-all""#),
            ("
                export type Foo = string;
                export type Foo = number;
            "),
            ("
                export const a = 1
                export namespace Foo {
                export const a = 2;
                export const a = 3;
                }
            "),
            // ("
            //     declare module 'foo' {
            //         const Foo = 1;
            //         export default Foo;
            //         export default Foo;
            //     }
            // "),
            ("
                export namespace Foo {
                    export namespace Bar {
                        export const Foo = 1;
                            export const Foo = 2;
                    }
                    export namespace Baz {
                        export const Bar = 3;
                        export const Bar = 4;
                    }
                }
            "),
            ("
                export class Foo { }
                export class Foo { }
                export namespace Foo { }
            "),
            // ("
            //     export enum Foo { }
            //     export enum Foo { }
            //     export namespace Foo { }
            // "),
            ("
                export enum Foo { }
                export class Foo { }
                export namespace Foo { }
            "),
            ("
                export const Foo = 'bar';
                export class Foo { }
                export namespace Foo { }
            "),
            // ("
            //     export function Foo();
            //     export class Foo { }
            //     export namespace Foo { }
            // "),
            // ("
            //     export const Foo = 'bar';
            //     export function Foo();
            //     export namespace Foo { }
            // "),
            // ("
            //     export const Foo = 'bar';
            //     export namespace Foo { }
            // "),
            ("export const foo = function () {};\nfunction bar() {}\nexport { bar as foo };"),
            ("export const foo = 1;\nexport /* comment */ { foo };"),
            ("export const value = 1;\nexport { value };"),
        ];

        Tester::new(Export::NAME, Export::PLUGIN, pass, fail)
            .with_import_plugin(true)
            .change_rule_path("index.ts")
            .test_and_snapshot();
    }

    {
        let pass = vec!["export * from './module'"];
        let fail = vec![
            ("
                const Bar = 2;
                export {Bar as default};
                const Baz = 3;
                export {Baz as default};
            "),
        ];
        Tester::new(Export::NAME, Export::PLUGIN, pass, fail)
            .with_import_plugin(true)
            .change_rule_path("export-star-4/index.js")
            .test();
    }

    {
        let pass = vec![
            r#"export * from "./extension-alias-js-ts.js""#,
            r#"export * from "./extension-alias-js-tsx.js""#,
            r#"export * from "./extension-alias-jsx-tsx.jsx""#,
            r#"export * from "./extension-alias-mjs.mjs""#,
            r#"export * from "./extension-alias-cjs.cjs""#,
        ];

        Tester::new(Export::NAME, Export::PLUGIN, pass, vec![])
            .with_import_plugin(true)
            .change_rule_path("extension-alias/index.ts")
            .test();
    }
}
