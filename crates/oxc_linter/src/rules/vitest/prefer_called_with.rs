use oxc_ast::AstKind;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::AstNode;

use crate::{
    context::{ContextHost, LintContext},
    rule::Rule,
    rules::shared::prefer_called_with::{DOCUMENTATION, run},
};

#[derive(Debug, Default, Clone)]
pub struct PreferCalledWith;

declare_oxc_lint!(
    PreferCalledWith,
    vitest,
    style,
    suggestion,
    docs = DOCUMENTATION,
    version = "0.2.5",
);

impl Rule for PreferCalledWith {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::CallExpression(_) = node.kind() else { return };
        run(node, ctx);
    }

    fn should_run(&self, ctx: &ContextHost) -> bool {
        ctx.frameworks().is_test()
    }
}

#[test]
fn test() {
    use crate::{fixer::FixKind, tester::Tester};

    let mut pass = vec![
        ("expect(fn).toBeCalledWith();", None),
        ("expect(fn).toHaveBeenCalledWith();", None),
        ("expect(fn).toBeCalledWith(expect.anything());", None),
        ("expect(fn).toHaveBeenCalledWith(expect.anything());", None),
        ("expect(fn).not.toBeCalled();", None),
        ("expect(fn).rejects.not.toBeCalled();", None),
        ("expect(fn).not.toHaveBeenCalled();", None),
        ("expect(fn).not.toBeCalledWith();", None),
        ("expect(fn).not.toHaveBeenCalledWith();", None),
        ("expect(fn).resolves.not.toHaveBeenCalledWith();", None),
        ("expect(fn).toBeCalledTimes(0);", None),
        ("expect(fn).toHaveBeenCalledTimes(0);", None),
        ("expect(fn);", None),
    ];

    let mut fail = vec![
        ("expect(fn).toBeCalled();", None),
        ("expect(fn).resolves.toBeCalled();", None),
        ("expect(fn).toHaveBeenCalled();", None),
        ("expect(fn).toHaveBeenCalledOnce();", None),
    ];

    let mut fix = vec![
        ("expect(fn).toBeCalled();", "expect(fn).toBeCalledWith();", None, FixKind::Suggestion),
        (
            "expect(fn).resolves.toBeCalled();",
            "expect(fn).resolves.toBeCalledWith();",
            None,
            FixKind::Suggestion,
        ),
        (
            "expect(fn).toHaveBeenCalled();",
            "expect(fn).toHaveBeenCalledWith();",
            None,
            FixKind::Suggestion,
        ),
        (
            "expect(fn).toHaveBeenCalledOnce();",
            "expect(fn).toHaveBeenCalledExactlyOnceWith();",
            None,
            FixKind::Suggestion,
        ),
    ];

    let vitest_pass = vec![
        ("expect(fn).toBeCalledWith();", None),
        ("expect(fn).toHaveBeenCalledWith();", None),
        ("expect(fn).toBeCalledWith(expect.anything());", None),
        ("expect(fn).toHaveBeenCalledWith(expect.anything());", None),
        ("expect(fn).not.toBeCalled();", None),
        ("expect(fn).rejects.not.toBeCalled();", None),
        ("expect(fn).not.toHaveBeenCalled();", None),
        ("expect(fn).not.toBeCalledWith();", None),
        ("expect(fn).not.toHaveBeenCalledWith();", None),
        ("expect(fn).resolves.not.toHaveBeenCalledWith();", None),
        ("expect(fn).toBeCalledTimes(0);", None),
        ("expect(fn).toHaveBeenCalledTimes(0);", None),
        ("expect(fn);", None),
    ];

    let vitest_fail = vec![
        ("expect(fn).toBeCalled();", None),
        ("expect(fn).resolves.toBeCalled();", None),
        ("expect(fn).toHaveBeenCalled();", None),
        ("expect(fn).toHaveBeenCalledOnce();", None),
    ];

    let vitest_fix = vec![
        ("expect(fn).toBeCalled();", "expect(fn).toBeCalledWith();", None, FixKind::Suggestion),
        (
            "expect(fn).resolves.toBeCalled();",
            "expect(fn).resolves.toBeCalledWith();",
            None,
            FixKind::Suggestion,
        ),
        (
            "expect(fn).toHaveBeenCalled();",
            "expect(fn).toHaveBeenCalledWith();",
            None,
            FixKind::Suggestion,
        ),
        (
            "expect(fn).toHaveBeenCalledOnce();",
            "expect(fn).toHaveBeenCalledExactlyOnceWith();",
            None,
            FixKind::Suggestion,
        ),
    ];

    pass.extend(vitest_pass);
    fail.extend(vitest_fail);
    fix.extend(vitest_fix);

    fix.extend([
        ("expect(fn).toBeCalled();", "expect(fn).toBeCalled();", None, FixKind::Fix),
        ("expect(fn).toBeCalled();", "expect(fn).toBeCalledWith();", None, FixKind::Suggestion),
        ("expect(fn).toHaveBeenCalled();", "expect(fn).toHaveBeenCalled();", None, FixKind::Fix),
        (
            "expect(fn).toHaveBeenCalled();",
            "expect(fn).toHaveBeenCalledWith();",
            None,
            FixKind::Suggestion,
        ),
    ]);

    Tester::new(PreferCalledWith::NAME, PreferCalledWith::PLUGIN, pass, fail)
        .expect_fix(fix)
        .with_vitest_plugin(true)
        .test_and_snapshot();
}
