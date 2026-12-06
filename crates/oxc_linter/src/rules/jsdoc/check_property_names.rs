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

/// Collect property names with more than one occurrence, consuming `seen`.
fn collect_duplicates<'name>(
    seen: &mut FxHashMap<&'name str, FxHashSet<Span>>,
    duplicates: &mut Vec<(&'name str, FxHashSet<Span>)>,
) {
    for (type_name, spans) in seen.drain() {
        if 1 < spans.len() {
            duplicates.push((type_name, spans));
        }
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
            // When a block documents more than one `@typedef`, each typedef
            // owns a separate set of properties, so names are only compared
            // within the tags of a single typedef. Otherwise the whole block is
            // one group.
            // <https://github.com/gajus/eslint-plugin-jsdoc/pull/1620>
            let has_multiple_typedefs = jsdoc
                .tags()
                .iter()
                .filter(|tag| tag.kind.parsed() == resolved_typedef_tag_name)
                .nth(1)
                .is_some();

            // Property names of the whole block, used to check that
            // `@property` paths have a defined root.
            let mut seen: FxHashMap<&str, FxHashSet<Span>> = FxHashMap::default();
            // Property names of the current group, used to check duplicates.
            let mut group: FxHashMap<&str, FxHashSet<Span>> = FxHashMap::default();
            let mut duplicates: Vec<(&str, FxHashSet<Span>)> = Vec::new();
            let mut in_typedef = false;

            for tag in jsdoc.tags() {
                let kind = tag.kind.parsed();

                if has_multiple_typedefs && kind == resolved_typedef_tag_name {
                    // A new `@typedef` starts a fresh set of properties.
                    collect_duplicates(&mut group, &mut duplicates);
                    in_typedef = true;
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

                    if !seen.contains_key(&parent_name) {
                        ctx.diagnostic(no_root(name_part.span, type_name));
                    }
                }

                // Check duplicated(report later)
                seen.entry(type_name).or_default().insert(name_part.span);
                if in_typedef {
                    group.entry(type_name).or_default().insert(name_part.span);
                }
            }

            if has_multiple_typedefs {
                collect_duplicates(&mut group, &mut duplicates);
            } else {
                collect_duplicates(&mut seen, &mut duplicates);
            }
            for (type_name, spans) in duplicates {
                let labels = spans
                    .iter()
                    .map(|span| LabeledSpan::at(span.start..span.end, "Duplicated property"))
                    .collect::<Vec<_>>();
                ctx.diagnostic(
                    OxcDiagnostic::warn("Duplicate @property found.")
                        .with_help(format!(
                            "@property `{type_name}` is duplicated on the same block."
                        ))
                        .with_labels(labels),
                );
            }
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
        // Property names are only compared within the tags of a single `@typedef`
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
        // A duplicate within a single `@typedef` is still reported when the
        // block documents multiple typedefs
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
    ];

    Tester::new(CheckPropertyNames::NAME, CheckPropertyNames::PLUGIN, pass, fail)
        .test_and_snapshot();
}
