use oxc_allocator::Allocator;
use oxc_ast::ast::*;
use oxc_semantic::{Scoping, SemanticBuilder};

use crate::{
    CompressOptions, ReusableTraverseCtx, compression_pass,
    peephole::{Normalize, NormalizeOptions},
    state::{CompressionMode, MinifierState},
};

pub struct Compressor<'a> {
    allocator: &'a Allocator,
}

impl<'a> Compressor<'a> {
    pub fn new(allocator: &'a Allocator) -> Self {
        Self { allocator }
    }

    /// Full minify: removes dead code and applies size-reducing transforms.
    /// For tree-shaking only, see [`Self::dead_code_elimination`].
    pub fn build(self, program: &mut Program<'a>, options: CompressOptions) {
        let scoping = SemanticBuilder::new().build(program).semantic.into_scoping();
        self.build_with_scoping(program, scoping, options);
    }

    /// Returns total number of iterations ran.
    ///
    /// # Precondition
    ///
    /// `scoping` must be consistent with `program` in the resolved-reference
    /// domain: every resolved `IdentifierReference` in `program` must be present
    /// in its symbol's resolved-references list, and no list may contain a
    /// `ReferenceId` whose node is absent from `program`. The compressor refreshes
    /// scoping *incrementally* — it only prunes references for nodes it drops, and
    /// no longer rebuilds liveness from scratch each pass — so a caller that
    /// mutated `program` after building `scoping` must reflect those edits in
    /// `scoping`. Stale *extra* references cause missed optimizations (output stays
    /// correct); an *added* reference that was never recorded can cause incorrect
    /// output. In-repo callers satisfy this by rebuilding a fresh `Scoping`
    /// immediately before calling this — e.g. `crates/oxc/src/compiler.rs`
    /// rebuilds scoping before compress/DCE whenever `ReplaceGlobalDefines`
    /// reports a change.
    pub fn build_with_scoping(
        self,
        program: &mut Program<'a>,
        scoping: Scoping,
        options: CompressOptions,
    ) -> u8 {
        let max_iterations = options.max_iterations;
        let state =
            MinifierState::new(program, options, CompressionMode::Full, &scoping, self.allocator);
        let mut ctx = ReusableTraverseCtx::new(state, scoping, self.allocator);
        let normalize_options = NormalizeOptions {
            convert_while_to_fors: true,
            convert_const_to_let: true,
            remove_unnecessary_use_strict: true,
        };
        Normalize::new(normalize_options).build(program, &mut ctx);
        Self::run_in_loop(max_iterations, program, &mut ctx)
    }

    /// Tree-shaking only: removes dead and unused code, but does not otherwise
    /// shrink the output like [`Self::build`]. Rolldown runs this on its own.
    pub fn dead_code_elimination(self, program: &mut Program<'a>, options: CompressOptions) -> u8 {
        let scoping = SemanticBuilder::new().build(program).semantic.into_scoping();
        self.dead_code_elimination_with_scoping(program, scoping, options)
    }

    /// Returns total number of iterations ran.
    ///
    /// # Precondition
    ///
    /// Same incoming-`scoping` consistency requirement as
    /// [`Self::build_with_scoping`] — see its docs.
    pub fn dead_code_elimination_with_scoping(
        self,
        program: &mut Program<'a>,
        scoping: Scoping,
        options: CompressOptions,
    ) -> u8 {
        self.run_dead_code_elimination(program, scoping, options).1
    }

    /// Like [`Self::dead_code_elimination_with_scoping`], but returns the `Scoping` so that the
    /// caller does not have to build it again.
    ///
    /// For JavaScript, the returned `Scoping` agrees with `program` on every binding, resolved
    /// reference and unresolved reference, and on the parent and strictness of every scope.
    /// TypeScript syntax has to be transformed first: a type or an enum that is left alone in a
    /// block keeps its binding in the scope of the removed block. The returned `Scoping` differs
    /// from a newly built one in these ways:
    ///
    /// - The entries of removed symbols, references and scopes stay in their tables, so
    ///   `Scoping::symbol_ids` also yields symbols that are not bound in any scope.
    /// - The declaration, span and redeclarations of a symbol can be those of a removed node, for
    ///   example when an unreachable `var` with an initializer is replaced by a bare one.
    /// - The references created here have `NodeId::DUMMY` as their `Reference::node_id`.
    /// - The identifier in `export default (a)` does not have `ReferenceFlags::Type`.
    /// - In `catch (e) { var e }`, a `var` that is kept only for its hoisting is bound to the
    ///   enclosing `var` symbol, not to an unused catch parameter.
    /// - Code that was in a removed class can become sloppy mode code, where the name of a function
    ///   in a block is hoisted. References to that name outside the block keep the symbol they had.
    ///
    /// # Precondition
    ///
    /// `scoping` must agree with `program` as a newly built one does, on bindings, unresolved
    /// references and scopes too. This is stricter than for [`Self::build_with_scoping`]: a run that
    /// changes nothing returns `scoping` as it is, and debug builds panic if it is stale.
    pub fn dead_code_elimination_returning_scoping(
        self,
        program: &mut Program<'a>,
        scoping: Scoping,
        options: CompressOptions,
    ) -> Scoping {
        let (mut ctx, _) = self.run_dead_code_elimination(program, scoping, options);
        ctx.get_mut().prune_scoping(program);
        ctx.into_scoping()
    }

    fn run_dead_code_elimination(
        self,
        program: &mut Program<'a>,
        scoping: Scoping,
        options: CompressOptions,
    ) -> (ReusableTraverseCtx<'a>, u8) {
        let max_iterations = options.max_iterations;
        let state = MinifierState::new(
            program,
            options,
            CompressionMode::TreeShakeOnly,
            &scoping,
            self.allocator,
        );
        let mut ctx = ReusableTraverseCtx::new(state, scoping, self.allocator);
        let normalize_options = NormalizeOptions {
            convert_while_to_fors: false,
            convert_const_to_let: false,
            remove_unnecessary_use_strict: false,
        };
        Normalize::new(normalize_options).build(program, &mut ctx);
        let iterations = Self::run_in_loop(max_iterations, program, &mut ctx);
        (ctx, iterations)
    }

    /// Fixed-point iteration loop for peephole optimizations.
    fn run_in_loop(
        max_iterations: Option<u8>,
        program: &mut Program<'a>,
        ctx: &mut ReusableTraverseCtx<'a>,
    ) -> u8 {
        let mut iteration = 0u8;
        // Consume the drops Normalize recorded (`void x` -> `void 0`,
        // drop_console), so pass 1 already observes the pruned reference
        // counts and Normalize's drops cost no extra peephole pass. Normalize
        // also registered function declarations and exports, so post-flush
        // analysis makes source-level dead cycles (`function f() { f() }`)
        // visible to pass 1. Ignore the result because pass 1 runs
        // unconditionally and consumes any newly dead functions.
        compression_pass::finish_normalize_pass(program, ctx.get_mut());
        ctx.get_mut().state.apply_comment_moves(&program.comments, /* normalize */ true);
        loop {
            let outcome = compression_pass::run_peephole_pass(program, ctx);
            if !outcome.needs_another_pass {
                break;
            }
            if let Some(max) = max_iterations {
                if iteration >= max {
                    break;
                }
            } else if iteration > 10 {
                debug_assert!(false, "Ran loop more than 10 times.");
                break;
            }
            iteration += 1;
        }
        ctx.get_mut().state.apply_comment_moves(&program.comments, /* normalize */ false);
        ctx.get_mut().state.preserved_comments.apply(program);
        iteration
    }
}
