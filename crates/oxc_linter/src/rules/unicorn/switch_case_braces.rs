use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use oxc_ast::{AstKind, ast::Statement};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};

use crate::{
    AstNode,
    ast_util::get_preceding_indent_str,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
};

fn switch_case_braces_diagnostic_empty_clause(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Unexpected braces in empty case clause.")
        .with_help("Remove braces in empty case clause.")
        .with_label(span)
}

fn switch_case_braces_diagnostic_missing_braces(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Missing braces in case clause.")
        .with_help("Add Braces for case clause.")
        .with_label(span)
}

fn switch_case_braces_diagnostic_unnecessary_braces(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Unnecessary braces in case clause.")
        .with_help("Remove Braces for case clause.")
        .with_label(span)
}

#[derive(Debug, Clone, Deserialize)]
pub struct SwitchCaseBraces(Box<SwitchCaseBracesConfig>);

impl Default for SwitchCaseBraces {
    fn default() -> Self {
        Self(Box::new(SwitchCaseBracesConfig::Always))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, Default)]
#[serde(rename_all = "kebab-case")]
pub enum SwitchCaseBracesConfig {
    /// Always require braces in case clauses (except empty cases).
    #[default]
    Always,
    /// Allow braces only when needed for scoping (e.g., variable or function declarations).
    Avoid,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Requires empty switch cases to omit braces, while non-empty cases must use braces.
    /// This reduces visual clutter for empty cases and enforces proper scoping for non-empty ones.
    ///
    /// ### Why is this bad?
    ///
    /// Using braces unnecessarily for empty cases adds visual noise,
    /// while omitting braces in non-empty cases can lead to scoping issues.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// switch (num) {
    ///   case 1: { }
    ///   case 2:
    ///     console.log('Case 2');
    ///     break;
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// switch (num) {
    ///   case 1:
    ///   case 2: {
    ///     console.log('Case 2');
    ///     break;
    ///   }
    /// }
    /// ```
    ///
    /// Example config:
    /// ```json
    /// "unicorn/switch-case-braces": ["error", "avoid"]
    /// ```
    SwitchCaseBraces,
    unicorn,
    style,
    fix,
    config = SwitchCaseBracesConfig,
    version = "0.0.15",
    short_description = "Enforce consistent use of braces in switch case clauses.",
);

impl Rule for SwitchCaseBraces {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::SwitchStatement(switch) = node.kind() else {
            return;
        };

        if switch.cases.is_empty() {
            return;
        }

        for case in &switch.cases {
            if ctx.row_context().read(case).consequent.is_empty() {
                continue;
            }
            let missing_braces = match &ctx.row_context().read(case).consequent[0] {
                Statement::BlockStatement(block_stmt)
                    if ctx.row_context().read(case).consequent.len() == 1 =>
                {
                    if ctx.row_context().read(block_stmt).body.is_empty() {
                        ctx.diagnostic_with_fix(
                            switch_case_braces_diagnostic_empty_clause(block_stmt.span),
                            |fixer| fixer.delete_range(block_stmt.span),
                        );
                        continue;
                    }
                    if *self.0 == SwitchCaseBracesConfig::Avoid
                        && !block_stmt.body.iter().any(|stmt| {
                            matches!(
                                stmt,
                                Statement::VariableDeclaration(_)
                                    | Statement::FunctionDeclaration(_)
                            )
                        })
                    {
                        ctx.diagnostic_with_fix(
                            switch_case_braces_diagnostic_unnecessary_braces(block_stmt.span()),
                            |fixer| {
                                fixer.replace(
                                    block_stmt.span,
                                    fixer.source_range(block_stmt.span.shrink(1)).to_owned(),
                                )
                            },
                        );
                        continue;
                    }
                    false
                }
                _ => true,
            };

            if *self.0 == SwitchCaseBracesConfig::Always && missing_braces {
                let test_end = ctx
                    .row_context()
                    .read(case)
                    .test
                    .as_ref()
                    .map_or(ctx.row_context().read(case).span.start, |t| {
                        t.span_in(ctx.row_context()).end
                    });
                let colon_offset = ctx
                    .find_next_token_within(test_end, ctx.row_context().read(case).span.end, ":")
                    .unwrap();
                let colon_pos = test_end + colon_offset;
                let span = Span::new(ctx.row_context().read(case).span.start, colon_pos + 1);

                ctx.diagnostic_with_fix(
                    switch_case_braces_diagnostic_missing_braces(span),
                    |fixer| {
                        let fixer = fixer.for_multifix();
                        let mut fix = fixer.new_fix_with_capacity(2);

                        fix.push(fixer.insert_text_after_range(span, " {"));

                        // Indent the closing case bracket, if needed
                        let code = match get_preceding_indent_str(
                            fixer.source_text(),
                            ctx.row_context().read(case).span,
                        ) {
                            Some(indent) => {
                                let mut code = String::with_capacity(2 + indent.len());
                                code.push('\n');
                                code.push_str(indent);
                                code.push('}');
                                code
                            }
                            None => String::from('}'),
                        };

                        fix.push(
                            fixer.insert_text_after_range(ctx.row_context().read(case).span, code),
                        );
                        fix.with_message("Add Braces for case clause.")
                    },
                );
            }
        }
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        "switch(something) { case 1: case 2: {console.log('something'); break;}}",
        "switch(foo){ case 1: { break; } }",
        "switch(foo){ case 1: { ; /* <-- not empty */} }",
        "switch(foo){ case 1: { {} /* <-- not empty */} }",
        "switch(foo){ case 1: { break; } }",
        "switch(foo){ default: { doSomething(); } }",
    ];

    let fail = vec![
        "switch(s){case'':/]/}",
        "switch(something) { case 1: {} case 2: {console.log('something'); break;}}",
        "switch(something) { case 1: case 2: console.log('something'); break;}",
        "switch(foo) { case 1: {} case 2: {} default: { doSomething(); } }",
        "switch(foo) { case 1: { /* fallthrough */ } default: {}/* fallthrough */ case 3: { doSomething(); break; } }",
        "switch(foo) { default: doSomething(); }",
        "switch(foo) { case 1: { doSomething(); } break; /* <-- This should be between braces */ }",
        "switch(foo) { default: label: {} }",
        "switch(something) { case 1: case 2: { console.log('something'); break; } case 3: console.log('something else'); }",
        "switch(foo){ case 1: {}; break; }",
    ];

    let fix = vec![
        (
            "switch(something) { case 1: {} case 2: {console.log('something'); break;}}",
            "switch(something) { case 1:  case 2: {console.log('something'); break;}}",
            None,
        ),
        (
            "switch(something) { case 1: {} case 2: console.log('something'); break;}",
            "switch(something) { case 1:  case 2: { console.log('something'); break;}}",
            None,
        ),
        (
            "switch(foo) { default: doSomething(); }",
            "switch(foo) { default: { doSomething();} }",
            None,
        ),
        ("switch(s){case'':/]/}", "switch(s){case'': {/]/}}", None),
        (
            "switch(foo) { default: {doSomething();} }",
            "switch(foo) { default: doSomething(); }",
            Some(serde_json::json!(["avoid"])),
        ),
        // Issue: https://github.com/oxc-project/oxc/issues/8491
        (
            "
                const alpha = 7
                let beta = ''
                let gamma = 0

                switch (alpha) {
                    case 1:
                        beta = 'one'
                        gamma = 1
                        break
                }
            ",
            "
                const alpha = 7
                let beta = ''
                let gamma = 0

                switch (alpha) {
                    case 1: {
                        beta = 'one'
                        gamma = 1
                        break
                    }
                }
            ",
            None,
        ),
        ("switch(foo){ case 1: {}; break; }", "switch(foo){ case 1: { {}; break;} }", None),
        (
            "switch(something) { case `scope:type`: doSomething();}",
            "switch(something) { case `scope:type`: { doSomething();}}",
            None,
        ),
        (
            "switch(something) { case \"scope:type\": doSomething();}",
            "switch(something) { case \"scope:type\": { doSomething();}}",
            None,
        ),
        (
            "switch(something) { case 'scope:type': doSomething();}",
            "switch(something) { case 'scope:type': { doSomething();}}",
            None,
        ),
        (
            "switch(something) {
                case 'scope:type':
                // HACK: this is a hack
                    doSomething();
            }",
            "switch(something) {
                case 'scope:type': {
                // HACK: this is a hack
                    doSomething();
                }
            }",
            None,
        ),
        (
            "switch(something) {
                case 'a'/* Get a model by its ID */:
                    doSomething({ a: b});
            }",
            "switch(something) {
                case 'a'/* Get a model by its ID */: {
                    doSomething({ a: b});
                }
            }",
            None,
        ),
    ];

    Tester::new(SwitchCaseBraces::NAME, SwitchCaseBraces::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
