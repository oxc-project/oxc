use oxc_diagnostics::Diagnostics;
use oxc_span::Span;

use super::program::CompileOutput;

pub(crate) type ProgramResult<'a> =
    Result<(Option<Box<CompileOutput<'a>>>, FileDiagnostics), FileDiagnostics>;

impl<'a> From<ProgramResult<'a>> for CompileResult<'a> {
    fn from(result: ProgramResult<'a>) -> Self {
        let render =
            |file: FileDiagnostics| file.into_iter().map(FileDiagnostic::into_oxc).collect();
        match result {
            Ok((output, diagnostics)) => Self::Success { output, diagnostics: render(diagnostics) },
            Err(diagnostics) => Self::Fatal { diagnostics: render(diagnostics) },
        }
    }
}
use crate::diagnostics::{FileDiagnostic, FileDiagnostics};
use crate::react_compiler_hir::ReactFunctionType;

/// Main result type returned by the compile function.
#[must_use]
pub enum CompileResult<'a> {
    /// Compilation succeeded (or no functions needed compilation).
    /// `output` is None if no changes are to be made to the program — always so
    /// in lint output mode.
    Success {
        output: Option<Box<CompileOutput<'a>>>,
        /// Errors and warnings accumulated during compilation.
        diagnostics: Diagnostics,
    },
    /// Compilation was aborted because `panicThreshold` dictates that the
    /// diagnostics should be surfaced as a fatal error.
    Fatal { diagnostics: Diagnostics },
}

/// The outcome of a React Compiler candidate in the original source.
#[derive(Debug)]
pub struct FunctionCompilationOutcome {
    pub span: Span,
    pub kind: FunctionCompilationOutcomeKind,
    pub reason: Option<String>,
    pub memo_slots: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FunctionCompilationOutcomeKind {
    Compiled,
    Bailout,
    Skipped,
    OptedOut,
    Analyzed,
}

pub enum FunctionCompile<'a> {
    Compiled(CodegenFunction<'a>),
    Skipped(&'static str),
    Analyzed,
}

/// Codegen output for a single compiled function.
///
/// Stage 2: the generated AST fields are now arena-allocated oxc nodes (lifetime
/// `'a`) instead of the former Babel-shaped `Identifier`/`PatternLike`/
/// `BlockStatement`. This is the type the back-end (`codegen_function`) produces
/// and the pipeline threads up to `compile_program`.
#[derive(Debug)]
pub struct CodegenFunction<'a> {
    pub span: Option<Span>,
    pub id: Option<oxc_ast::ast::BindingIdentifier<'a>>,
    pub params: oxc_allocator::Box<'a, oxc_ast::ast::FormalParameters<'a>>,
    pub body: oxc_allocator::Box<'a, oxc_ast::ast::FunctionBody<'a>>,
    pub generator: bool,
    pub is_async: bool,
    pub memo_slots_used: u32,
    pub outlined: Vec<OutlinedFunction<'a>>,
}

/// An outlined function extracted during compilation.
#[derive(Debug)]
pub struct OutlinedFunction<'a> {
    pub func: CodegenFunction<'a>,
    pub fn_type: Option<ReactFunctionType>,
}
