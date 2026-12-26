use rustc_hash::{FxHashMap, FxHashSet};

use oxc_ast::{
    AstKind, AstType,
    ast::{Expression, MethodDefinitionKind},
};
use oxc_cfg::{
    BlockNodeId, ControlFlowGraph, EdgeType, ErrorEdgeKind,
    graph::visit::{EdgeRef, neighbors_filtered_by_edge_weight},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};

use crate::{AstNode, context::LintContext, rule::Rule};

fn no_this_before_super_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Expected to always call `super()` before `this`/`super` property access.")
        .with_help("Call `super()` before `this`/`super` property access.")
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct NoThisBeforeSuper;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Requires calling `super()` before using `this` or `super`.
    ///
    /// This rule can be disabled for TypeScript code, as the TypeScript compiler
    /// enforces this check.
    ///
    /// ### Why is this bad?
    ///
    /// In the constructor of derived classes, if `this`/`super` are used before `super()` calls,
    /// it raises a `ReferenceError`.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// class A1 extends B {
    ///     constructor() {
    ///         // super() needs to be called first
    ///         this.a = 0;
    ///         super();
    ///     }
    /// }
    /// ```
    NoThisBeforeSuper,
    eslint,
    correctness,
    recommended,
    version = "0.2.6",
    short_description = "Require calling `super()` before using `this` or `super`.",
);

#[derive(Default, Copy, Clone, Debug)]
enum DefinitelyCallsThisBeforeSuper {
    #[default]
    No,
    Yes,
    Maybe(BlockNodeId),
}

/// Node types that should be in the file in order to run this analysis. Otherwise, the AST
/// will be skipped for linting. A violation can only occur in the constructor of a class
/// with a superclass, so a `Class` node must be present alongside `this`/`super`.
const NEEDED_NODE_TYPES: &AstTypesBitset =
    &AstTypesBitset::from_types(&[AstType::ThisExpression, AstType::Super]);

impl Rule for NoThisBeforeSuper {
    fn run_once(&self, ctx: &LintContext) {
        let cfg = ctx.cfg();

        // first pass -> find super calls and local violations
        let mut wanted_nodes = Vec::new();
        let mut super_call_ends = FxHashMap::<BlockNodeId, u32>::default();
        let mut basic_blocks_with_local_violations = FxHashSet::<BlockNodeId>::default();
        for node in ctx.nodes() {
            match node.kind() {
                AstKind::Function(_) | AstKind::ArrowFunctionExpression(_)
                    if Self::is_wanted_node(node, ctx).unwrap_or_default() =>
                {
                    wanted_nodes.push(node);
                }
                AstKind::Super(_) | AstKind::ThisExpression(_) => {
                    let basic_block_id = ctx.nodes().cfg_id(node.id());
                    if matches!(node.kind(), AstKind::Super(_))
                        && let AstKind::CallExpression(call_expr) =
                            ctx.nodes().parent_kind(node.id())
                        && matches!(call_expr.callee, Expression::Super(_))
                    {
                        // The callee precedes its arguments in the AST, but the call only
                        // initializes `this` after all arguments have been evaluated.
                        super_call_ends
                            .entry(basic_block_id)
                            .and_modify(|end| *end = (*end).min(call_expr.span.end))
                            .or_insert(call_expr.span.end);
                        continue;
                    }
                    let initialized = |block| {
                        super_call_ends.get(&block).is_some_and(|end| node.span().start >= *end)
                    };
                    if initialized(basic_block_id)
                        || basic_blocks_with_local_violations.contains(&basic_block_id)
                    {
                        continue;
                    }
                    if let Some(block) = Self::access_block(node, ctx, basic_block_id)
                        && (block == basic_block_id || !initialized(block))
                    {
                        basic_blocks_with_local_violations.insert(block);
                    }
                }
                _ => {}
            }
        }

        // second pass, walk cfg for wanted nodes and propagate
        // cross-block super calls:
        for node in wanted_nodes {
            let output = Self::analyze(
                cfg,
                ctx.nodes().cfg_id(node.id()),
                &super_call_ends,
                &basic_blocks_with_local_violations,
                false,
            );

            let violation_in_any_codepath = Self::check_for_violation(
                cfg,
                output,
                &super_call_ends,
                &basic_blocks_with_local_violations,
            );

            // If not, flag it as a diagnostic.
            if violation_in_any_codepath {
                // the parent must exist, because of Self::is_wanted_node
                // so the unwrap() is safe here. The parent node is the
                // AstKind::MethodDefinition for `constructor`.
                let parent_span = ctx.nodes().parent_kind(node.id()).span();
                ctx.diagnostic(no_this_before_super_diagnostic(parent_span));
            }
        }
    }

    fn should_run(&self, ctx: &crate::context::ContextHost) -> bool {
        let nodes = ctx.semantic().nodes();
        nodes.contains(AstType::Class) && nodes.contains_any(NEEDED_NODE_TYPES)
    }
}

impl NoThisBeforeSuper {
    // Initializers bind their own `this` and `super`, but computed keys use the enclosing scope.
    fn access_block(node: &AstNode, ctx: &LintContext, block: BlockNodeId) -> Option<BlockNodeId> {
        for ancestor in ctx.nodes().ancestors(node.id()) {
            let value = match ancestor.kind() {
                AstKind::Function(_) | AstKind::ArrowFunctionExpression(_) => break,
                AstKind::StaticBlock(_) => return None,
                // An argument may introduce its own control-flow blocks. Check the access
                // before the enclosing call even when it occurs on a conditional path.
                AstKind::CallExpression(call) if matches!(call.callee, Expression::Super(_)) => {
                    return Some(ctx.nodes().cfg_id(call.callee.node_id()));
                }
                AstKind::PropertyDefinition(field) => &field.value,
                AstKind::AccessorProperty(field) => &field.value,
                _ => continue,
            };
            if value.as_ref().is_some_and(|expr| expr.span().contains_inclusive(node.span())) {
                return None;
            }
        }
        Some(block)
    }

    fn is_wanted_node(node: &AstNode, ctx: &LintContext<'_>) -> Option<bool> {
        let parent = ctx.nodes().parent_node(node.id());
        let method_def = parent.kind().as_method_definition()?;

        if matches!(method_def.kind, MethodDefinitionKind::Constructor) {
            let parent_2 = ctx.nodes().parent_node(parent.id());
            let parent_3 = ctx.nodes().parent_node(parent_2.id());

            let class = parent_3.kind().as_class()?;
            let super_class = class.heritage_expression()?;
            return Some(!super_class.is_null());
        }

        Some(false)
    }

    fn analyze(
        cfg: &ControlFlowGraph,
        id: BlockNodeId,
        super_call_ends: &FxHashMap<BlockNodeId, u32>,
        basic_blocks_with_local_violations: &FxHashSet<BlockNodeId>,
        follow_join: bool,
    ) -> Vec<DefinitelyCallsThisBeforeSuper> {
        neighbors_filtered_by_edge_weight(
            &cfg.graph,
            id,
            &|edge| match edge {
                EdgeType::Jump | EdgeType::Normal => None,
                EdgeType::Join if follow_join => None,
                EdgeType::Unreachable
                | EdgeType::Join
                | EdgeType::Error(_)
                | EdgeType::Finalize
                | EdgeType::Backedge
                | EdgeType::NewFunction => Some(DefinitelyCallsThisBeforeSuper::No),
            },
            &mut |basic_block_id, _| {
                let super_called = super_call_ends.contains_key(basic_block_id);
                if basic_blocks_with_local_violations.contains(basic_block_id) {
                    // super was not called before this in the current code path:
                    return (DefinitelyCallsThisBeforeSuper::Yes, false);
                }

                if super_called {
                    // If super is called but we are in a try-catch(-finally) block mark it as a
                    // maybe, since we might throw on super call and still call this in
                    // `catch`/`finally` block(s).
                    if cfg.graph.edges(*basic_block_id).any(|it| {
                        matches!(
                            it.weight(),
                            EdgeType::Error(ErrorEdgeKind::Explicit) | EdgeType::Finalize
                        )
                    }) {
                        (DefinitelyCallsThisBeforeSuper::Maybe(*basic_block_id), false)
                    // Otherwise we know for sure that super is called in this branch before
                    // reaching a this expression.
                    } else {
                        (DefinitelyCallsThisBeforeSuper::No, false)
                    }
                // If we haven't visited a super call and we have a non-error/finalize path
                // forward, continue visiting this branch.
                } else if cfg
                    .graph
                    .edges(*basic_block_id)
                    .any(|it| !matches!(it.weight(), EdgeType::Error(_) | EdgeType::Finalize))
                {
                    (DefinitelyCallsThisBeforeSuper::No, true)
                // Otherwise we mark it as a `Maybe` so we can analyze error/finalize paths separately.
                } else {
                    (DefinitelyCallsThisBeforeSuper::Maybe(*basic_block_id), false)
                }
            },
        )
    }

    fn check_for_violation(
        cfg: &ControlFlowGraph,
        output: Vec<DefinitelyCallsThisBeforeSuper>,
        super_call_ends: &FxHashMap<BlockNodeId, u32>,
        basic_blocks_with_local_violations: &FxHashSet<BlockNodeId>,
    ) -> bool {
        // Deciding whether we definitely call this before super in all
        // codepaths is as simple as seeing if any individual codepath
        // definitely calls this before super.
        output.into_iter().any(|y| match y {
            DefinitelyCallsThisBeforeSuper::Yes => true,
            DefinitelyCallsThisBeforeSuper::No => false,
            DefinitelyCallsThisBeforeSuper::Maybe(id) => cfg.graph.edges(id).any(|edge| {
                let weight = edge.weight();
                let is_explicit_error = matches!(weight, EdgeType::Error(ErrorEdgeKind::Explicit));
                (is_explicit_error || matches!(weight, EdgeType::Finalize))
                    && Self::check_for_violation(
                        cfg,
                        Self::analyze(
                            cfg,
                            edge.target(),
                            super_call_ends,
                            basic_blocks_with_local_violations,
                            is_explicit_error,
                        ),
                        super_call_ends,
                        basic_blocks_with_local_violations,
                    )
            }),
        })
    }
}

#[test]
fn test() {
    use crate::tester::Tester;
    let pass = vec![
        /*
         * if the class has no extends or `extends null`, just ignore.
         * those classes cannot call `super()`.
         */
        "class A { }",
        "class A { constructor() { } }",
        "class A { constructor() { this.b = 0; } }",
        "class A { constructor() { this.b(); } }",
        "class A extends null { }",
        "class A extends null { constructor() { } }",
        // allows `this`/`super` after `super()`.
        "class A extends B { }",
        "class A extends B { constructor() { super(); } }",
        "
        function f() {
            try {
                return a();
            }
            catch (err) {
                throw new class CustomError extends Error {
                    constructor() {
                        super(err);
                    }
                };
            }
            finally {
                this.b();
            }
        }
        ",
        "class A extends B { constructor() { super(); this.c = this.d; } }",
        "class A extends B { constructor() { super(); this.c(); } }",
        "class A extends B { constructor() { super(); super.c(); } }",
        "class A extends B { constructor() { if (true) { super(); } else { super(); } this.c(); } }",
        "class A extends B { constructor() { foo = super(); this.c(); } }",
        "class A extends B { constructor() { foo += super().a; this.c(); } }",
        "class A extends B { constructor() { foo |= super().a; this.c(); } }",
        "class A extends B { constructor() { foo &= super().a; this.c(); } }",
        // allows `this`/`super` in nested executable scopes, even if before `super()`.
        "class A extends B { constructor() { class B extends C { constructor() { super(); this.d = 0; } } super(); } }",
        "class A extends B { constructor() { var B = class extends C { constructor() { super(); this.d = 0; } }; super(); } }",
        "class A extends B { constructor() { function c() { this.d(); } super(); } }",
        "class A extends B { constructor() { var c = function c() { this.d(); }; super(); } }",
        "class A extends B { constructor() { var c = () => this.d(); super(); } }",
        // ignores out of constructors.
        "class A { b() { this.c = 0; } }",
        "class A extends B { c() { this.d = 0; } }",
        "function a() { this.b = 0; }",
        // multi code path.
        "class A extends B { constructor() { if (a) { super(); this.a(); } else { super(); this.b(); } } }",
        "class A extends B { constructor() { if (a) super(); else super(); this.a(); } }",
        "class A extends B { constructor() { try { super(); } finally {} this.a(); } }",
        // https://github.com/eslint/eslint/issues/5261
        "class A extends B { constructor(a) { super(); for (const b of a) { this.a(); } } }",
        "class A extends B { constructor(a) { for (const b of a) { foo(b); } super(); } }",
        // https://github.com/eslint/eslint/issues/5319
        "class A extends B { constructor(a) { super(); this.a = a && function(){} && this.foo; } }",
        // https://github.com/eslint/eslint/issues/5394
        r"class A extends Object {
                constructor() {
                    super();
                    for (let i = 0; i < 0; i++);
                    this;
                }
            }",
        // https://github.com/eslint/eslint/issues/5894
        "class A { constructor() { return; this; } }",
        "class A extends B { constructor() { return; this; } }",
        // https://github.com/eslint/eslint/issues/8848
        r"
            class A extends B {
                constructor(props) {
                    super(props);

                    try {
                        let arr = [];
                        for (let a of arr) {
                        }
                    } catch (err) {
                    }
                }
            }
        ",
        // Class field initializers are always evaluated after `super()`.
        "class C { field = this.toString(); }",
        "class C extends B { field = this.foo(); }",
        "class C extends B { field = this.foo(); constructor() { super(); } }",
        "class C extends B { field = this.foo(); constructor() { } }", // < in this case, initializers are never evaluated.
        "class A extends B { constructor() { class C { field = this; } super(); } }",
        "class A extends B { constructor() { class C { static field = this.x; } super(); } }",
        "class A extends B { constructor() { class C extends D { static { use(super.x, this); } } super(); } }",
        "class A extends B { constructor() { class C { static { if (flag) use(this); } } super(); } }",
        "class A extends B { constructor() { super(() => this.x); } }",
        "class A extends B { constructor() { super(class { field = this; }); } }",
        "class A extends B { constructor() { super(class { static { use(this); } }); } }",
        "class A extends B { constructor() { super(); this.x.y; } }",
        "class A extends B { constructor() { super(); super(flag ? this.x : other); } }",
    ];

    let fail = vec![
        // disallows all `this`/`super` if `super()` is missing.
        "class A extends B { constructor() { this.c = 0; } }",
        "class A extends B { constructor() { this.c(); } }",
        "class A extends B { constructor() { super.c(); } }",
        // disallows `this`/`super` before `super()`.
        "class A extends B { constructor() { this.c = 0; super(); } }",
        "class A extends B { constructor() { this.c(); super(); } }",
        "class A extends B { constructor() { super.c(); super(); } }",
        // disallows `this`/`super` in arguments of `super()`.
        "class A extends B { constructor() { super(this); } }",
        "class A extends B { constructor() { super(this.c); } }",
        "class A extends B { constructor() { super(a(b(this.c))); } }",
        "class A extends B { constructor() { super(this.c()); } }",
        "class A extends B { constructor() { super(super.c); } }",
        "class A extends B { constructor() { super(super.c()); } }",
        // // even if is nested, reports correctly.
        "class A extends B { constructor() { class C extends D { constructor() { super(); this.e(); } } this.f(); super(); } }",
        "class A extends B { constructor() { class C extends D { constructor() { this.e(); super(); } } super(); this.f(); } }",
        // multi code path.
        "class A extends B { constructor() { if (a) super(); this.a(); } }",
        "class A extends B { constructor() { try { super(); } finally { this.a; } } }",
        "class A extends B { constructor() { try { super(); } catch (err) { } this.a; } }",
        "class A extends B { constructor() { foo &&= super().a; this.c(); } }",
        "class A extends B { constructor() { foo ||= super().a; this.c(); } }",
        "class A extends B { constructor() { foo ??= super().a; this.c(); } }",
        "class A extends B { constructor() { if (foo) { if (bar) { } super(); } this.a(); }}",
        "class A extends B {
            constructor() {
                if (foo) {
                } else {
                    super();
                }
                this.a();
            }
        }",
        "class A extends B {
            constructor() {
                try {
                    call();
                } finally {
                    this.a();
                }
            }
        }",
        "class A extends B {
            constructor() {
                while (foo) {
                    super();
                }
                this.a();
            }
        }",
        "class A extends B {
            constructor() {
                while (foo) {
                    this.a();
                    super();
                }
            }
        }",
        "class A extends B {
            constructor() {
                while (foo) {
                    if (init) {
                        this.a();
                        super();
                    }
                }
            }
        }",
        "class A extends B { constructor() { class C { [this.key] = 1; } super(); } }",
        "class A extends B { constructor() { class C extends this.Base {} super(); } }",
        "class A extends B { constructor() { class C { static { class D extends E { constructor() { this.x; super(); } } } } super(); } }",
        "class A extends B { constructor() { super(this[1]); } }",
        "class A extends B { constructor() { super(this.x.y); } }",
        "class A extends B { constructor() { super(this?.x); } }",
        "class A extends B { constructor() { super((this)); } }",
        "class A extends B { constructor() { super(class { [this.key] = 1; }); } }",
        "class A extends B { constructor() { super(flag ? this.x : other); } }",
        "class A extends B { constructor() { super(...super.items); } }",
    ];

    Tester::new(NoThisBeforeSuper::NAME, NoThisBeforeSuper::PLUGIN, pass, fail).test_and_snapshot();
}
