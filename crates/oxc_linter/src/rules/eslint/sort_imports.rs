use std::{
    borrow::Cow,
    fmt::{Display, Write},
};

use cow_utils::CowUtils;
use itertools::Itertools;
use rustc_hash::FxHashSet;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use oxc_ast::ast::{ImportDeclaration, ImportDeclarationSpecifier, Statement};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;
use oxc_str::Ident;

use crate::{
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
};

fn unexpected_syntax_order_diagnostic(
    curr_kind: &ImportKind,
    prev_kind: &ImportKind,
    span: Span,
) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Expected '{curr_kind}' syntax before '{prev_kind}' syntax."))
        .with_label(span)
}

fn sort_imports_alphabetically_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Imports should be sorted alphabetically.").with_label(span)
}

fn sort_members_alphabetically_diagnostic(name: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!(
        "Member '{name}' of the import declaration should be sorted alphabetically."
    ))
    .with_label(span)
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct SortImports(Box<SortImportsOptions>);

#[derive(Debug, Default, Clone, JsonSchema, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct SortImportsOptions {
    /// When `true`, the rule ignores case-sensitivity when sorting import names.
    ignore_case: bool,
    /// When `true`, the rule ignores the sorting of import declarations (the order of `import` statements).
    ignore_declaration_sort: bool,
    /// When `true`, the rule ignores the sorting of import members within a single import declaration.
    ignore_member_sort: bool,
    /// When `true`, the rule allows import groups separated by blank lines to be treated independently.
    allow_separated_groups: bool,
    /// Specifies the sort order of different import syntaxes.
    /// Must include all 4 kinds!
    member_syntax_sort_order: MemberSyntaxSortOrder,
}

impl std::ops::Deref for SortImports {
    type Target = SortImportsOptions;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// This rule checks all import declarations and verifies that all imports are first sorted
    /// by the used member syntax and then alphabetically by the first member or alias name.
    ///
    /// When declaring multiple imports, a sorted list of import declarations make it easier for developers to read
    /// the code and find necessary imports later.
    ///
    /// ### Why is this bad?
    ///
    /// Consistent import sorting can be useful for readability and maintainability of code.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// import { b, a, c } from 'foo.js'
    ///
    /// import d from 'foo.js';
    /// import e from 'bar.js';
    /// ```
    SortImports,
    eslint,
    style,
    conditional_fix,
    config = SortImportsOptions,
    version = "0.4.4",
    short_description = "Enforce sorted import declarations.",
);

impl Rule for SortImports {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run_once(&self, ctx: &LintContext) {
        let program = ctx.nodes().program();

        let mut previous: Option<&ImportDeclaration> = None;

        for statement in &program.body {
            let Statement::ImportDeclaration(current) = statement else {
                continue;
            };

            if !self.ignore_declaration_sort {
                // ```js
                // import b from 'foo.js'
                //
                // import a from 'foo.js'
                // ```
                // when visit line 3, line 2 will make `previous` to be `None`
                if self.allow_separated_groups
                    && previous.is_some_and(|previous| {
                        get_number_of_lines_between(previous.span, current.span, ctx) > 0
                    })
                {
                    previous = None;
                }

                if let Some(previous) = previous {
                    self.check_syntax_order_and_member_order(
                        previous,
                        ctx.row_context().read(current),
                        ctx,
                    );
                }

                previous = Some(ctx.row_context().read(current));
            }

            if !self.ignore_member_sort {
                self.check_member_sort_with_fix(ctx.row_context().read(current), ctx);
            }
        }
    }
}

impl SortImports {
    // Check between two import declarations.
    //
    // 1. syntax order
    // ```js
    // import a from 'foo.js' // single
    // import from 'foo.js' // none
    // ```
    //
    // 2. member order. If the syntax order is the same, check the member order.
    //
    // ```js
    // import { b } from 'foo.js'
    // import { c } from 'foo.js'
    // ```
    fn check_syntax_order_and_member_order(
        &self,
        previous: &ImportDeclaration,
        current: &ImportDeclaration,
        ctx: &LintContext,
    ) {
        let current_member_syntax_group_index =
            self.member_syntax_sort_order.get_group_index_by_import_decl(current);
        let previous_member_syntax_group_index =
            self.member_syntax_sort_order.get_group_index_by_import_decl(previous);

        let current_local_member_name = get_first_local_member_name(current);
        let previous_local_member_name = get_first_local_member_name(previous);

        // "memberSyntaxSortOrder": ["none", "all", "multiple", "single"]
        // ```js
        // import a from 'foo.js'
        // import from 'foo.js' // <-- incorrect, 'none' should come before 'single'
        // ```
        match current_member_syntax_group_index.cmp(&previous_member_syntax_group_index) {
            std::cmp::Ordering::Less => {
                let current_kind =
                    self.member_syntax_sort_order.get(current_member_syntax_group_index);
                let previous_kind =
                    self.member_syntax_sort_order.get(previous_member_syntax_group_index);
                if let Some((current_kind, previous_kind)) = current_kind.zip(previous_kind) {
                    ctx.diagnostic(unexpected_syntax_order_diagnostic(
                        current_kind,
                        previous_kind,
                        current.span,
                    ));
                }
            }
            std::cmp::Ordering::Equal => {
                // ```js
                // import { b } from 'foo.js'
                // import { a } from 'foo.js' // <-- incorrect, 'a' should come before 'b'
                // ```
                if let Some((current_name, previous_name)) =
                    current_local_member_name.zip(previous_local_member_name)
                    && if self.ignore_case {
                        current_name.as_str().cow_to_ascii_lowercase()
                            < previous_name.as_str().cow_to_ascii_lowercase()
                    } else {
                        current_name.as_str() < previous_name.as_str()
                    }
                {
                    ctx.diagnostic(sort_imports_alphabetically_diagnostic(current.span));
                }
            }
            std::cmp::Ordering::Greater => {}
        }
    }

    // Check member sort in a import declaration
    // ```js
    // import { b, a } from 'foo.js'
    // ```
    fn check_member_sort_with_fix(&self, current: &ImportDeclaration, ctx: &LintContext) {
        let Some(specifiers) = &current.specifiers else {
            return;
        };

        let specifiers: Vec<_> = specifiers
            .iter()
            .filter_map(|specifier| {
                if let ImportDeclarationSpecifier::ImportSpecifier(specifier) = specifier {
                    Some(specifier)
                } else {
                    None
                }
            })
            .collect();

        if specifiers.len() < 2 {
            return;
        }

        let unsorted = specifiers
            .windows(2)
            .find(|window| {
                let a = window[0].local.name.as_str();
                let b = window[1].local.name.as_str();

                if self.ignore_case {
                    a.cow_to_ascii_lowercase() > b.cow_to_ascii_lowercase()
                } else {
                    a > b
                }
            })
            .map(|window| (window[1].local.name.as_str(), window[1].span));

        let Some((unsorted_name, unsorted_span)) = unsorted else {
            return;
        };

        // ESLint check if there are comments in the ImportSpecifier list, and don't rearrange the specifiers.
        // We don't have a direct way to check if there are comments in the specifiers(may need lookahead/lookbehind source text).
        // ```js
        // // this is not fixable in ESLint
        // import { /* comment */ a, b, c, d } from 'foo.js'
        // ```
        // I use ImportStatement's span to check if there are comments between the specifiers.
        let is_fixable = !ctx.has_comments_between(current.span);

        if is_fixable {
            // Safe to index because we know that `specifiers` is at least 2 element long
            let specifiers_span = specifiers[0].span.merge(specifiers[specifiers.len() - 1].span);
            ctx.diagnostic_with_fix(
                sort_members_alphabetically_diagnostic(unsorted_name, unsorted_span),
                |fixer| {
                    // import { a, b,      c, d } from 'foo.js'
                    //            ^  ^^^^^^  ^
                    let mut paddings: Vec<&str> = specifiers
                        .windows(2)
                        .map(|window| {
                            let a = window[0].span;
                            let b = window[1].span;

                            let padding = Span::new(a.end, b.start);
                            ctx.source_range(padding)
                        })
                        .collect();

                    // add a empty string for zip with specifiers
                    paddings.push("");

                    // Compute each sort key once instead of once per comparison.
                    let specifiers = specifiers.iter().sorted_by_cached_key(|specifier| {
                        let name = ctx.row_context().read(specifier).local.name.as_str();
                        if self.ignore_case {
                            name.cow_to_ascii_lowercase()
                        } else {
                            Cow::Borrowed(name)
                        }
                    });

                    let sorted_text = specifiers.zip(paddings).fold(
                        String::new(),
                        |mut acc, (specifier, padding)| {
                            let _ = acc.write_str(
                                ctx.source_range(ctx.row_context().read(specifier).span),
                            );
                            let _ = acc.write_str(padding);
                            acc
                        },
                    );

                    fixer.replace(specifiers_span, sorted_text)
                },
            );
        } else {
            ctx.diagnostic(sort_members_alphabetically_diagnostic(unsorted_name, unsorted_span));
        }
    }
}

#[derive(Debug, Clone, JsonSchema, Serialize)]
#[schemars(transparent)]
struct MemberSyntaxSortOrder(Vec<ImportKind>);

impl<'de> serde::Deserialize<'de> for MemberSyntaxSortOrder {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let v = Vec::<ImportKind>::deserialize(deserializer)?;
        if v.len() != 4 {
            return Err(serde::de::Error::custom(format!(
                "memberSyntaxSortOrder must contain exactly 4 kinds, got {}",
                v.len()
            )));
        }
        // Ensure the values are unique.
        let set: FxHashSet<_> = v.iter().collect();
        if set.len() != 4 {
            return Err(serde::de::Error::custom(
                "memberSyntaxSortOrder must contain 4 unique kinds, but duplicates were found",
            ));
        }
        Ok(MemberSyntaxSortOrder(v))
    }
}

impl Default for MemberSyntaxSortOrder {
    fn default() -> Self {
        MemberSyntaxSortOrder(vec![
            ImportKind::None,
            ImportKind::All,
            ImportKind::Multiple,
            ImportKind::Single,
        ])
    }
}

impl std::ops::Deref for MemberSyntaxSortOrder {
    type Target = Vec<ImportKind>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl MemberSyntaxSortOrder {
    fn get_group_index_by_import_decl(&self, decl: &ImportDeclaration) -> usize {
        // import "foo.js" -> ImportKind::None
        // import * as foo from "foo.js" -> ImportKind::All
        // import { a, b } from "foo.js" -> ImportKind::Multiple
        // import a from "foo.js" -> ImportKind::Single
        // import { a } from 'foo.js' -> ImportKind::Single
        let import_kind = match &decl.specifiers {
            Some(specifiers) => {
                if specifiers.is_empty() {
                    ImportKind::None
                } else if specifiers.len() == 1 {
                    if matches!(
                        specifiers[0],
                        ImportDeclarationSpecifier::ImportNamespaceSpecifier(_)
                    ) {
                        ImportKind::All
                    } else {
                        ImportKind::Single
                    }
                } else {
                    ImportKind::Multiple
                }
            }
            None => ImportKind::None,
        };

        self.iter().position(|kind| kind == &import_kind).unwrap_or_default()
    }
}

#[derive(Debug, Default, Clone, Hash, Eq, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum ImportKind {
    // `import 'foo.js';`
    #[default]
    None,
    // `import * as foo from 'foo.js';`
    All,
    // `import { a, b } from 'foo.js';`
    Multiple,
    // `import a from 'foo.js';`
    Single,
}

impl Display for ImportKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let kind_name = match self {
            ImportKind::None => "None",
            ImportKind::All => "All",
            ImportKind::Multiple => "Multiple",
            ImportKind::Single => "Single",
        };
        f.write_str(kind_name)
    }
}

fn get_first_local_member_name<'a>(decl: &ImportDeclaration<'a>) -> Option<Ident<'a>> {
    let specifiers = decl.specifiers.as_ref()?;
    specifiers.first().map(ImportDeclarationSpecifier::name)
}

// Calculates number of lines between two nodes. It is assumed that the given `left` span appears before
// the given `right` span in the source code. Lines are counted from the end of the `left` span till the
// start of the `right` span. If the given span are on the same or consecutive lines, or `right` span is
// appears before `left` span, it returns `0`.
fn get_number_of_lines_between(left: Span, right: Span, ctx: &LintContext) -> usize {
    if left.end >= right.start {
        return 0;
    }
    let between_span = Span::new(left.end, right.start);
    let count = ctx.source_range(between_span).chars().filter(|c| *c == '\n').count();

    if count < 1 {
        return 0;
    }

    // In different lines, need to subtract 1, because we need new line 2 time to have 1 line
    // between node
    count - 1
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        (
            "import a from 'foo.js';
            import b from 'bar.js';
            import c from 'baz.js';
            ",
            None,
        ),
        (
            "import * as B from 'foo.js';
            import A from 'bar.js';",
            None,
        ),
        (
            "import * as B from 'foo.js';
            import {a, b} from 'bar.js';",
            None,
        ),
        (
            "import {b, c} from 'bar.js';
            import A from 'foo.js';",
            None,
        ),
        (
            "import A from 'bar.js';
            import {b, c} from 'foo.js';",
            Some(
                serde_json::json!([{ "memberSyntaxSortOrder": ["single", "multiple", "none", "all"] }]),
            ),
        ),
        (
            "import {a, b} from 'bar.js';
            import {c, d} from 'foo.js';",
            None,
        ),
        (
            "import A from 'foo.js';
            import B from 'bar.js';",
            None,
        ),
        (
            "import A from 'foo.js';
            import a from 'bar.js';",
            None,
        ),
        (
            "import a, * as b from 'foo.js';
            import c from 'bar.js';",
            None,
        ),
        (
            "import 'foo.js';
            import a from 'bar.js';",
            None,
        ),
        (
            "import B from 'foo.js';
            import a from 'bar.js';",
            None,
        ),
        (
            "import a from 'foo.js';
            import B from 'bar.js';",
            Some(serde_json::json!([{ "ignoreCase": true }])),
        ),
        ("import {a, b, c, d} from 'foo.js';", None),
        (
            "import a from 'foo.js';
            import B from 'bar.js';",
            Some(serde_json::json!([{ "ignoreDeclarationSort": true }])),
        ),
        (
            "import {b, A, C, d} from 'foo.js';",
            Some(serde_json::json!([{ "ignoreMemberSort": true }])),
        ),
        (
            "import {B, a, C, d} from 'foo.js';",
            Some(serde_json::json!([{ "ignoreMemberSort": true }])),
        ),
        ("import {a, B, c, D} from 'foo.js';", Some(serde_json::json!([{ "ignoreCase": true }]))),
        ("import a, * as b from 'foo.js';", None),
        (
            "import * as a from 'foo.js';

            import b from 'bar.js';",
            None,
        ),
        (
            "import * as bar from 'bar.js';
            import * as foo from 'foo.js';",
            None,
        ),
        (
            "import 'foo';
            import bar from 'bar';",
            Some(serde_json::json!([{ "ignoreCase": true }])),
        ),
        ("import React, {Component} from 'react';", None),
        (
            "import b from 'b';

            import a from 'a';",
            Some(serde_json::json!([{ "allowSeparatedGroups": true }])),
        ),
        // No leading whitespaces - issue #15990
        (
            "import b from 'b';

import a from 'a';",
            Some(serde_json::json!([{ "allowSeparatedGroups": true }])),
        ),
        (
            "import a from 'a';

            import 'b';",
            Some(serde_json::json!([{ "allowSeparatedGroups": true }])),
        ),
        (
            "import { b } from 'b';


            import { a } from 'a';",
            Some(serde_json::json!([{ "allowSeparatedGroups": true }])),
        ),
        (
            "import b from 'b';
            // comment
            import a from 'a';",
            Some(serde_json::json!([{ "allowSeparatedGroups": true }])),
        ),
        (
            "import b from 'b';
            foo();
            import a from 'a';",
            Some(serde_json::json!([{ "allowSeparatedGroups": true }])),
        ),
        (
            "import { b } from 'b';/*
                comment
            */import { a } from 'a';",
            Some(serde_json::json!([{ "allowSeparatedGroups": true }])),
        ),
        (
            "import b from
            'b';

            import
                a from 'a';",
            Some(serde_json::json!([{ "allowSeparatedGroups": true }])),
        ),
        (
            "import c from 'c';

            import a from 'a';
            import b from 'b';",
            Some(serde_json::json!([{ "allowSeparatedGroups": true }])),
        ),
        (
            "import c from 'c';

            import b from 'b';

            import a from 'a';",
            Some(serde_json::json!([{ "allowSeparatedGroups": true }])),
        ),
        ("var x; import a from 'a'; foo(); import b from 'b';", None),
        ("var x; import {b, a} from 'a';", Some(serde_json::json!([{ "ignoreMemberSort": true }]))),
        (
            "var x; import b from 'b'; import a from 'a';",
            Some(serde_json::json!([{ "ignoreDeclarationSort": true }])),
        ),
    ];

    let fail = vec![
        (
            "import a from 'foo.js';
            import A from 'bar.js';",
            None,
        ),
        (
            "import b from 'foo.js';
            import a from 'bar.js';",
            None,
        ),
        (
            "import {b, c} from 'foo.js';
            import {a, d} from 'bar.js';",
            None,
        ),
        (
            "import * as foo from 'foo.js';
            import * as bar from 'bar.js';",
            None,
        ),
        (
            "import a from 'foo.js';
            import {b, c} from 'bar.js';",
            None,
        ),
        (
            "import a from 'foo.js';
            import * as b from 'bar.js';",
            None,
        ),
        (
            "import a from 'foo.js';
            import 'bar.js';",
            None,
        ),
        (
            "import b from 'bar.js';
            import * as a from 'foo.js';",
            Some(
                serde_json::json!([{ "memberSyntaxSortOrder": ["all", "single", "multiple", "none"] }]),
            ),
        ),
        ("import {b, a, d, c} from 'foo.js';", None),
        (
            "import {b, a, d, c} from 'foo.js';
            import {e, f, g, h} from 'bar.js';",
            Some(serde_json::json!([{ "ignoreDeclarationSort": true }])),
        ),
        ("import {a, B, c, D} from 'foo.js';", None),
        ("import {zzzzz, /* comment */ aaaaa} from 'foo.js';", None),
        ("import {zzzzz /* comment */, aaaaa} from 'foo.js';", None),
        ("import {/* comment */ zzzzz, aaaaa} from 'foo.js';", None),
        ("import {zzzzz, aaaaa /* comment */} from 'foo.js';", None),
        (
            "
                import {
                boop,
                foo,
                zoo,
                baz as qux,
                bar,
                beep
                } from 'foo.js';
            ",
            None,
        ),
        (
            "import b from 'b';
            import a from 'a';",
            None,
        ),
        (
            "import b from 'b';
            import a from 'a';",
            Some(serde_json::json!([{}])),
        ),
        (
            "import b from 'b';
            import a from 'a';",
            Some(serde_json::json!([{ "allowSeparatedGroups": false }])),
        ),
        (
            "import b from 'b';import a from 'a';",
            Some(serde_json::json!([{ "allowSeparatedGroups": false }])),
        ),
        (
            "import b from 'b'; /* comment */ import a from 'a';",
            Some(serde_json::json!([{ "allowSeparatedGroups": false }])),
        ),
        (
            "import b from 'b'; // comment
            import a from 'a';",
            Some(serde_json::json!([{ "allowSeparatedGroups": false }])),
        ),
        (
            "import b from 'b'; // comment 1
            /* comment 2 */import a from 'a';",
            Some(serde_json::json!([{ "allowSeparatedGroups": false }])),
        ),
        (
            "import { b } from 'b'; /* comment line 1
                comment line 2 */ import { a } from 'a';",
            Some(serde_json::json!([{ "allowSeparatedGroups": false }])),
        ),
        (
            "import b
            from 'b'; import a
            from 'a';",
            Some(serde_json::json!([{ "allowSeparatedGroups": false }])),
        ),
        (
            "import { b } from
            'b'; /* comment */ import
             { a } from 'a';",
            Some(serde_json::json!([{ "allowSeparatedGroups": false }])),
        ),
        (
            "import { b } from
            'b';
            import
                { a } from 'a';",
            Some(serde_json::json!([{ "allowSeparatedGroups": false }])),
        ),
        (
            "import c from 'c';

            import b from 'b';
            import a from 'a';",
            Some(serde_json::json!([{ "allowSeparatedGroups": true }])),
        ),
        (
            "import b from 'b';

            import { c, a } from 'c';",
            Some(serde_json::json!([{ "allowSeparatedGroups": true }])),
        ),
        (
            "var _a;
            import { format } from 'util';
            import { normalize, resolve } from 'path';
            export { _a, format, normalize, resolve };",
            None,
        ),
        (
            "import b from 'b';
            foo();
            import a from 'a';",
            None,
        ),
        (
            "import b from 'b'; foo(); import a from 'a';",
            Some(serde_json::json!([{ "allowSeparatedGroups": true }])),
        ),
        (
            "var x; import {b, a} from 'a';",
            Some(serde_json::json!([{ "ignoreDeclarationSort": true }])),
        ),
    ];

    let fix = vec![
        ("import {b, a, d, c} from 'foo.js';", "import {a, b, c, d} from 'foo.js';", None),
        ("import {a, B, c, D} from 'foo.js';", "import {B, D, a, c} from 'foo.js';", None),
        (
            " import {
                boop,
                foo,
                zoo,
                baz as qux,
                bar,
                beep
              } from 'foo.js';",
            " import {
                bar,
                beep,
                boop,
                foo,
                baz as qux,
                zoo
              } from 'foo.js';",
            None,
        ),
        (
            "
              import b from 'b';

              import { c, a } from 'c';",
            "
              import b from 'b';

              import { a, c } from 'c';",
            None,
        ),
        // Not fixed due to comment
        (
            "import {zzzzz, /* comment */ aaaaa} from 'foo.js';",
            "import {zzzzz, /* comment */ aaaaa} from 'foo.js';",
            None,
        ),
        (
            "import {zzzzz /* comment */, aaaaa} from 'foo.js';",
            "import {zzzzz /* comment */, aaaaa} from 'foo.js';",
            None,
        ),
        (
            "import {/* comment */ zzzzz, aaaaa} from 'foo.js';",
            "import {/* comment */ zzzzz, aaaaa} from 'foo.js';",
            None,
        ),
        (
            "import {zzzzz, aaaaa /* comment */} from 'foo.js';",
            "import {zzzzz, aaaaa /* comment */} from 'foo.js';",
            None,
        ),
        ("var x; import {b, a} from 'a';", "var x; import {a, b} from 'a';", None),
    ];
    Tester::new(SortImports::NAME, SortImports::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}

#[test]
fn member_syntax_sort_order_deserialize_valid() {
    let json = r#"["none", "all", "multiple", "single"]"#;
    let res: MemberSyntaxSortOrder = serde_json::from_str(json).unwrap();
    assert_eq!(res.0.len(), 4);
}

#[test]
fn member_syntax_sort_order_deserialize_invalid_len() {
    let json = r#"["none", "all"]"#;
    let res = serde_json::from_str::<MemberSyntaxSortOrder>(json);
    assert!(res.is_err());
}

#[test]
fn member_syntax_sort_order_deserialize_invalid_dupes() {
    // 4 elements but contains duplicates -> should error
    let json = r#"["none", "none", "all", "multiple"]"#;
    let res = serde_json::from_str::<MemberSyntaxSortOrder>(json);
    assert!(res.is_err());
}
