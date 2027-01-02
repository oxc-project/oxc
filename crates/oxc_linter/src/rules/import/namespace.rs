use std::{fmt::Debug, sync::Arc};

use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{
    AstKind,
    ast::{BindingPattern, ObjectPattern},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::AstNode;
use oxc_span::{GetSpan, Span};

use crate::{
    context::LintContext,
    module_record::{ExportExportName, ExportImportName, ImportImportName, ModuleRecord},
    rule::{DefaultRuleConfig, Rule},
};

fn no_export(span: Span, specifier_name: impl Debug, namespace_name: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!(
        "{specifier_name:?} not found in imported namespace {namespace_name:?}."
    ))
    .with_label(span)
}

fn no_export_in_deeply_imported_namespace(
    span: Span,
    specifier_name: impl Debug,
    namespace_name: &str,
) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!(
        "{specifier_name:?} not found in deeply imported namespace {namespace_name:?}."
    ))
    .with_label(span)
}

fn computed_reference(span: Span, namespace_name: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!(
        "Unable to validate computed reference to imported namespace {namespace_name:?}."
    ))
    .with_help("Use a static property access (e.g. `namespace.name`) instead of a computed one.")
    .with_label(span)
}

fn assignment(span: Span, namespace_name: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Assignment to member of namespace {namespace_name:?}.'"))
        .with_help("Imported namespace members are read-only. Assign to a local variable instead.")
        .with_label(span)
}

// <https://github.com/import-js/eslint-plugin-import/blob/v2.29.1/docs/rules/namespace.md>
#[derive(Debug, Default, Clone, JsonSchema, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct Namespace {
    /// Whether to allow computed references to an imported namespace.
    allow_computed: bool,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Enforces names exist at the time they are dereferenced, when imported as
    /// a full namespace (i.e. `import * as foo from './foo'; foo.bar();` will
    /// report if bar is not exported by `./foo.`).  Will report at the import
    /// declaration if there are no exported names found.  Also, will report for
    /// computed references (i.e. `foo["bar"]()`).  Reports on assignment to a
    /// member of an imported namespace.
    ///
    /// ### Why is this bad?
    ///
    /// Dereferencing a name that does not exist can lead to runtime errors and
    /// unexpected behavior in your code. It makes the code less reliable and
    /// harder to maintain, as it may not be clear which names are valid. This
    /// rule helps ensure that all referenced names are defined, improving
    /// the clarity and robustness of your code.
    ///
    /// ### Examples
    ///
    /// Given
    /// ```javascript
    /// // ./foo.js
    /// export const bar = "I'm bar";
    /// ```
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// // ./qux.js
    /// import * as foo from './foo';
    /// foo.notExported(); // Error: notExported is not exported
    ///
    /// // Assignment to a member of an imported namespace
    /// foo.bar = "new value"; // Error: bar cannot be reassigned
    ///
    /// // Computed reference to a non-existent export
    /// const method = "notExported";
    /// foo[method](); // Error: notExported does not exist
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// // ./baz.js
    /// import * as foo from './foo';
    /// console.log(foo.bar); // Valid: bar is exported
    ///
    /// // Computed reference
    /// const method = "bar";
    /// foo[method](); // Valid: method refers to an exported function
    /// ```
    Namespace,
    import,
    correctness,
    recommended,
    config = Namespace,
    version = "0.2.11",
    short_description =
        "Ensure imported namespaces contain dereferenced properties as they are dereferenced.",
);

impl Rule for Namespace {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run_once(&self, ctx: &LintContext<'_>) {
        let module_record = ctx.module_record();

        if !module_record.has_module_syntax {
            return;
        }

        for entry in &module_record.import_entries {
            let (source, module) = match &entry.import_name {
                ImportImportName::NamespaceObject => {
                    let source = entry.module_request.name();
                    let Some(module) = module_record.get_loaded_module(source) else {
                        continue;
                    };
                    (source.to_string(), module)
                }
                ImportImportName::Name(name) => {
                    let Some(loaded_module) =
                        module_record.get_loaded_module(entry.module_request.name())
                    else {
                        continue;
                    };
                    let Some(source) = get_module_request_name(name.name(), &loaded_module) else {
                        continue;
                    };
                    let Some(loaded_module_for_source) =
                        loaded_module.get_loaded_module(source.as_str())
                    else {
                        continue;
                    };
                    (source, loaded_module_for_source)
                }
                ImportImportName::Default(_) => {
                    // TODO: Hard to confirm if it's a namespace object
                    continue;
                }
                ImportImportName::Source(_) => continue,
            };

            if !module.has_module_syntax {
                continue;
            }

            let Some(symbol_id) = ctx.scoping().get_root_binding(entry.local_name.name().into())
            else {
                continue;
            };

            ctx.scoping().get_resolved_references(symbol_id).for_each(|reference| {
                let parent = ctx.nodes().parent_node(reference.node_id());
                let name = entry.local_name.name();

                match parent.kind() {
                    member if member.is_member_expression_kind() => {
                        let parent_kind = ctx.nodes().parent_kind(parent.id());
                        let is_assignment = match parent_kind {
                            AstKind::AssignmentExpression(assign_expr) => {
                                assign_expr.left.span() == parent.span()
                            }
                            _ => false,
                        };
                        if is_assignment || matches!(parent_kind, AstKind::IdentifierReference(_)) {
                            ctx.diagnostic(assignment(member.span(), name));
                        }

                        if !self.allow_computed
                            && matches!(member, AstKind::ComputedMemberExpression(_))
                        {
                            return ctx.diagnostic(computed_reference(member.span(), name));
                        }

                        check_deep_namespace_for_node(
                            parent,
                            &source,
                            vec![entry.local_name.name().to_string()].as_slice(),
                            &module,
                            ctx,
                        );
                    }
                    AstKind::JSXMemberExpression(expr) => {
                        check_binding_exported(
                            &expr.property.name,
                            || no_export(expr.property.span, expr.property.name.as_str(), &source),
                            &module,
                            ctx,
                        );
                    }
                    AstKind::VariableDeclarator(decl) => {
                        let BindingPattern::ObjectPattern(pattern) = &decl.id else {
                            return;
                        };

                        check_deep_namespace_for_object_pattern(
                            pattern,
                            &source,
                            &[entry.local_name.name().to_string()],
                            &module,
                            ctx,
                        );
                    }
                    _ => {}
                }
            });
        }
    }
}

/// If the name is a namespace object in imported module, return the module request name.
///
/// For example
/// ```ts
/// // ./a.js
/// import { b } from './b';
///
/// // ./b.js
/// export * as b from './c';
/// ```
/// b is a namespace in b.js so the return value is Some("./c")
///
fn get_module_request_name(name: &str, module_record: &ModuleRecord) -> Option<String> {
    if let Some(entry) =
        module_record.indirect_export_entries.iter().find(|e| match &e.import_name {
            ExportImportName::All => {
                if let ExportExportName::Name(name_span) = &e.export_name {
                    return name_span.name() == name;
                }

                false
            }
            ExportImportName::Name(name_span) => {
                name_span.name() == name
                    && module_record.import_entries.iter().any(|entry| {
                        entry.local_name.name() == name && entry.import_name.is_namespace_object()
                    })
            }
            _ => false,
        })
    {
        return entry.module_request.as_ref().map(|name| name.name().to_string());
    }

    module_record
        .import_entries
        .iter()
        .find(|entry| entry.local_name.name() == name && entry.import_name.is_namespace_object())
        .map(|entry| entry.module_request.name().to_string())
}

fn check_deep_namespace_for_node(
    node: &AstNode,
    source: &str,
    namespaces: &[String],
    module: &Arc<ModuleRecord>,
    ctx: &LintContext<'_>,
) -> Option<()> {
    let (span, name) = match node.kind() {
        AstKind::StaticMemberExpression(mem_expr) => mem_expr.static_property_info(),
        AstKind::ComputedMemberExpression(computed_expr) => computed_expr.static_property_info()?,
        _ => return None,
    };

    let Some(name) = name.as_str() else {
        // A module export name cannot contain a lone surrogate, so this key is never exported.
        ctx.diagnostic(if namespaces.len() > 1 {
            no_export_in_deeply_imported_namespace(span, name, &namespaces.join("."))
        } else {
            no_export(span, name, source)
        });
        return None;
    };
    if let Some(module_source) = get_module_request_name(name, module) {
        let parent_node = ctx.nodes().parent_node(node.id());
        let module_record = module.get_loaded_module(module_source.as_str())?;
        let mut namespaces = namespaces.to_owned();
        namespaces.push(name.into());
        check_deep_namespace_for_node(parent_node, source, &namespaces, &module_record, ctx);
    } else {
        check_binding_exported(
            name,
            || {
                if namespaces.len() > 1 {
                    no_export_in_deeply_imported_namespace(span, name, &namespaces.join("."))
                } else {
                    no_export(span, name, source)
                }
            },
            module,
            ctx,
        );
    }

    None
}

fn check_deep_namespace_for_object_pattern(
    pattern: &ObjectPattern,
    source: &str,
    namespaces: &[String],
    module: &Arc<ModuleRecord>,
    ctx: &LintContext<'_>,
) {
    for property in &pattern.properties {
        let Some(key_name) = property.key.name() else {
            continue;
        };
        let missing_export = |name: &dyn Debug| {
            if namespaces.len() > 1 {
                no_export_in_deeply_imported_namespace(
                    property.key.span(),
                    name,
                    &namespaces.join("."),
                )
            } else {
                no_export(property.key.span(), name, source)
            }
        };
        let Some(name) = key_name.as_str() else {
            // An export name can't contain a lone surrogate, so the namespace has no such member.
            ctx.diagnostic(missing_export(&key_name));
            continue;
        };

        if let BindingPattern::ObjectPattern(pattern) = &property.value
            && let Some(module_source) = get_module_request_name(name, module)
        {
            let Some(next_module) = module.get_loaded_module(module_source.as_str()) else {
                continue;
            };

            let mut next_namespaces = namespaces.to_owned();
            next_namespaces.push(name.to_string());

            check_deep_namespace_for_object_pattern(
                pattern,
                source,
                next_namespaces.as_slice(),
                &next_module,
                ctx,
            );
            continue;
        }

        check_binding_exported(name, || missing_export(&name), module, ctx);
    }
}

fn check_binding_exported(
    name: &str,
    get_diagnostic: impl FnOnce() -> OxcDiagnostic,
    module: &ModuleRecord,
    ctx: &LintContext<'_>,
) {
    if module.exported_bindings.contains_key(name)
        || (name == "default" && module.export_default.is_some())
        || module
            .exported_bindings_from_star_export()
            .iter()
            .any(|(_, value)| value.iter().any(|s| s.as_str() == name))
    {
        return;
    }
    ctx.diagnostic(get_diagnostic());
}

#[test]
fn test() {
    use serde_json::json;

    use crate::tester::Tester;

    let pass = vec![
        (r#"import "./malformed.js""#, None),
        (r"import * as foo from './empty-folder';", None),
        (
            r"import * as pkg from 'reexporting-package'; console.log(pkg.upper, pkg.math.trig.sin);",
            None,
        ),
        (
            r"import { colors, math } from 'reexporting-package'; console.log(colors.red, math.trig.cos);",
            None,
        ),
        (r#"import * as names from "./named-exports"; console.log((names.b).c);"#, None),
        (r#"import * as names from "./named-exports"; console.log(names.a);"#, None),
        (r#"import * as names from "./re-export-names"; console.log(names.foo);"#, None),
        (r"import * as elements from './jsx';", None),
        (
            r#"import * as foo from "./jsx/re-export.js";
        console.log(foo.jsxFoo);"#,
            None,
        ),
        (
            r#"import * as foo from "./jsx/bar/index.js";
        console.log(foo.Baz1);
        console.log(foo.Baz2);
        console.log(foo.Qux1);
        console.log(foo.Qux2);"#,
            None,
        ),
        (r"import * as foo from './common';", None),
        (r#"import * as names from "./named-exports"; const { a } = names"#, None),
        (r#"import * as names from "./named-exports"; const { d: c } = names"#, None),
        (
            r#"import * as names from "./named-exports";
        const { c } = foo,
        { length } = "names",
        alt = names;"#,
            None,
        ),
        (
            r#"import * as names from "./named-exports"; const { ExportedClass: { length } } = names"#,
            None,
        ),
        (
            r#"import * as names from "./named-exports"; function b(names) { const { c } = names }"#,
            None,
        ),
        (
            r#"import * as names from "./named-exports"; function b() { let names = null; const { c } = names }"#,
            None,
        ),
        (
            r#"import * as names from "./named-exports"; const x = function names() { const { c } = names }"#,
            None,
        ),
        (r#"export * as names from "./named-exports""#, None),
        // r#"export * as names from "./does-not-exist""#,
        // r#"import * as Endpoints from "./issue-195/Endpoints"; console.log(Endpoints.Users)"#,
        (
            r#"function x() { console.log((names.b).c); } import * as names from "./named-exports";"#,
            None,
        ),
        (r"import * as names from './default-export';", None),
        (r"import * as names from './default-export'; console.log(names.default)", None),
        (r#"export * as names from "./default-export""#, None),
        // r#"export defport, * as names from "./default-export""#,
        (
            r"import * as names from './named-exports'; console.log(names['a']);",
            Some(json!([{ "allowComputed": true }])),
        ),
        (r"import * as names from './named-exports'; const {a, b, ...rest} = names;", None),
        (r"import * as ns from './re-export-common'; const {foo} = ns;", None),
        (r#"import * as Names from "./named-exports"; const Foo = <Names.a/>"#, None),
        // r#"import * as foo from "./typescript-declare-nested"
        // foo.bar.MyFunction()"#,
        // r#"import { foobar } from "./typescript-declare-interface""#,
        // r#"export * from "typescript/lib/typescript.d""#,
        // r#"export = function name() {}"#,
        // r#"for (let { foo, bar } of baz) {}"#,
        // r#"for (let [ foo, bar ] of baz) {}"#,
        // r#"const { x, y } = bar"#,
        // r#"const { x, y, ...z } = bar"#,
        // r#"let x; export { x }"#,
        // r#"let x; export { x as y }"#,
        // r#"export const x = null"#,
        // r#"export var x = null"#,
        // r#"export let x = null"#,
        // r#"export default x"#,
        // r#"export default class x {}"#,
        // r#"import json from "./data.json""#,
        // r#"import foo from "./foobar.json";"#,
        // r#"import foo from "./foobar";"#,
        // r#"import { foo } from "./issue-370-commonjs-namespace/bar""#,
        // r#"export * from "./issue-370-commonjs-namespace/bar""#,
        // r#"import * as a from "./commonjs-namespace/a"; a.b"#,
        // r#"import { foo } from "./ignore.invalid.extension""#,
        // r#"import * as color from './color';
        // export const getBackgroundFromColor = (color) => color.bg;
        // export const getExampleColor = () => color.example"#,
        // r#"import * as middle from './middle';

        // console.log(middle.myName);"#,
        // r#"import * as names from './default-export-string';"#,
        // r#"import * as names from './default-export-string'; console.log(names.default)"#,
        // r#"import * as names from './default-export-namespace-string';"#,
        // r#"import * as names from './default-export-namespace-string'; console.log(names.default)"#,
        (r#"import { "b" as b } from "./deep/a"; console.log(b.c.d.e)"#, None),
        (r#"import { "b" as b } from "./deep/a"; var {c:{d:{e}}} = b"#, None),
        (r#"import * as a from "./deep/a"; console.log(a.b.c.d.e)"#, None),
        (r#"import { b } from "./deep/a"; console.log(b.c.d.e)"#, None),
        (r#"import * as a from "./deep/a"; console.log(a.b.c.d.e.f)"#, None),
        (r#"import * as a from "./deep/a"; var {b:{c:{d:{e}}}} = a"#, None),
        (r#"import { b } from "./deep/a"; var {c:{d:{e}}} = b"#, None),
        (r#"import * as a from "./unresolvable-namespace"; var {missing:{x}} = a"#, None),
        (r#"import * as a from "./deep-es7/a"; console.log(a.b.c.d.e)"#, None),
        (r#"import { b } from "./deep-es7/a"; console.log(b.c.d.e)"#, None),
        (r#"import * as a from "./deep-es7/a"; console.log(a.b.c.d.e.f)"#, None),
        (r#"import * as a from "./deep-es7/a"; var {b:{c:{d:{e}}}} = a"#, None),
        (r#"import { b } from "./deep-es7/a"; var {c:{d:{e}}} = b"#, None),
        (r"import { a } from './oxc/indirect-export'; console.log(a.nothing)", None),
        // Issue: <https://github.com/oxc-project/oxc/issues/7696>
        (r"import * as acorn from 'acorn'; acorn.parse()", None),
        // https://github.com/oxc-project/oxc/issues/10318
        (
            r#"import * as lib from "./typescript-export-enum"; export const bar = lib.Foo.BAR;"#,
            None,
        ),
    ];

    let fail = vec![
        (r"import * as names from './named-exports'; console.log(names.c)", None),
        (r"import * as pkg from 'reexporting-package'; console.log(pkg.lower);", None),
        (r"import * as pkg from 'reexporting-package'; console.log(pkg.math.trig.tan);", None),
        (r"import { math } from 'reexporting-package'; console.log(math.trig.tan);", None),
        // `colors` is not exported as a namespace, but the package imports one with the same name.
        (r"import { colors } from 'reexporting-package'; console.log(colors.blue);", None),
        (
            r"import * as names from './named-exports'; console.log(names['\uD800']);",
            Some(json!([{ "allowComputed": true }])),
        ),
        (r"import * as names from './named-exports'; console.log(names['a']);", None),
        (r"import * as foo from './bar'; foo.foo = 'y';", None),
        (r"import * as foo from './bar'; foo.x = 'y';", None),
        (r#"import * as names from "./named-exports"; const { c } = names"#, None),
        (r#"import * as names from "./named-exports"; function b() { const { c } = names }"#, None),
        (r#"import * as names from "./named-exports"; const { c: d } = names"#, None),
        (r#"import * as names from "./named-exports"; const { c: { d } } = names"#, None),
        (r#"import * as names from "./named-exports"; const { "\uD800": d } = names"#, None),
        // r#"import * as Endpoints from "./issue-195/Endpoints"; console.log(Endpoints.Foo)"#,
        // r#"import * as namespace from './malformed.js';"#,
        // TODO: Hard to confirm if it's a namespace object
        // r"import b from './deep/default'; console.log(b.e)",
        (r"console.log(names.c); import * as names from './named-exports';", None),
        (r"function x() { console.log(names.c) } import * as names from './named-exports';", None),
        (r#"import * as ree from "./re-export"; console.log(ree.default)"#, None),
        (r#"import * as Names from "./named-exports"; const Foo = <Names.e/>"#, None),
        (r#"import { "b" as b } from "./deep/a"; console.log(b.e)"#, None),
        (r#"import { "b" as b } from "./deep/a"; console.log(b.c.e)"#, None),
        (r#"import * as a from "./deep/a"; console.log(a.b.e)"#, None),
        (r#"import { b } from "./deep/a"; console.log(b.e)"#, None),
        (r#"import * as a from "./deep/a"; console.log(a.b.c.e)"#, None),
        (r#"import { b } from "./deep/a"; console.log(b.c.e)"#, None),
        (r#"import * as a from "./deep-es7/a"; console.log(a.b.e)"#, None),
        (r#"import { b } from "./deep-es7/a"; console.log(b.e)"#, None),
        (r#"import * as a from "./deep-es7/a"; console.log(a.b.c.e)"#, None),
        (r#"import { b } from "./deep-es7/a"; console.log(b.c.e)"#, None),
        (r#"import * as a from "./deep-es7/a"; var {b:{ e }} = a"#, None),
        (r#"import * as a from "./deep-es7/a"; var {b:{c:{ e }, e: { c }}} = a"#, None),
        // Issue: <https://github.com/oxc-project/oxc/issues/24073>
        (r#"import { lib } from "./issue-24073/module"; console.log(lib["~unstable"]);"#, None),
        (
            concat!(
                r#"import { otherExport } from "./issue-24073/module"; console.log(otherExport);"#,
                "\n",
                r#"import { lib } from "./issue-24073/module"; console.log(lib["~unstable"]);"#,
            ),
            None,
        ),
    ];

    Tester::new(Namespace::NAME, Namespace::PLUGIN, pass, fail)
        .change_rule_path("index.js")
        .with_import_plugin(true)
        .test_and_snapshot();
}
