use oxc_ast::ast::*;
use oxc_ast_visit::{Visit, walk};
use oxc_diagnostics::OxcDiagnostic;
use oxc_semantic::ScopeFlags;
use oxc_traverse::Traverse;

use crate::{context::TraverseCtx, state::TransformState};

mod export_namespace_from;
mod nullish_coalescing_operator;
mod optional_chaining;
mod options;
use export_namespace_from::ExportNamespaceFrom;
use nullish_coalescing_operator::NullishCoalescingOperator;
pub use optional_chaining::OptionalChaining;
pub use options::ES2020Options;

pub struct ES2020<'a> {
    options: ES2020Options,

    // Plugins
    export_namespace_from: ExportNamespaceFrom,
    nullish_coalescing_operator: NullishCoalescingOperator,
    optional_chaining: OptionalChaining<'a>,
}

impl ES2020<'_> {
    pub fn new(options: ES2020Options) -> Self {
        Self {
            options,
            export_namespace_from: ExportNamespaceFrom::new(),
            nullish_coalescing_operator: NullishCoalescingOperator::new(),
            optional_chaining: OptionalChaining::new(),
        }
    }
}

impl<'a> Traverse<'a, TransformState<'a>> for ES2020<'a> {
    fn exit_program(&mut self, program: &mut Program<'a>, ctx: &mut TraverseCtx<'a>) {
        if self.options.export_namespace_from {
            self.export_namespace_from.exit_program(program, ctx);
        }
    }

    fn enter_expression(&mut self, expr: &mut Expression<'a>, ctx: &mut TraverseCtx<'a>) {
        if self.options.nullish_coalescing_operator {
            self.nullish_coalescing_operator.enter_expression(expr, ctx);
        }

        if self.options.optional_chaining {
            self.optional_chaining.enter_expression(expr, ctx);
        }
    }

    fn enter_big_int_literal(&mut self, node: &mut BigIntLiteral<'a>, ctx: &mut TraverseCtx<'a>) {
        if self.options.big_int {
            let warning = OxcDiagnostic::warn(
                "Big integer literals are not available in the configured target environment.",
            )
            .with_label(node.span);
            ctx.state.error(warning);
        }
    }

    fn enter_import_specifier(
        &mut self,
        node: &mut ImportSpecifier<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if self.options.arbitrary_module_namespace_names
            && let ModuleExportName::StringLiteral(literal) = &node.imported
        {
            let warning = OxcDiagnostic::warn(
                "Arbitrary module namespace identifier names are not available in the configured target environment.",
            )
            .with_label(literal.span);
            ctx.state.error(warning);
        }
    }

    fn enter_export_specifier(
        &mut self,
        node: &mut ExportSpecifier<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if self.options.arbitrary_module_namespace_names {
            if let ModuleExportName::StringLiteral(literal) = &node.exported {
                let warning = OxcDiagnostic::warn(
                    "Arbitrary module namespace identifier names are not available in the configured target environment.",
                )
                .with_label(literal.span);
                ctx.state.error(warning);
            }
            if let ModuleExportName::StringLiteral(literal) = &node.local {
                let warning = OxcDiagnostic::warn(
                    "Arbitrary module namespace identifier names are not available in the configured target environment.",
                )
                .with_label(literal.span);
                ctx.state.error(warning);
            }
        }
    }

    fn enter_export_all_declaration(
        &mut self,
        node: &mut ExportAllDeclaration<'a>,
        ctx: &mut TraverseCtx<'a>,
    ) {
        if self.options.arbitrary_module_namespace_names
            && let Some(ModuleExportName::StringLiteral(literal)) = &node.exported
        {
            let warning = OxcDiagnostic::warn(
                "Arbitrary module namespace identifier names are not available in the configured target environment.",
            )
            .with_label(literal.span);
            ctx.state.error(warning);
        }
    }
}

// Wrapping sloppy direct eval in an arrow would hide bindings it introduces from
// later parameters and the body. Only inspect the expression being moved.
fn can_wrap_parameter_expression(expr: &Expression<'_>, ctx: &TraverseCtx<'_>) -> bool {
    let flags = ctx.scoping().scope_flags(ctx.current_scope_id());
    if flags.is_strict_mode() || !flags.contains_direct_eval() {
        return true;
    }
    let mut finder = DirectEvalFinder { found: false };
    finder.visit_expression(expr);
    !finder.found
}

struct DirectEvalFinder {
    found: bool,
}

impl<'a> Visit<'a> for DirectEvalFinder {
    fn visit_expression(&mut self, expr: &Expression<'a>) {
        if !self.found {
            walk::walk_expression(self, expr);
        }
    }

    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        if !call.optional && call.callee.is_specific_id("eval") {
            self.found = true;
        } else {
            walk::walk_call_expression(self, call);
        }
    }

    fn visit_function(&mut self, _: &Function<'a>, _: ScopeFlags) {}

    fn visit_arrow_function_expression(&mut self, _: &ArrowFunctionExpression<'a>) {}
}
