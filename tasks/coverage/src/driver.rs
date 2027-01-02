use std::{ops::ControlFlow, path::PathBuf};

use rustc_hash::FxHashSet;

use oxc::{
    CompilerInterface,
    allocator::Allocator,
    ast::{
        AstKind, Comment,
        ast::{Program, RegExpLiteral, TemplateLiteral},
    },
    ast_visit::{Visit, walk},
    codegen::{CodegenOptions, CodegenReturn},
    diagnostics::{Diagnostics, OxcDiagnostic},
    minifier::CompressOptions,
    parser::{ParseOptions, ParserReturn, Source},
    regular_expression::{ConstructorParser, LiteralParser, Options},
    semantic::SemanticBuilderReturn,
    span::{ContentEq, ModuleKind, SourceType, Span},
    syntax::node::NodeId,
    transformer::{TransformOptions, TransformerReturn},
};
use oxc_tasks_transform_checker::{check_semantic_after_transform, check_semantic_ids};

use crate::TestResult;

#[expect(clippy::struct_excessive_bools)]
#[derive(Default)]
pub struct Driver {
    pub path: PathBuf,
    // options
    pub transform: Option<TransformOptions>,
    pub compress: Option<CompressOptions>,
    pub remove_whitespace: bool,
    pub codegen: bool,
    pub check_semantic: bool,
    pub allow_return_outside_function: bool,
    // results
    pub fatal_error: bool,
    pub errors: Diagnostics,
    pub printed: Option<String>,
    pub source_type: Option<SourceType>,
}

impl CompilerInterface for Driver {
    fn parse_options(&self) -> ParseOptions {
        ParseOptions {
            parse_regular_expression: true,
            allow_return_outside_function: self.allow_return_outside_function,
            ..ParseOptions::default()
        }
    }

    fn transform_options(&self) -> Option<&TransformOptions> {
        self.transform.as_ref()
    }

    fn build_semantic_nodes(&self) -> bool {
        // The coverage checks read `Semantic::nodes()` (e.g. `nodes().program()`).
        true
    }

    fn compress_options(&self) -> Option<CompressOptions> {
        self.compress.clone()
    }

    fn codegen_options(&self) -> Option<CodegenOptions> {
        self.codegen.then(|| {
            if self.remove_whitespace {
                CodegenOptions::minify()
            } else {
                CodegenOptions::default()
            }
        })
    }

    fn handle_errors(&mut self, errors: Diagnostics) {
        self.errors.extend(errors);
    }

    fn after_parse(&mut self, parser_return: &mut ParserReturn) -> ControlFlow<()> {
        let ParserReturn { program, fatal_error, diagnostics, .. } = parser_return;
        self.fatal_error = *fatal_error;
        self.source_type = Some(program.source_type);
        self.check_ast_nodes(program, diagnostics.is_empty() && !*fatal_error);
        if self.check_comments(&program.comments) {
            return ControlFlow::Break(());
        }
        if (diagnostics.is_empty() || !*fatal_error) && program.source_type.is_unambiguous() {
            self.errors.push(OxcDiagnostic::error("SourceType must not be unambiguous."));
        }
        // Make sure serialization doesn't crash; also for code coverage.
        program.to_estree_json_with_fixes(true, false);
        ControlFlow::Continue(())
    }

    fn after_semantic(&mut self, ret: &mut SemanticBuilderReturn) -> ControlFlow<()> {
        if self.check_semantic {
            let program = ret.semantic.nodes().program();
            if let Some(errors) = check_semantic_ids(program) {
                self.errors.extend(errors);
                return ControlFlow::Break(());
            }
        }
        ControlFlow::Continue(())
    }

    fn after_transform(
        &mut self,
        program: &mut Program<'_>,
        transformer_return: &mut TransformerReturn,
    ) -> ControlFlow<()> {
        if self.check_semantic
            && let Some(errors) =
                check_semantic_after_transform(&transformer_return.scoping, program)
        {
            self.errors.extend(errors);
            return ControlFlow::Break(());
        }
        ControlFlow::Continue(())
    }

    fn after_codegen(&mut self, ret: CodegenReturn<'_>) {
        self.printed = Some(ret.code);
    }
}

impl Driver {
    pub fn errors(&mut self) -> Vec<OxcDiagnostic> {
        std::mem::take(&mut self.errors)
    }

    pub fn idempotency(
        mut self,
        case: &'static str,
        source_text: &str,
        source_type: SourceType,
    ) -> TestResult {
        self.run(source_text, source_type);
        if self.fatal_error || self.errors.has_errors() {
            return TestResult::Skipped("Input failed compilation");
        }
        let Some(first) = self.printed.take() else {
            return TestResult::Skipped("Compilation stopped before code generation");
        };
        let source_type = if self.transform.is_some() {
            // Transformed output must reparse as JavaScript without JSX or TypeScript syntax.
            match source_type.module_kind() {
                ModuleKind::Module => SourceType::mjs(),
                ModuleKind::Script => SourceType::script(),
                ModuleKind::Unambiguous => SourceType::unambiguous(),
                ModuleKind::CommonJS => SourceType::cjs(),
            }
        } else {
            self.source_type.unwrap_or(source_type)
        };
        self.errors.clear();
        self.run(&first, source_type);
        if let Some(error) = self.errors.errors().next() {
            return TestResult::GenericError("Second pass", error.to_string());
        }
        let Some(second) = self.printed else {
            return TestResult::GenericError("Second pass", "No output".to_owned());
        };
        if first == second { TestResult::Passed } else { TestResult::Mismatch(case, first, second) }
    }

    pub fn run(&mut self, source_text: &str, source_type: SourceType) {
        let path = self.path.clone();
        let allocator = Allocator::default();
        let source = Source::from_str(source_text, source_type, &allocator);
        self.compile_source(source, &path);
    }

    fn check_comments(&mut self, comments: &[Comment]) -> bool {
        let mut uniq: FxHashSet<Span> = FxHashSet::default();
        for comment in comments {
            if !uniq.insert(comment.span) {
                self.errors
                    .push(OxcDiagnostic::error("Duplicate Comment").with_label(comment.span));
                return true;
            }
        }
        false
    }

    fn check_ast_nodes(&mut self, program: &Program<'_>, check_template_cooked_values: bool) {
        CheckASTNodes::new(self, program.source_text, check_template_cooked_values).check(program);
    }
}

struct CheckASTNodes<'a> {
    driver: &'a mut Driver,
    source_text: &'a str,
    allocator: Allocator,
    node_ids: FxHashSet<NodeId>,
    check_template_cooked_values: bool,
}

impl<'a> CheckASTNodes<'a> {
    fn new(
        driver: &'a mut Driver,
        source_text: &'a str,
        check_template_cooked_values: bool,
    ) -> Self {
        Self {
            driver,
            source_text,
            allocator: Allocator::default(),
            node_ids: FxHashSet::default(),
            check_template_cooked_values,
        }
    }

    fn check(&mut self, program: &Program<'a>) {
        self.visit_program(program);
        // Comments are not included in the AST walk, and their parser owners must be in the AST.
        for comment in &program.comments {
            self.visit_span(&comment.span);
            assert!(
                comment.node_id.get().is_some_and(|id| self.node_ids.contains(&id)),
                "Comment owner is not in the AST: {:?} in {}",
                comment.span.source_text(self.source_text),
                self.driver.path.display()
            );
        }
    }
}

impl<'a> Visit<'a> for CheckASTNodes<'a> {
    fn visit_template_literal(&mut self, template: &TemplateLiteral<'a>) {
        walk::walk_template_literal(self, template);
        if self.check_template_cooked_values
            && template.expressions.is_empty()
            && let [quasi] = template.quasis.as_slice()
            && quasi.value.cooked.is_none()
        {
            // Tagged templates can contain NotEscapeSequence, but a standalone
            // constructor argument needs a string value from an untagged template.
            let raw = template.span.source_text(self.source_text);
            assert!(
                ConstructorParser::new(&self.allocator, raw, None, Options::default())
                    .parse()
                    .is_err(),
                "RegExp constructor accepted a template without a cooked value: {raw:?}"
            );
        }
    }

    fn enter_node(&mut self, kind: AstKind<'a>) {
        let id = kind.node_id();
        // These are AST invariants, including for recovered syntax errors.
        // Reporting them as diagnostics would let negative fixtures hide a failure.
        assert_eq!(
            id == NodeId::ROOT,
            matches!(kind, AstKind::Program(_)),
            "Only Program may have parser node ID zero: {kind:?}"
        );
        assert!(self.node_ids.insert(id), "Duplicate parser node ID: {kind:?}");
    }

    fn visit_span(&mut self, span: &Span) {
        assert!(span.start <= span.end, "Invalid span: {span:?}");
    }

    /// Idempotency test for printing regular expressions.
    fn visit_reg_exp_literal(&mut self, literal: &RegExpLiteral<'a>) {
        walk::walk_reg_exp_literal(self, literal);

        let Some(pattern) = &literal.regex.pattern.pattern else {
            return;
        };
        let printed1 = pattern.to_string();
        let flags = literal.regex.flags.to_inline_string();
        match LiteralParser::new(&self.allocator, &printed1, Some(&flags), Options::default())
            .parse()
        {
            Ok(pattern2) => {
                let printed2 = pattern2.to_string();
                if !pattern2.content_eq(pattern) {
                    self.driver.errors.push(OxcDiagnostic::error(format!(
                        "Regular Expression content mismatch for `{}`: `{pattern}` == `{pattern2}`",
                        literal.span.source_text(self.source_text)
                    )));
                }
                if printed1 != printed2 {
                    self.driver.errors.push(OxcDiagnostic::error(format!(
                        "Regular Expression mismatch: {printed1} {printed2}"
                    )));
                }
            }
            Err(error) => {
                self.driver.errors.push(OxcDiagnostic::error(format!(
                    "Failed to re-parse `{}`, printed as `/{printed1}/{flags}`, {error}",
                    literal.span.source_text(self.source_text),
                )));
            }
        }
    }
}
