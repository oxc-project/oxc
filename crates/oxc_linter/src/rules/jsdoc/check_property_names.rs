use rustc_hash::{FxHashMap, FxHashSet};

use oxc_diagnostics::{LabeledSpan, OxcDiagnostic};
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;

use crate::{
    context::LintContext,
    rule::Rule,
    utils::{should_ignore_as_internal, should_ignore_as_private},
};

fn no_root(span: Span, x1: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn("No root defined for `@property` path.")
        .with_help(format!("`@property` path declaration `{x1}` appears before any real property."))
        .with_label(span)
}

fn report_duplicates(ctx: &LintContext, property_spans: &mut FxHashMap<&str, (Span, Vec<Span>)>) {
    for (type_name, (first_span, extra_spans)) in property_spans.drain() {
        if extra_spans.is_empty() {
            continue;
        }
        let labels = std::iter::once(first_span)
            .chain(extra_spans)
            .map(|span| LabeledSpan::at(span.start..span.end, "Duplicated property"))
            .collect::<Vec<_>>();
        ctx.diagnostic(
            OxcDiagnostic::warn("Duplicate @property found.")
                .with_help(format!("@property `{type_name}` is duplicated on the same block."))
                .with_labels(labels),
        );
    }
}

#[derive(Debug, Default, Clone)]
pub struct CheckPropertyNames;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Ensures that property names in JSDoc are not duplicated on the same block and that nested properties have defined roots.
    ///
    /// ### Why is this bad?
    ///
    /// `@property` tags with the same name can be confusing and may indicate a mistake.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// /**
    ///  * @typedef {object} state
    ///  * @property {number} foo
    ///  * @property {string} foo
    ///  */
    ///
    /// /**
    ///  * @typedef {object} state
    ///  * @property {number} foo.bar
    ///  */
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// /**
    ///  * @typedef {object} state
    ///  * @property {number} foo
    ///  */
    ///
    /// /**
    ///  * @typedef {object} state
    ///  * @property {object} foo
    ///  * @property {number} foo.bar
    ///  */
    /// ```
    CheckPropertyNames,
    jsdoc,
    correctness,
    recommended,
    pending,
    version = "0.2.18",
    short_description = "Ensures that property names in JSDoc are not duplicated on the same block and that nested properties have defined roots.",
);

impl Rule for CheckPropertyNames {
    fn run_once(&self, ctx: &LintContext) {
        let settings = &ctx.settings().jsdoc;
        let resolved_property_tag_name = settings.resolve_tag_name("property");
        let resolved_typedef_tag_name = settings.resolve_tag_name("typedef");

        for jsdoc in ctx
            .jsdoc()
            .iter_all()
            .filter(|jsdoc| !should_ignore_as_internal(jsdoc, settings))
            .filter(|jsdoc| !should_ignore_as_private(jsdoc, settings))
        {
            let has_multiple_typedefs = jsdoc
                .tags()
                .iter()
                .filter(|tag| tag.kind.parsed() == resolved_typedef_tag_name)
                .nth(1)
                .is_some();

            let mut seen_roots: FxHashSet<&str> = FxHashSet::default();
            let mut group_spans: FxHashMap<&str, (Span, Vec<Span>)> = FxHashMap::default();
            let mut in_group = !has_multiple_typedefs;

            for tag in jsdoc.tags() {
                let kind = tag.kind.parsed();

                if has_multiple_typedefs && kind == resolved_typedef_tag_name {
                    report_duplicates(ctx, &mut group_spans);
                    in_group = true;
                    continue;
                }

                if kind != resolved_property_tag_name {
                    continue;
                }
                let (_, Some(name_part), _) = tag.type_name_comment() else {
                    continue;
                };

                let type_name = name_part.parsed();

                // Check property path has a root
                if let Some(dot_idx) = type_name.rfind('.') {
                    // `foo[].bar` -> `foo[]` -> `foo`
                    let parent_name = type_name[..dot_idx].trim_end_matches("[]");
                    let has_root = if has_multiple_typedefs {
                        seen_roots.contains(parent_name)
                    } else {
                        group_spans.contains_key(parent_name)
                    };

                    if !has_root {
                        ctx.diagnostic(no_root(name_part.span, type_name));
                    }
                }

                if has_multiple_typedefs {
                    seen_roots.insert(type_name);
                }
                if in_group {
                    group_spans
                        .entry(type_name)
                        .and_modify(|(_, extra_spans)| extra_spans.push(name_part.span))
                        .or_insert_with(|| (name_part.span, Vec::new()));
                }
            }

            report_duplicates(ctx, &mut group_spans);
        }
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        (
            "
			          /**
			           *
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {SomeType} SomeTypedef
			           * @property foo
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {SomeType} SomeTypedef
			           * @prop foo
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {SomeType} SomeTypedef
			           * @property foo
			           * @property bar
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {SomeType} SomeTypedef
			           * @property foo
			           * @property foo.foo
			           * @property bar
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * Assign the project to a list of employees.
			           * @typedef {SomeType} SomeTypedef
			           * @property {object[]} employees - The employees who are responsible for the project.
			           * @property {string} employees[].name - The name of an employee.
			           * @property {string} employees[].department - The employee's department.
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {SomeType} SomeTypedef
			           * @property {Error} error Exit code
			           * @property {number} [code = 1] Exit code
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @namespace {SomeType} SomeNamespace
			           * @property {Error} error Exit code
			           * @property {number} [code = 1] Exit code
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @class
			           * @property {Error} error Exit code
			           * @property {number} [code = 1] Exit code
			           */
			          function quux (code = 1) {
			            this.error = new Error('oops');
			            this.code = code;
			          }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {SomeType} SomeTypedef
			           * @property foo
			           * @property foo.bar
			           * @property foo.baz
			           * @property bar
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {SomeType} SomeTypedef
			           * @property foo
			           * @property foo.bar
			           * @property foo.bar.baz
			           * @property foo.bar.baz.qux
			           * @property bar
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {SomeType} SomeTypedef
			           * @property {object[]} foo
			           * @property {object[]} foo[].bar
			           * @property {number} foo[].bar[].baz
			           * @property bar
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {object} Foo
			           * @property {string} type
			           *
			           * @typedef {object} Bar
			           * @property {number} type
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {object} foo
			           * @property {string} type
			           *
			           * @typedef {object} bar
			           * @property {number} anotherType
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @type {object} Foo
			           * @property {string} type
			           *
			           * @type {object} Bar
			           * @property {number} type
			           */
			      ",
            None,
            Some(serde_json::json!({
              "settings": { "jsdoc": {
                "tagNamePreference": {
                  "typedef": "type",
                },
              } },
            })),
        ),
    ];

    let fail = vec![
        (
            "
			          /**
			           * @typedef {SomeType} SomeTypedef
			           * @property Foo.Bar
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {SomeType} SomeTypedef
			           * @property foo
			           * @property Foo.Bar
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * Assign the project to a list of employees.
			           * @typedef {SomeType} SomeTypedef
			           * @property {string} employees[].name - The name of an employee.
			           * @property {string} employees[].department - The employee's department.
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {SomeType} SomeTypedef
			           * @property foo
			           * @property foo
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {SomeType} SomeTypedef
			           * @property cfg
			           * @property cfg.foo
			           * @property cfg.foo
			           */
			          function quux ({foo, bar}) {

			          }
			      ",
            None,
            None,
        ),
        (
            "
			      class Test {
			          /**
			           * @typedef {SomeType} SomeTypedef
			           * @property cfg
			           * @property cfg.foo
			           * @property cfg.foo
			           * @property cfg.foo
			           */
			          quux ({foo, bar}) {

			          }
			      }
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {SomeType} SomeTypedef
			           * @property cfg
			           * @property cfg.foo
			           * @property [cfg.foo]
			           * @property baz
			           */
			          function quux ({foo, bar}, baz) {

			          }
			      ",
            None,
            None,
        ),
        (
            r#"
			          /**
			           * @typedef {SomeType} SomeTypedef
			           * @property cfg
			           * @property cfg.foo
			           * @property [cfg.foo="with a default"]
			           * @property baz
			           */
			          function quux ({foo, bar}, baz) {

			          }
			      "#,
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {SomeType} SomeTypedef
			           * @property foo
			           * @property foo.bar
			           * @property foo.bar.baz.qux
			           * @property bar
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {SomeType} SomeTypedef
			           * @property {object[]} foo
			           * @property {number} foo[].bar[].baz
			           * @property bar
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {SomeType} SomeTypedef
			           * @prop foo
			           * @prop foo
			           */
			      ",
            None,
            Some(serde_json::json!({
              "settings": { "jsdoc": {
                "tagNamePreference": {
                  "property": "prop",
                },
              } },
            })),
        ),
        (
            "
			          /**
			           * @typedef {object} Foo
			           * @property {string} type
			           *
			           * @typedef {object} Bar
			           * @property {number} type
			           * @property {boolean} type
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {object} foo
			           * @property {string} type
			           *
			           * @typedef {object} bar
			           * @property {object} abc
			           * @property {number} abc.def
			           * @property {number} abc.def
			           */
			      ",
            None,
            None,
        ),
        (
            "
			          /**
			           * @typedef {object} foo
			           * @property {string} type
			           * @property {string} type
			           *
			           * @typedef {object} bar
			           * @property {object} abc
			           */
			      ",
            None,
            None,
        ),
    ];

    Tester::new(CheckPropertyNames::NAME, CheckPropertyNames::PLUGIN, pass, fail)
        .test_and_snapshot();
}
