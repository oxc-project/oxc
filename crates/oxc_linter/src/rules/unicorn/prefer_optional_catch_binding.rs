use oxc_ast::{
    AstKind,
    ast::{ArrayPatternElement, BindingPattern},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};
use oxc_syntax::line_terminator::is_line_terminator;

use crate::{AstNode, context::LintContext, rule::Rule};

fn prefer_optional_catch_binding_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Prefer omitting the catch binding parameter if it is unused")
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct PreferOptionalCatchBinding;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Prefers omitting the catch binding parameter if it is unused.
    ///
    /// ### Why is this bad?
    ///
    /// It is unnecessary to bind the error to a variable if it is not used.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// try {
    ///  // ...
    /// } catch (e) { }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// try {
    ///  // ...
    /// } catch { }
    /// ```
    PreferOptionalCatchBinding,
    unicorn,
    style,
    recommended,
    conditional_fix,
    version = "0.0.17",
    short_description = "Prefers omitting the catch binding parameter if it is unused.",
);

impl Rule for PreferOptionalCatchBinding {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::CatchParameter(catch_param) = node.kind() else {
            return;
        };
        // A same-named `var` assigns to this catch binding. Removing the parameter
        // would redirect its initializer to the enclosing var binding instead.
        if let BindingPattern::BindingIdentifier(ident) = &catch_param.pattern
            && ctx.scoping().catch_var_binding(ident.symbol_id()).is_some()
        {
            return;
        }
        let references_count = get_param_references_count(&catch_param.pattern, ctx);
        if references_count != 0 {
            return;
        }
        let AstKind::CatchClause(catch_clause) = ctx.nodes().parent_kind(node.id()) else {
            return;
        };
        ctx.diagnostic_with_fix(
            prefer_optional_catch_binding_diagnostic(catch_param.pattern.span()),
            |fixer| {
                let param = catch_param.span;
                let start = catch_clause.span.start;
                let end = catch_clause.body.span.start;
                let (Some(open), Some(close)) = (
                    ctx.find_prev_token_within(start, param.start, "("),
                    ctx.find_next_token_within(param.end, end, ")"),
                ) else {
                    return fixer.noop();
                };
                let open = start + open;
                let close = param.end + close;
                let mut delete_end = end;
                let mut has_inner_comment = false;
                let multiline =
                    ctx.source_range(Span::new(open, close)).contains(is_line_terminator);
                for comment in ctx.comments_range(start..end) {
                    if param.contains_inclusive(comment.span) {
                        return fixer.noop();
                    }
                    let pos = comment.span.start;
                    let text = ctx.source_range(comment.content_span());
                    // A directive can target the parameter or move onto unrelated code.
                    // ESLint also treats a byte order mark as whitespace.
                    let directive = text
                        .split(|c: char| c.is_whitespace() || c == '\u{feff}')
                        .find(|word| !word.is_empty())
                        .unwrap_or_default();
                    let disable = directive
                        .strip_prefix("eslint-disable")
                        .or_else(|| directive.strip_prefix("oxlint-disable"));
                    if pos < param.start && disable == Some("") {
                        return fixer.noop();
                    }
                    if pos > close && disable == Some("-line") {
                        let gap = ctx.source_range(Span::new(close + 1, pos));
                        // A lone CR does not start a new line for Oxlint directives.
                        if !gap.contains('\n') {
                            return fixer.noop();
                        }
                    }
                    if (pos < close || multiline)
                        && (matches!(disable, Some("-line" | "-next-line"))
                            || text.contains("@ts-expect-error")
                            || text.contains("@ts-ignore"))
                    {
                        return fixer.noop();
                    }
                    if pos > close && delete_end == end {
                        let gap = ctx.source_range(Span::new(close + 1, pos));
                        delete_end = if gap.contains(is_line_terminator) { close + 1 } else { pos };
                    } else if pos > open && pos < close {
                        has_inner_comment = true;
                    }
                }
                if !has_inner_comment {
                    return fixer.delete_range(Span::new(open, delete_end));
                }
                // Keep comments between the parentheses and the parameter.
                fixer
                    .delete_range(Span::sized(open, 1))
                    .extend(fixer.delete_range(param))
                    .extend(fixer.delete_range(Span::new(close, delete_end)))
            },
        );
    }
}

fn get_param_references_count(binding_pat: &BindingPattern, ctx: &LintContext) -> usize {
    match &binding_pat {
        BindingPattern::BindingIdentifier(binding_ident) => {
            ctx.semantic().symbol_references(binding_ident.symbol_id()).count()
        }
        BindingPattern::ObjectPattern(object_pat) => {
            let mut count = 0;

            for prop in &object_pat.properties {
                count += get_param_references_count(&prop.value, ctx);
            }

            if let Some(rest) = &object_pat.rest {
                count += get_param_references_count(&rest.argument, ctx);
            }

            count
        }
        BindingPattern::AssignmentPattern(_) => 1,
        BindingPattern::ArrayPattern(array_pat) => {
            let mut count = 0;

            for element in
                array_pat.elements.iter().filter_map(ArrayPatternElement::as_binding_pattern)
            {
                count += get_param_references_count(element, ctx);
            }

            count
        }
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        "function f(e) { try {} catch (e) { var e = 2; } return e; }",
        "try {} catch {}",
        "try {} catch {
                error
            }",
        "try {} catch(used) {
                console.error(used);
            }",
        "try {} catch(usedInADeeperScope) {
                function foo() {
                    function bar() {
                        console.error(usedInADeeperScope);
                    }
                }
            }",
        "try {} catch ({message}) {alert(message)}",
        "try {} catch ({cause: {message}}) {alert(message)}",
        "try {} catch({nonExistsProperty = thisWillExecute()}) {}",
    ];

    let fail = vec![
        "try {} catch (_) {}",
        "try {} catch (foo) {
                function bar(foo) {}
            }",
        "try {} catch (outer) {
                try {} catch (inner) {
                }
            }
            try {
                try {} catch (inTry) {
                }
            } catch (another) {
                try {} catch (inCatch) {
                }
            } finally {
                try {} catch (inFinally) {
                }
            }",
        "try {} catch (theRealErrorName) {}",
        "/* comment */
            try {
                /* comment */
                // comment
            } catch (
                /* comment */
                // comment
                unused
                /* comment */
                // comment
            ) {
                /* comment */
                // comment
            }
            /* comment */",
        "try    {    } catch    (e)
                {    }",
        "try {} catch(e) {}",
        "try {} catch (e){}",
        "try {} catch ({}) {}",
        "try {} catch ({message}) {}",
        "try {} catch ({message: notUsedMessage}) {}",
        "try {} catch ({cause: {message}}) {}",
    ];

    let fix = vec![
        (
            "try {} catch (//\u{feff}eslint-disable-next-line no-unused-vars\ne)\n{ let x; }",
            "try {} catch (//\u{feff}eslint-disable-next-line no-unused-vars\ne)\n{ let x; }",
        ),
        (
            "try {} catch (e: any)\r// oxlint-disable-line typescript/no-explicit-any\n{}",
            "try {} catch (e: any)\r// oxlint-disable-line typescript/no-explicit-any\n{}",
        ),
        (
            "try {} catch (e: any) // oxlint-disable-line typescript/no-explicit-any\n{}",
            "try {} catch (e: any) // oxlint-disable-line typescript/no-explicit-any\n{}",
        ),
        (
            "try {} catch (/* eslint-disable typescript/no-explicit-any */ e: any /* eslint-enable */) {}",
            "try {} catch (/* eslint-disable typescript/no-explicit-any */ e: any /* eslint-enable */) {}",
        ),
        (
            "try {} catch (e) /* oxlint-disable no-empty */ {}",
            "try {} catch /* oxlint-disable no-empty */ {}",
        ),
        (
            "try {} catch (\n// @ts-ignore\ne: Error) {}",
            "try {} catch (\n// @ts-ignore\ne: Error) {}",
        ),
        ("try {} catch (e)/* keep */{}", "try {} catch /* keep */{}"),
        ("try {} catch (e /* keep */: unknown) {}", "try {} catch (e /* keep */: unknown) {}"),
        ("try {} catch (/* a */ e: (unknown)) /* b */ {}", "try {} catch /* a */ /* b */ {}"),
        ("try {} catch (\n// a\ne\n/* b */\n) {}", "try {} catch \n// a\n\n/* b */\n{}"),
        (
            "try { debugger; } catch (\ne\n) // oxlint-disable-line no-debugger\n{}",
            "try { debugger; } catch (\ne\n) // oxlint-disable-line no-debugger\n{}",
        ),
        (
            "try {} catch (// eslint-disable-next-line typescript/no-explicit-any\ne: any)\n{ let y: any; }",
            "try {} catch (// eslint-disable-next-line typescript/no-explicit-any\ne: any)\n{ let y: any; }",
        ),
        (
            "try {} catch (\n// @ts-expect-error TS1196\ne: Error) {}",
            "try {} catch (\n// @ts-expect-error TS1196\ne: Error) {}",
        ),
        (
            "try { debugger; } catch (/* a */ e:\nunknown) // oxlint-disable-line no-debugger\n{}",
            "try { debugger; } catch (/* a */ e:\nunknown) // oxlint-disable-line no-debugger\n{}",
        ),
        ("try {} catch /* keep */ (e) {}", "try {} catch /* keep */ {}"),
        ("try {} catch (/* keep */ e) {}", "try {} catch /* keep */ {}"),
        ("try {} catch (e // keep\n) {}", "try {} catch  // keep\n{}"),
        ("try {} catch (/* ( */ e/* ) */) {}", "try {} catch /* ( */ /* ) */{}"),
        ("try {} catch (e) /* keep */ {}", "try {} catch /* keep */ {}"),
        (
            "try { debugger; } catch(e)\n// oxlint-disable-line no-debugger\n{}",
            "try { debugger; } catch\n// oxlint-disable-line no-debugger\n{}",
        ),
        ("try {} catch (e: /* keep */ unknown) {}", "try {} catch (e: /* keep */ unknown) {}"),
        (
            "try { run(); } catch (e) // oxlint-disable-next-line no-empty\n{}",
            "try { run(); } catch // oxlint-disable-next-line no-empty\n{}",
        ),
        ("try {} catch (e) { /* keep */ }", "try {} catch { /* keep */ }"),
        ("try {} catch (_) {}", "try {} catch {}"),
        ("try {} catch (theRealErrorName) {}", "try {} catch {}"),
        (
            "try    {    } catch    (e)
                    {    }",
            "try    {    } catch    {    }",
        ),
        ("try {} catch(e) {}", "try {} catch{}"),
        ("try {} catch (e){}", "try {} catch {}"),
        ("try {} catch ({}) {}", "try {} catch {}"),
        ("try {} catch ({message}) {}", "try {} catch {}"),
        ("try {} catch ({message: notUsedMessage}) {}", "try {} catch {}"),
        ("try {} catch ({cause: {message}}) {}", "try {} catch {}"),
    ];

    Tester::new(PreferOptionalCatchBinding::NAME, PreferOptionalCatchBinding::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
