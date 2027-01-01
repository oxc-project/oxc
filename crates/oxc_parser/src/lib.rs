//! Oxc Parser for JavaScript and TypeScript
//!
//! Oxc's [`Parser`] has full support for
//! - The latest stable ECMAScript syntax
//! - TypeScript
//! - JSX and TSX
//! - [Stage 3 Decorators](https://github.com/tc39/proposal-decorator-metadata)
//!
//! # Usage
//!
//! The parser has a minimal API with three inputs (a [memory arena](oxc_allocator::Allocator), a
//! source string, and a [`SourceType`]) and one return struct (a [ParserReturn]).
//! Create a [`Source`] from the inputs, and call [`Source::parse`].
//!
//! ```rust,ignore
//! let parser_return = Source::from_str(&source_text, source_type, &allocator).parse();
//! ```
//!
//! # Abstract Syntax Tree (AST)
//! Oxc's AST is located in a separate [`oxc_ast`] crate. You can find type definitions for AST
//! nodes [here][`oxc_ast::ast`].
//!
//! # Performance
//!
//! The following optimization techniques are used:
//! * AST is allocated in a memory arena ([oxc_allocator](https://docs.rs/oxc_allocator)) for fast AST drop
//! * [`oxc_span::Span`] offsets uses `u32` instead of `usize`
//! * Scope binding, symbol resolution and complicated syntax errors are not done in the parser,
//! they are delegated to the [semantic analyzer](https://docs.rs/oxc_semantic)
//!
//! <div class="warning">
//! Because [`oxc_span::Span`] uses `u32` instead of `usize`, Oxc can only parse files up
//! to 4 GiB in size. This shouldn't be a limitation in almost all cases.
//! </div>
//!
//! # Examples
//!
//! <https://github.com/oxc-project/oxc/blob/main/crates/oxc_parser/examples/parser.rs>
//!
//! ```rust,ignore
#![doc = include_str!("../examples/parser.rs")]
//! ```
//!
//! ### Parsing TSX
//! ```rust,ignore
#![doc = include_str!("../examples/parser_tsx.rs")]
//! ```
//!
//! # Visitor
//!
//! See [`Visit`](http://docs.rs/oxc_ast_visit) and [`VisitMut`](http://docs.rs/oxc_ast_visit).
//!
//! # Visiting without a visitor
//!
//! For ad-hoc tasks, the semantic analyzer can be used to get a parent pointing tree with untyped nodes,
//! the nodes can be iterated through a sequential loop.
//!
//! ```rust,ignore
//! for node in semantic.nodes().iter() {
//!     match node.kind() {
//!         // check node
//!     }
//! }
//! ```
//!
//! See [full linter example](https://github.com/Boshen/oxc/blob/ab2ef4f89ba3ca50c68abb2ca43e36b7793f3673/crates/oxc_linter/examples/linter.rs#L38-L39)

use std::any::Any;

mod ast_builder;
#[cfg(debug_assertions)]
mod check_pointers;
mod comment_attachment;
pub mod config;
mod context;
mod cursor;
mod error_handler;
mod list;
mod modifiers;
mod module_record;
mod source;
mod state;
mod top_level_await;

mod js;
mod jsx;
mod ts;

mod diagnostics;

#[cfg(debug_assertions)]
mod generated {
    mod check_pointers;
}

// Expose lexer only in benchmarks
#[cfg(not(feature = "benchmarking"))]
mod lexer;
#[cfg(feature = "benchmarking")]
#[doc(hidden)]
pub mod lexer;

use oxc_allocator::{Allocator, ArenaBox, ArenaVec, Dummy, GetAllocator};
use oxc_ast::{
    ast::{Expression, Program},
    builder::GetAstBuilder,
};
use oxc_data_structures::brands::{BrandOrigin, BrandScope, Unbranded};
use oxc_diagnostics::Diagnostics;
use oxc_span::{SourceType, Span};
use oxc_syntax::{module_record::ModuleRecord, node::NodeIdCounter};

use crate::{
    ast_builder::ParserAstBuilder,
    comment_attachment::CommentAttacher,
    config::{NoTokensParserConfig, ParserConfig, RuntimeParserConfig, TokensParserConfig},
    context::{Context, StatementContext},
    diagnostics::ParserDiagnostic,
    error_handler::FatalError,
    lexer::Lexer,
    module_record::ModuleRecordBuilder,
    source::ValidSource,
    state::ParserState,
};
pub use crate::{
    lexer::{Kind, Token},
    source::{Source, SourceFileError},
};

/// Maximum length of source which can be parsed (in bytes).
/// ~4 GiB on 64-bit systems, ~2 GiB on 32-bit systems.
//
// Length is constrained by 2 factors:
// 1. `Span`'s `start` and `end` are `u32`s, which limits length to `u32::MAX` bytes.
// 2. Rust's allocator APIs limit allocations to `isize::MAX`.
//    https://doc.rust-lang.org/std/alloc/struct.Layout.html#method.from_size_align
//
// The limit is 256 bytes below Rust's limit:
//
// 1. `oxc_lexer` will require source text to be followed by 64 bytes of padding.
//    This means *padded* length can fit in a `u32`.
//    256 instead of 64 to leave headroom, in case the padding requirement expands in future.
// 2. Counts of tokens, comments and errors are all bounded by source length plus a small constant,
//    so they can be stored as `u32`s without any possibility of overflow.
// 3. No real `Span` can have `start` or `end` of `u32::MAX`, so such a `Span` can be used as a sentinel.
//    `oxc_transformer`'s styled-components plugin relies on this.
// 4. Source is allocated in the arena, which adds the overhead of the allocator's chunk footer
//    (metadata). The total allocation still needs to be below the system limit.
const MAX_LEN: usize = cfg_select! {
    target_pointer_width = "64" => u32::MAX as usize - PADDING_HEADROOM,
    _ => isize::MAX as usize - PADDING_HEADROOM,
};

const PADDING_HEADROOM: usize = 256;
const _: () = assert!(PADDING_HEADROOM >= Source::PADDING);

static MAX_LEN_ERROR: &str = cfg_select! {
    target_pointer_width = "64" => "Source length exceeds 4 GiB limit",
    _ => "Source length exceeds 2 GiB limit",
};

/// Return value of [`Parser::parse`] and [`Source::parse`], consisting of AST, errors and comments.
///
/// ## AST Validity
///
/// [`program`] will always contain a structurally valid AST, even if there are syntax errors.
/// However, the AST may be semantically invalid. To ensure a valid AST,
/// 1. Check that [`diagnostics`] is empty
/// 2. Run semantic analysis with [syntax error checking
///    enabled](https://docs.rs/oxc_semantic/latest/oxc_semantic/struct.SemanticBuilder.html#method.with_check_syntax_error)
///
/// ## Errors
///
/// Oxc's [`Parser`] is able to recover from some syntax errors and continue parsing.
/// When this happens:
///
/// 1. [`diagnostics`] will be non-empty
/// 2. [`program`] will contain a full AST
/// 3. [`fatal_error`] will be false
///
/// When the parser cannot recover, it will abort and terminate parsing early.
/// [`program`] will be empty and [`fatal_error`] will be `true`.
///
/// [`program`]: ParserReturn::program
/// [`diagnostics`]: ParserReturn::diagnostics
/// [`fatal_error`]: ParserReturn::fatal_error
#[non_exhaustive]
pub struct ParserReturn<'a> {
    /// The parsed AST.
    ///
    /// Will be empty (e.g. no statements, directives, etc) if the parser encountered a fatal error.
    ///
    /// Every node has a unique node ID within this AST. Program has ID zero;
    /// other IDs follow construction order and may have gaps from discarded nodes.
    /// [`Program::next_node_id`] is set past the highest ID allocated during parsing.
    /// Semantic analysis replaces these with its own dense node IDs.
    ///
    /// Every comment in [`Program::comments`] is assigned an owning node in this AST, with a
    /// [`CommentPlacement`](oxc_ast::CommentPlacement) relative to it. Within the deepest node
    /// containing it, a comment trails the child before it if it is at the end of that child's
    /// line, and otherwise leads the child after it. If only one of those children is adjacent,
    /// it is assigned to that one, and if neither is, it is dangling in that node. Annotation
    /// comments lead the call or function they apply to. Comments are dangling in Program after a
    /// fatal error.
    ///
    /// ## Validity
    /// It is possible for the AST to be present and semantically invalid. This will happen if
    /// 1. The [`Parser`] encounters a recoverable syntax error
    /// 2. The logic for checking the violation is in the semantic analyzer
    ///
    /// To ensure a valid AST, check that [`diagnostics`](ParserReturn::diagnostics) is empty. Then, run
    /// semantic analysis with syntax error checking enabled.
    pub program: Program<'a>,

    /// The [module record](https://tc39.es/ecma262/#sec-abstract-module-records) when
    /// [`ParseOptions::build_module_record`] is enabled, even for files without module syntax.
    /// Defaults to `None`.
    pub module_record: Option<ModuleRecord<'a>>,

    /// Syntax errors encountered while parsing.
    ///
    /// This list is not comprehensive. Oxc offloads more-expensive checks to [semantic
    /// analysis](https://docs.rs/oxc_semantic), which can be enabled using
    /// [`SemanticBuilder::with_check_syntax_error`](https://docs.rs/oxc_semantic/latest/oxc_semantic/struct.SemanticBuilder.html#method.with_check_syntax_error).
    pub diagnostics: Diagnostics,

    /// Irregular whitespaces for `Oxlint`
    pub irregular_whitespaces: Box<[Span]>,

    /// Lexed tokens in source order.
    ///
    /// Tokens are only collected when tokens are enabled in [`ParserConfig`].
    pub tokens: ArenaVec<'a, Token>,

    /// Whether the parser encountered a fatal error and terminated early.
    ///
    /// If `false`, either parsing was successful, or parsing was able to recover from a syntax error.
    /// [`diagnostics`] may still contain errors, indicating that the program is not syntactically valid,
    /// but parser was able to recover enough to produce an AST.
    ///
    /// If `true`, parser was unable to parse the source.
    /// [`program`] will be empty and [`diagnostics`] will contain at least one error.
    ///
    /// [`program`]: ParserReturn::program
    /// [`diagnostics`]: ParserReturn::diagnostics
    pub fatal_error: bool,

    /// Whether the file is [flow](https://flow.org).
    pub is_flow_language: bool,
}

// `ParserReturn` is the output of `ParserImpl::parse`.
// It's created inside a closure, with the closure's `'brand` lifetime.
// `BrandScope::extend_lifetime` changes that lifetime to the lifetime of the allocator
// and source text.
// That's only allowed for types which implement `Unbranded`.
//
// SAFETY: `ParserReturn` meets `Unbranded`'s contract.
// - It doesn't name `BrandOrigin` or `Brand`, or any type which does. In this crate,
//   those types are `LexerSource` and `SourcePosition`, and the types which contain them
//   (`Lexer`, `LexerCheckpoint`, `ParserCheckpoint`, `ParserState`, `ParserImpl`).
// - It doesn't contain a `dyn Trait + 'a`.
// - Its lifetime is the lifetime of the arena. Nothing uses it as a brand.
unsafe impl Unbranded for ParserReturn<'_> {
    type WithLifetime<'a> = ParserReturn<'a>;
}

/// Automatic rewind allowance per byte of source, on top of
/// [`ParseOptions::rewind_limit`].
///
/// Legitimate reparsing stays far below this. Reparsing an unambiguous source
/// as a module rewinds over about its whole length, and the most rewinding
/// seen in the conformance suites is 15 times the source length.
const REWIND_LIMIT_PER_SOURCE_BYTE: u64 = 64;

/// Default for [`ParseOptions::rewind_limit`].
pub const DEFAULT_REWIND_LIMIT: u64 = 512 * 1024;

/// Parse options
///
/// You may provide options using [`Source::parse_with_options`].
#[derive(Debug, Clone, Copy)]
pub struct ParseOptions {
    /// Whether to parse regular expressions or not.
    ///
    /// Default: `false`
    #[cfg(feature = "regular_expression")]
    pub parse_regular_expression: bool,

    /// Allow [`return`] statements outside of functions.
    ///
    /// By default, a return statement at the top level raises an error (`false`).
    ///
    /// Default: `false`
    ///
    /// [`return`]: oxc_ast::ast::ReturnStatement
    pub allow_return_outside_function: bool,

    /// Emit [`ParenthesizedExpression`]s and [`TSParenthesizedType`] in AST.
    ///
    /// If this option is `true`, parenthesized expressions are represented by
    /// (non-standard) [`ParenthesizedExpression`] and [`TSParenthesizedType`] nodes
    /// that have a single `expression` property containing the expression inside parentheses.
    ///
    /// Default: `true`
    ///
    /// [`ParenthesizedExpression`]: oxc_ast::ast::ParenthesizedExpression
    /// [`TSParenthesizedType`]: oxc_ast::ast::TSParenthesizedType
    pub preserve_parens: bool,

    /// Allow V8 runtime calls in the AST.
    /// See: [V8's Parser::ParseV8Intrinsic](https://chromium.googlesource.com/v8/v8/+/35a14c75e397302655d7b3fbe648f9490ae84b7d/src/parsing/parser.cc#4811).
    ///
    /// Default: `false`
    ///
    /// [`V8IntrinsicExpression`]: oxc_ast::ast::V8IntrinsicExpression
    pub allow_v8_intrinsics: bool,

    /// Precompute hashes for identifier names (`Ident`s) in the AST.
    ///
    /// Precomputed hashes speed up `Ident`-keyed hash map operations in semantic analysis
    /// and later compilation stages, at a small cost to parsing speed.
    ///
    /// Only disable this for parse-only pipelines that never rely on `Ident` hashing, such as
    /// parse + serialize or formatting. Unhashed `Ident`s do not compare equal to hashed ones,
    /// so semantic analysis and anything else relying on `Ident` hashing must not run on an AST
    /// parsed with this option disabled.
    ///
    /// Default: `true`
    pub enable_ident_hashes: bool,

    /// Build import/export metadata in [`ParserReturn::module_record`].
    ///
    /// When disabled, [`ParserReturn::module_record`] is `None`. Module detection and
    /// syntax errors, including duplicate exports, are independent of this option.
    ///
    /// Default: `false`
    pub build_module_record: bool,

    /// Additional number of source bytes the parser may rewind over, on top of an
    /// automatic allowance of 64 bytes per byte of source.
    ///
    /// Parsing TypeScript sometimes requires trying an interpretation, then rewinding
    /// and trying another. Nested input can multiply those attempts, so the total
    /// distance of all rewinds is capped: at `64 × source length + rewind_limit`
    /// bytes, parsing ends with a fatal error. This bounds the time and memory any
    /// input can cost, including inputs crafted to make speculation explode.
    ///
    /// Ordinary code rewinds little: far below this limit. Set to `u64::MAX` to
    /// disable the limit.
    ///
    /// Default: `512 * 1024` (512 KiB)
    pub rewind_limit: u64,
}

impl Default for ParseOptions {
    fn default() -> Self {
        Self {
            #[cfg(feature = "regular_expression")]
            parse_regular_expression: false,
            allow_return_outside_function: false,
            preserve_parens: true,
            allow_v8_intrinsics: false,
            enable_ident_hashes: true,
            build_module_record: false,
            rewind_limit: DEFAULT_REWIND_LIMIT,
        }
    }
}

/// Recursive Descent Parser for ECMAScript and TypeScript
///
/// See [`Parser::parse`] for entry function.
pub struct Parser<'a, C: ParserConfig = NoTokensParserConfig> {
    allocator: &'a Allocator,
    source_text: &'a str,
    source_type: SourceType,
    options: ParseOptions,
    config: C,
}

impl<'a> Parser<'a> {
    /// Create a new [`Parser`]
    ///
    /// `source_text` is parsed in place. It is not copied into `allocator`.
    /// [`Program::source_text`] and strings in the AST refer to `source_text` itself.
    ///
    /// # Parameters
    /// - `allocator`: [Memory arena](oxc_allocator::Allocator) for allocating AST nodes
    /// - `source_text`: Source code to parse
    /// - `source_type`: Source type (e.g. JavaScript, TypeScript, JSX, ESM Module, Script)
    pub fn new(allocator: &'a Allocator, source_text: &'a str, source_type: SourceType) -> Self {
        let options = ParseOptions::default();
        Self { allocator, source_text, source_type, options, config: NoTokensParserConfig }
    }
}

impl<'a, C: ParserConfig> Parser<'a, C> {
    /// Set parse options
    #[must_use]
    pub fn with_options(mut self, options: ParseOptions) -> Self {
        self.options = options;
        self
    }

    /// Set parser config.
    ///
    /// See [`ParserConfig`] for more details.
    #[must_use]
    pub fn with_config<Config: ParserConfig>(self, config: Config) -> Parser<'a, Config> {
        Parser {
            allocator: self.allocator,
            source_text: self.source_text,
            source_type: self.source_type,
            options: self.options,
            config,
        }
    }

    /// Main entry point
    ///
    /// Returns an empty `Program` on unrecoverable error,
    /// Recoverable errors are stored inside `errors`.
    ///
    /// See the [module-level documentation](crate) for examples and more information.
    #[inline]
    pub fn parse(self) -> ParserReturn<'a> {
        let Self { allocator, source_text, source_type, options, config } = self;
        match ValidSource::from_str(source_text, source_type, allocator) {
            Ok(source) => Source::parse_valid_source(source, options, config),
            Err(error) => {
                invalid_parser_return(error, source_type, allocator, options.build_module_record)
            }
        }
    }

    /// Parse a single [`Expression`].
    ///
    /// Every node receives a unique, nonzero node ID. IDs follow construction
    /// order and may have gaps from discarded nodes.
    ///
    /// # Example
    ///
    /// ```rust
    /// use oxc_allocator::Allocator;
    /// use oxc_ast::ast::Expression;
    /// use oxc_parser::Parser;
    /// use oxc_span::SourceType;
    ///
    /// let src = "1 + 2";
    /// let allocator = Allocator::new();
    /// let source_type = SourceType::default();
    ///
    /// let expr: Expression<'_> = Parser::new(&allocator, src, source_type).parse_expression().unwrap();
    /// ```
    ///
    /// # Errors
    /// If the source code being parsed has syntax errors.
    #[inline]
    pub fn parse_expression(self) -> Result<Expression<'a>, Diagnostics> {
        let source = ValidSource::from_str(self.source_text, self.source_type, self.allocator)
            .map_err(ParserDiagnostic::into_diagnostic)?;
        Source::parse_expression_valid_source(source, self.options, self.config)
    }
}

impl<'a> Source<'a> {
    /// Parse this [`Source`], with default [`ParseOptions`].
    ///
    /// Returns an empty `Program` on unrecoverable error.
    /// Recoverable errors are stored inside [`ParserReturn::diagnostics`].
    ///
    /// # Example
    ///
    /// ```
    /// use oxc_allocator::Allocator;
    /// use oxc_parser::Source;
    /// use oxc_span::SourceType;
    ///
    /// let allocator = Allocator::default();
    /// let source = Source::from_str("let x = 1;", SourceType::mjs(), &allocator);
    /// let ret = source.parse();
    /// assert!(ret.diagnostics.is_empty());
    /// assert_eq!(ret.program.body.len(), 1);
    /// ```
    pub fn parse(self) -> ParserReturn<'a> {
        self.parse_with_options(ParseOptions::default())
    }

    /// Parse this [`Source`], with the provided [`ParseOptions`].
    ///
    /// Returns an empty `Program` on unrecoverable error.
    /// Recoverable errors are stored inside [`ParserReturn::diagnostics`].
    pub fn parse_with_options(self, options: ParseOptions) -> ParserReturn<'a> {
        self.parse_with_config(options, NoTokensParserConfig)
    }

    /// Parse this [`Source`], with the provided [`ParseOptions`] and [`ParserConfig`].
    ///
    /// Returns an empty `Program` on unrecoverable error.
    /// Recoverable errors are stored inside [`ParserReturn::diagnostics`].
    ///
    /// See [`ParserConfig`] for more details.
    #[inline]
    pub fn parse_with_config<C: ParserConfig>(
        self,
        options: ParseOptions,
        config: C,
    ) -> ParserReturn<'a> {
        let allocator = self.allocator();
        let source_type = self.source_type();
        match ValidSource::new(self) {
            Ok(source) => Self::parse_valid_source(source, options, config),
            Err(error) => {
                invalid_parser_return(error, source_type, allocator, options.build_module_record)
            }
        }
    }

    /// Parse a [`ValidSource`], with the provided [`ParseOptions`] and [`ParserConfig`].
    ///
    /// [`Source::parse_with_config`] and [`Parser::parse`] both call this.
    //
    // # Implementation note
    //
    // The parser is generic over `C: ParserConfig`. Rust monomorphizes generic functions
    // per consuming crate (the legacy mangled name encodes the instantiating crate's
    // disambiguator, and `share-generics` is off at `opt-level >= 2`).
    // For a parser that's pulled in by ~15 crates in a real workspace, that means ~15 private
    // copies of every parser method in the final cdylib. None of them can be deduped by COMDAT
    // (different names) or fat LTO (slightly different inlining contexts).
    //
    // To avoid that, this method and `parse_expression_valid_source` dispatch via `Any`
    // to a non-generic helper for each of the 3 known configs.
    //
    // - Each helper is non-generic, so it's emitted exactly once in `oxc_parser`'s rlib,
    //   and shared by all consumers.
    // - The helpers are `#[inline(never)]`, to prevent fat LTO from re-inlining the parser body
    //   across the rlib boundary, which would defeat the purpose.
    // - The `Any::is` / `downcast_ref` checks const-fold when `C` is concrete. The trait object
    //   is built from a known concrete type at every monomorphization site, so LLVM devirtualises
    //   the vtable call to `Any::type_id`, and folds the comparison. That leaves
    //   each monomorphization of the dispatch as a single call into the matching helper.
    // - A user-defined `ParserConfig` (rare) falls through to a generic body, which is
    //   monomorphized per consuming crate. That's the same cost the parser had without
    //   this pattern. It's just contained to the rare custom-config case.
    #[inline]
    fn parse_valid_source<C: ParserConfig>(
        source: ValidSource<'a>,
        options: ParseOptions,
        config: C,
    ) -> ParserReturn<'a> {
        let config_any: &dyn Any = &config;
        if config_any.is::<NoTokensParserConfig>() {
            #[inline(never)]
            fn parse(source: ValidSource<'_>, options: ParseOptions) -> ParserReturn<'_> {
                ParserImpl::parse(source, options, NoTokensParserConfig)
            }
            parse(source, options)
        } else if config_any.is::<TokensParserConfig>() {
            #[inline(never)]
            fn parse(source: ValidSource<'_>, options: ParseOptions) -> ParserReturn<'_> {
                ParserImpl::parse(source, options, TokensParserConfig)
            }
            parse(source, options)
        } else if let Some(&config) = config_any.downcast_ref::<RuntimeParserConfig>() {
            #[inline(never)]
            fn parse(
                source: ValidSource<'_>,
                options: ParseOptions,
                config: RuntimeParserConfig,
            ) -> ParserReturn<'_> {
                ParserImpl::parse(source, options, config)
            }
            parse(source, options, config)
        } else {
            // User-defined `ParserConfig`. Generic codegen here, monomorphized per consuming crate.
            // Users using custom configs would need to perform the monomorphization themselves.
            ParserImpl::parse(source, options, config)
        }
    }

    /// Parse a section of this [`Source`], with default [`ParseOptions`].
    ///
    /// This is for files which contain JS/TS code embedded in something else
    /// (e.g. `.vue`, `.svelte`, `.astro`). The section is parsed in place, without copying it.
    ///
    /// The section is the bytes of the source from offset `start` up to (not including) `end`.
    /// It's parsed as `source_type`. The [`SourceType`] of the [`Source`] itself is not used.
    ///
    /// [`Span`]s in the returned AST are relative to the start of the section,
    /// and [`Program::source_text`] is the text of the section only.
    /// Use [`Source::into_str`] to get the text of the whole source, after parsing its sections.
    /// If a section is the whole source, and it's valid UTF-8, [`Source::into_str`] does not
    /// validate the source again.
    ///
    /// Sections must be parsed in the order they appear in the source, and must not overlap.
    /// The ASTs of sections which have been parsed borrow their source text.
    ///
    /// Returns an empty `Program` on unrecoverable error.
    /// Recoverable errors are stored inside [`ParserReturn::diagnostics`].
    /// It's an unrecoverable error if the section is not valid UTF-8, which includes `start`
    /// or `end` not being on a UTF-8 character boundary. The rest of the source does not need
    /// to be valid UTF-8.
    ///
    /// # Example
    ///
    /// ```
    /// use oxc_allocator::Allocator;
    /// use oxc_parser::Source;
    /// use oxc_span::SourceType;
    ///
    /// let allocator = Allocator::default();
    /// let html = "<script>let x = 1;</script><script>let y = 2;</script>";
    /// let mut source = Source::from_str(html, SourceType::mjs(), &allocator);
    ///
    /// let ret1 = source.parse_section(SourceType::mjs(), 8, 18);
    /// assert_eq!(ret1.program.source_text, "let x = 1;");
    ///
    /// let ret2 = source.parse_section(SourceType::ts(), 35, 45);
    /// assert_eq!(ret2.program.source_text, "let y = 2;");
    ///
    /// assert_eq!(source.into_str().unwrap(), html);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if any of:
    ///
    /// - `start > end`.
    /// - `end > self.len()`.
    /// - `start` is before the end of a section which was parsed previously.
    ///
    /// [`Span`]: oxc_span::Span
    pub fn parse_section(
        &mut self,
        source_type: SourceType,
        start: usize,
        end: usize,
    ) -> ParserReturn<'a> {
        self.parse_section_with_options(source_type, start, end, ParseOptions::default())
    }

    /// Parse a section of this [`Source`], with the provided [`ParseOptions`].
    ///
    /// See [`Source::parse_section`] for details.
    ///
    /// # Panics
    ///
    /// Panics in the same circumstances as [`Source::parse_section`].
    pub fn parse_section_with_options(
        &mut self,
        source_type: SourceType,
        start: usize,
        end: usize,
        options: ParseOptions,
    ) -> ParserReturn<'a> {
        self.parse_section_with_config(source_type, start, end, options, NoTokensParserConfig)
    }

    /// Parse a section of this [`Source`], with the provided [`ParseOptions`]
    /// and [`ParserConfig`].
    ///
    /// See [`Source::parse_section`] and [`ParserConfig`] for details.
    ///
    /// # Panics
    ///
    /// Panics in the same circumstances as [`Source::parse_section`].
    #[inline]
    pub fn parse_section_with_config<C: ParserConfig>(
        &mut self,
        source_type: SourceType,
        start: usize,
        end: usize,
        options: ParseOptions,
        config: C,
    ) -> ParserReturn<'a> {
        // SAFETY: `parse_with_config` consumes the section `Source`. The parser and lexer
        // it creates are dropped before it returns, and `SourcePosition`s cannot outlive them,
        // because they're branded. `ParserReturn` contains only references to the section's
        // source text, and offsets into it.
        let ret = unsafe {
            self.with_section(source_type, start, end, |section| {
                section.parse_with_config(options, config)
            })
        };

        // If the section is the whole source, and the parser found it to be valid UTF-8,
        // record that, so `Source::as_str` and `Source::into_str` do not validate it again
        if start == 0 && ret.program.source_text.len() == self.len() {
            // SAFETY: `Program::source_text` is the text of the section if the parser found
            // the section to be valid UTF-8, and is empty if it did not.
            // The section starts at the start of the source, and `Program::source_text`
            // is as long as the source. So either the section is the whole source,
            // and it's valid UTF-8, or the source is empty, which is also valid UTF-8.
            unsafe { self.set_valid_utf8() };
        }

        ret
    }

    /// Parse this [`Source`] as a single [`Expression`], with default [`ParseOptions`].
    ///
    /// Every node receives a unique, nonzero node ID. IDs follow construction
    /// order and may have gaps from discarded nodes.
    ///
    /// # Example
    ///
    /// ```
    /// use oxc_allocator::Allocator;
    /// use oxc_ast::ast::Expression;
    /// use oxc_parser::Source;
    /// use oxc_span::SourceType;
    ///
    /// let allocator = Allocator::default();
    /// let source = Source::from_str("1 + 2", SourceType::default(), &allocator);
    /// let expr: Expression<'_> = source.parse_expression().unwrap();
    /// ```
    ///
    /// # Errors
    ///
    /// Returns `Err` if the source has syntax errors, or is not valid UTF-8.
    pub fn parse_expression(self) -> Result<Expression<'a>, Diagnostics> {
        self.parse_expression_with_options(ParseOptions::default())
    }

    /// Parse an expression for insertion into an existing [`Program`], allocating
    /// IDs from its `next_node_id` counter. A failed parse leaves the counter unchanged.
    ///
    /// # Errors
    ///
    /// Returns `Err` if the source has syntax errors, or is not valid UTF-8.
    pub fn parse_expression_with_node_ids(
        self,
        next_node_id: NodeIdCounter<'_>,
    ) -> Result<Expression<'a>, Diagnostics> {
        let source = ValidSource::new(self).map_err(ParserDiagnostic::into_diagnostic)?;
        ParserImpl::parse_expression(
            source,
            ParseOptions::default(),
            NoTokensParserConfig,
            Some(next_node_id),
        )
    }

    /// Parse this [`Source`] as a single [`Expression`], with the provided [`ParseOptions`].
    ///
    /// # Errors
    ///
    /// Returns `Err` if the source has syntax errors, or is not valid UTF-8.
    pub fn parse_expression_with_options(
        self,
        options: ParseOptions,
    ) -> Result<Expression<'a>, Diagnostics> {
        self.parse_expression_with_config(options, NoTokensParserConfig)
    }

    /// Parse this [`Source`] as a single [`Expression`], with the provided [`ParseOptions`]
    /// and [`ParserConfig`].
    ///
    /// See [`ParserConfig`] for more details.
    ///
    /// # Errors
    ///
    /// Returns `Err` if the source has syntax errors, or is not valid UTF-8.
    #[inline]
    pub fn parse_expression_with_config<C: ParserConfig>(
        self,
        options: ParseOptions,
        config: C,
    ) -> Result<Expression<'a>, Diagnostics> {
        let source = ValidSource::new(self).map_err(ParserDiagnostic::into_diagnostic)?;
        Self::parse_expression_valid_source(source, options, config)
    }

    /// Parse a [`ValidSource`] as a single [`Expression`], with the provided [`ParseOptions`]
    /// and [`ParserConfig`].
    ///
    /// [`Source::parse_expression_with_config`] and [`Parser::parse_expression`] both call this.
    //
    // # Implementation note
    // Dispatches via `Any`, same as `parse_valid_source` does.
    #[inline]
    fn parse_expression_valid_source<C: ParserConfig>(
        source: ValidSource<'a>,
        options: ParseOptions,
        config: C,
    ) -> Result<Expression<'a>, Diagnostics> {
        let config_any: &dyn Any = &config;
        if config_any.is::<NoTokensParserConfig>() {
            #[inline(never)]
            fn parse(
                source: ValidSource<'_>,
                options: ParseOptions,
            ) -> Result<Expression<'_>, Diagnostics> {
                ParserImpl::parse_expression(source, options, NoTokensParserConfig, None)
            }
            parse(source, options)
        } else if config_any.is::<TokensParserConfig>() {
            #[inline(never)]
            fn parse(
                source: ValidSource<'_>,
                options: ParseOptions,
            ) -> Result<Expression<'_>, Diagnostics> {
                ParserImpl::parse_expression(source, options, TokensParserConfig, None)
            }
            parse(source, options)
        } else if let Some(&config) = config_any.downcast_ref::<RuntimeParserConfig>() {
            #[inline(never)]
            fn parse(
                source: ValidSource<'_>,
                options: ParseOptions,
                config: RuntimeParserConfig,
            ) -> Result<Expression<'_>, Diagnostics> {
                ParserImpl::parse_expression(source, options, config, None)
            }
            parse(source, options, config)
        } else {
            ParserImpl::parse_expression(source, options, config, None)
        }
    }
}

/// Implementation of parser.
/// `Parser` is just a public wrapper, the guts of the implementation is in this type.
#[repr(C)]
struct ParserImpl<'a, C: ParserConfig> {
    /// The current parsing token
    token: Token,

    /// The end range of the previous token
    prev_token_end: u32,

    /// Options
    options: ParseOptions,

    pub(crate) lexer: Lexer<'a, C::LexerConfig>,

    /// SourceType: JavaScript or TypeScript, Script or Module, jsx support?
    source_type: SourceType,

    /// Source Code
    source_text: &'a str,

    /// All syntax errors from parser and lexer
    /// Note: favor adding to `Diagnostics` instead of raising Err
    ///
    /// Stored in deferred (unmaterialized) form and materialized once at parse exit.
    errors: Vec<ParserDiagnostic<'a>>,

    /// Errors that are only valid if the file is determined to be a Script (not a Module).
    /// For `ModuleKind::Unambiguous`, we defer ESM-only errors (like top-level await)
    /// until we know whether the file is ESM or Script.
    /// If resolved to Module → discard these errors.
    /// If resolved to Script → emit these errors.
    deferred_script_errors: Vec<ParserDiagnostic<'a>>,

    fatal_error: Option<FatalError<'a>>,

    comment_attacher: CommentAttacher,

    /// Parser state
    state: ParserState<'a>,

    /// Parsing context
    ctx: Context,

    /// Ast builder for creating AST nodes
    ast: ParserAstBuilder<'a>,

    /// Module Record Builder
    module_record_builder: ModuleRecordBuilder<'a>,

    /// Precomputed typescript detection
    is_ts: bool,

    /// Total number of source bytes the parser may rewind over, and the number
    /// it has rewound over so far is `state.rewound_bytes`.
    rewind_limit: u64,
}

impl<'a, C: ParserConfig> ParserImpl<'a, C> {
    /// Create a new [`ParserImpl`].
    ///
    /// `brand_origin` is for the `LexerSource` in the `ParserImpl`'s [`Lexer`] (see [`brands`]).
    ///
    /// [`brands`]: oxc_data_structures::brands
    #[inline]
    #[expect(clippy::needless_pass_by_value)]
    fn new(
        source: ValidSource<'a>,
        options: ParseOptions,
        config: C,
        brand_origin: BrandOrigin<'a>,
    ) -> Self {
        let allocator = source.allocator();
        let source_text = source.source_text();
        let source_type = source.source_type();

        Self {
            options,
            lexer: Lexer::new(&source, config.lexer_config(), brand_origin),
            source_type,
            source_text,
            errors: vec![],
            deferred_script_errors: vec![],
            fatal_error: None,
            token: Token::default(),
            prev_token_end: 0,
            comment_attacher: CommentAttacher::default(),
            state: ParserState::new(allocator),
            ctx: Self::default_context(source_type, options),
            ast: ParserAstBuilder::new(allocator),
            module_record_builder: ModuleRecordBuilder::new(
                allocator,
                source_type,
                options.build_module_record,
            ),
            is_ts: source_type.is_typescript(),
            rewind_limit: (source_text.len() as u64)
                .saturating_mul(REWIND_LIMIT_PER_SOURCE_BYTE)
                .saturating_add(options.rewind_limit),
        }
    }

    /// Main entry point
    ///
    /// Returns an empty `Program` on unrecoverable error,
    /// Recoverable errors are stored inside `errors`.
    fn parse(source: ValidSource<'a>, options: ParseOptions, config: C) -> ParserReturn<'a> {
        #[cfg(debug_assertions)]
        let source_region = check_pointers::SourceRegion::new(&source);

        // The `ParserImpl` is created inside the closure, with the closure's lifetime `'brand`.
        // The closure must accept any `'brand`, so code in it can't treat `'brand` as the same
        // as any other lifetime. That makes `'brand` a brand (see `oxc_data_structures::brands`).
        //
        // `parse_impl` creates the `ParserImpl` and consumes it, all within this one closure.
        // Passing it by value into a 2nd closure would copy the whole `ParserImpl`, which is large.
        let ret = BrandOrigin::scope_within(|brand_origin, brand_scope: BrandScope<'_, 'a>| {
            // `source` is shortened from `'a` to `'brand` here
            let ret = ParserImpl::parse_impl(source, options, config, brand_origin);

            // Change lifetime of the output from `'brand` back to `'a`
            brand_scope.extend_lifetime::<ParserReturn>(ret)
        });

        // Check every pointer in the output points into the arena or the source text
        #[cfg(debug_assertions)]
        source_region.check_parser_return(&ret);

        ret
    }

    /// Parse `source` as a program.
    ///
    /// `brand_origin` is for the `LexerSource` in the `ParserImpl`'s [`Lexer`] (see [`brands`]).
    ///
    /// [`brands`]: oxc_data_structures::brands
    #[inline]
    fn parse_impl(
        source: ValidSource<'a>,
        options: ParseOptions,
        config: C,
        brand_origin: BrandOrigin<'a>,
    ) -> ParserReturn<'a> {
        let mut parser = Self::new(source, options, config, brand_origin);

        let mut program = parser.parse_program();
        let mut has_fatal_error = false;

        // Unambiguous-mode module fallback restores the first parse's fatal error. A
        // rewind-limit failure is sticky and must replace that restored error, while preserving
        // the restored error's `errors_len` so the prefix diagnostics stay unchanged.
        if let Some(span) = parser.state.rewind_limit_exceeded {
            let (errors_len, position) = parser.fatal_error.as_ref().map_or_else(
                || (parser.errors.len(), parser.lexer.offset()),
                |fatal_error| (fatal_error.errors_len, fatal_error.position),
            );
            parser.fatal_error = Some(FatalError {
                error: diagnostics::rewind_limit_exceeded(span),
                errors_len,
                position,
            });
            parser.lexer.advance_to_end();
        }

        if let Some(fatal_error) = parser.fatal_error.take() {
            has_fatal_error = true;
            parser.errors.truncate(fatal_error.errors_len);
            if !parser.lexer.errors.is_empty()
                && parser.cur_kind().is_eof()
                && parser.state.rewind_limit_exceeded.is_none()
            {
                // Noop
            } else {
                parser.error(fatal_error.error);
            }

            program = Program::dummy(parser.allocator());
            program.source_type = parser.source_type;
            program.source_text = parser.source_text;
        }

        parser.check_unfinished_errors();

        if has_fatal_error {
            comment_attachment::attach_comments_to_program(
                &mut parser.lexer.trivia_builder.comments,
            );
        } else {
            parser.attach_remaining_comments(&program);
        }

        let mut is_flow_language = false;
        let mut errors = Diagnostics::new();
        // only check for `@flow` if the file failed to parse.
        if (!parser.lexer.errors.is_empty() || !parser.errors.is_empty())
            && let Some(error) = parser.flow_error()
        {
            is_flow_language = true;
            errors.push(error.into_diagnostic());
        }
        let has_module_syntax = parser.module_record_builder.has_module_syntax();
        let (module_record, mut module_record_errors) = parser.module_record_builder.build();
        if errors.len() != 1 {
            errors.reserve(
                parser.lexer.errors.len() + parser.errors.len() + module_record_errors.len(),
            );
            errors.extend(parser.lexer.errors.drain(..).map(ParserDiagnostic::into_diagnostic));
            errors.extend(parser.errors.drain(..).map(ParserDiagnostic::into_diagnostic));
            errors.append(&mut module_record_errors);
        }
        let irregular_whitespaces =
            std::mem::take(&mut parser.lexer.trivia_builder.irregular_whitespaces)
                .into_boxed_slice();

        let source_type = program.source_type;
        if source_type.is_unambiguous() {
            if has_module_syntax {
                // Resolved to Module - discard deferred script errors (TLA is valid in ESM)
                // but emit deferred module errors (HTML comments are invalid in ESM)
                program.source_type = source_type.with_module(true);
                errors.extend(
                    parser
                        .lexer
                        .deferred_module_errors
                        .drain(..)
                        .map(ParserDiagnostic::into_diagnostic),
                );
            } else {
                // Resolved to Script - emit deferred script errors
                // discard deferred module errors (HTML comments are valid in scripts)
                program.source_type = source_type.with_script(true);
                errors.extend(
                    parser
                        .deferred_script_errors
                        .into_iter()
                        .map(ParserDiagnostic::into_diagnostic),
                );
            }
        }

        let tokens = if has_fatal_error {
            ArenaVec::new_in(&parser.ast)
        } else {
            parser.lexer.finalize_tokens()
        };

        program.comments = parser.lexer.trivia_builder.comments.take_vec(&parser.ast);

        ParserReturn {
            program,
            module_record,
            diagnostics: errors,
            irregular_whitespaces,
            tokens,
            fatal_error: has_fatal_error,
            is_flow_language,
        }
    }

    fn parse_expression(
        source: ValidSource<'a>,
        options: ParseOptions,
        config: C,
        next_node_id: Option<NodeIdCounter<'_>>,
    ) -> Result<Expression<'a>, Diagnostics> {
        /// Wrapper around `Result<Expression<'a>, Diagnostics>`.
        /// `Result<T, E>` is only [`Unbranded`] if `T` and `E` are. `Expression` and `Diagnostics`
        /// are from other crates, so this crate can't implement `Unbranded` for them.
        struct ExpressionParserReturn<'a>(Result<Expression<'a>, Diagnostics>);

        // SAFETY: `ExpressionParserReturn` meets `Unbranded`'s contract.
        // `Expression` and `Diagnostics` don't name `BrandOrigin` or `Brand`,
        // or any type which does, and they don't contain a `dyn Trait + 'a`.
        // `Expression`'s lifetime is the lifetime of the arena. Nothing uses it as a brand.
        unsafe impl Unbranded for ExpressionParserReturn<'_> {
            type WithLifetime<'a> = ExpressionParserReturn<'a>;
        }

        #[cfg(debug_assertions)]
        let source_region = check_pointers::SourceRegion::new(&source);

        // See comments in `parse`
        let ret = BrandOrigin::scope_within(|brand_origin, brand_scope: BrandScope<'_, 'a>| {
            let ret = ParserImpl::parse_expression_impl(
                source,
                options,
                config,
                brand_origin,
                next_node_id,
            );

            // Change lifetime of the output from `'brand` back to `'a`
            brand_scope.extend_lifetime::<ExpressionParserReturn>(ExpressionParserReturn(ret)).0
        });

        // Check every pointer in the output points into the arena or the source text
        #[cfg(debug_assertions)]
        if let Ok(expression) = &ret {
            source_region.check_expression(expression);
        }

        ret
    }

    /// Parse `source` as a single expression.
    ///
    /// `brand_origin` is for the `LexerSource` in the `ParserImpl`'s [`Lexer`] (see [`brands`]).
    ///
    /// [`brands`]: oxc_data_structures::brands
    fn parse_expression_impl(
        source: ValidSource<'a>,
        options: ParseOptions,
        config: C,
        brand_origin: BrandOrigin<'a>,
        next_node_id: Option<NodeIdCounter<'_>>,
    ) -> Result<Expression<'a>, Diagnostics> {
        let mut parser = Self::new(source, options, config, brand_origin);
        if let Some(counter) = next_node_id {
            parser.ast.next_node_id.set(counter.get());
        }

        // Initialize by moving onto the first token
        parser.token = parser.lexer.first_token_without_hashbang();
        let expr = parser.parse_expr();
        if let Some(span) = parser.state.rewind_limit_exceeded {
            return Err(diagnostics::rewind_limit_exceeded(span).into_diagnostic().into());
        }
        if !parser.at(Kind::Eof) {
            parser.set_unexpected();
        }
        if let Some(FatalError { error, .. }) = parser.fatal_error.take() {
            return Err(error.into_diagnostic().into());
        }
        parser.check_unfinished_errors();
        let errors = parser
            .lexer
            .errors
            .into_iter()
            .chain(parser.errors)
            .map(ParserDiagnostic::into_diagnostic)
            .collect::<Diagnostics>();
        if !errors.is_empty() {
            return Err(errors);
        }
        if let Some(counter) = next_node_id {
            counter.set(parser.ast.next_node_id.get());
        }
        Ok(expr)
    }

    #[expect(clippy::cast_possible_truncation)]
    fn parse_program(&mut self) -> Program<'a> {
        // Initialize by moving onto the first token.
        // Checks for hashbang comment.
        self.token = self.lexer.first_token();

        let hashbang = self.parse_hashbang();
        self.ctx |= Context::TopLevel;
        let (directives, statements) =
            self.parse_directives_and_statements(StatementContext::Program);

        let span = Span::new(0, self.source_text.len() as u32);
        Program::new(
            span,
            self.source_type,
            self.source_text,
            // Populated at the end of `parse` after `flow_error` has read from `trivia_builder.comments`
            [],
            hashbang,
            directives,
            statements,
            self,
        )
    }

    fn default_context(source_type: SourceType, options: ParseOptions) -> Context {
        let mut ctx = Context::default().and_ambient(source_type.is_typescript_definition());
        if source_type.is_module() {
            // for [top-level-await](https://tc39.es/proposal-top-level-await/)
            ctx = ctx.and_await(true);
        }
        // CommonJS files are wrapped in a function, so return and `new.target`
        // are allowed at top-level
        if options.allow_return_outside_function || source_type.is_commonjs() {
            ctx = ctx.and_return(true);
        }
        if source_type.is_commonjs() {
            ctx = ctx.and_new_target(true);
        }
        ctx
    }

    /// Check for Flow declaration if the file cannot be parsed.
    /// The declaration must be [on the first line before any code](https://flow.org/en/docs/usage/#toc-prepare-your-code-for-flow)
    fn flow_error(&mut self) -> Option<ParserDiagnostic<'a>> {
        if !self.source_type.is_javascript() {
            return None;
        }
        let span = self.lexer.trivia_builder.comments.first()?.span;
        if span.source_text(self.source_text).contains("@flow") {
            self.errors.clear();
            Some(diagnostics::flow(span))
        } else {
            None
        }
    }

    fn check_unfinished_errors(&mut self) {
        // PropertyDefinition : cover_initialized_name
        // It is a Syntax Error if any source text is matched by this production.
        for cover in self.state.cover_initialized_name.values() {
            self.errors.push(diagnostics::cover_initialized_name(cover.span));
        }
    }

    #[inline]
    fn alloc<T>(&self, value: T) -> ArenaBox<'a, T> {
        ArenaBox::new_in(value, self)
    }
}

/// Create the [`ParserReturn`] for a source which failed validation (see [`ValidSource`]).
///
/// It has an empty `Program`, and 1 diagnostic.
///
/// This is not a method of [`ParserImpl`] because it does not depend on the [`ParserConfig`].
/// As a method, it would be compiled once for each config.
#[cold]
#[inline(never)]
fn invalid_parser_return<'a>(
    error: ParserDiagnostic<'a>,
    source_type: SourceType,
    allocator: &'a Allocator,
    build_module_record: bool,
) -> ParserReturn<'a> {
    let mut program = Program::dummy(allocator);
    // Same as when parsing fails for any other reason, an unambiguous source resolves to a script
    program.source_type =
        if source_type.is_unambiguous() { source_type.with_script(true) } else { source_type };

    ParserReturn {
        program,
        module_record: build_module_record.then(|| ModuleRecord::new(allocator)),
        diagnostics: error.into_diagnostic().into(),
        irregular_whitespaces: Box::default(),
        tokens: ArenaVec::new_in(&allocator),
        fatal_error: true,
        is_flow_language: false,
    }
}

impl<'a, C: ParserConfig> GetAllocator<'a> for ParserImpl<'a, C> {
    #[inline]
    fn allocator(&self) -> &'a Allocator {
        self.ast.allocator()
    }
}

impl<'a, C: ParserConfig> GetAstBuilder<'a> for ParserImpl<'a, C> {
    type Builder = ParserAstBuilder<'a>;

    #[inline]
    fn builder(&self) -> &ParserAstBuilder<'a> {
        &self.ast
    }
}

#[cfg(test)]
mod test {
    use std::path::Path;
    #[cfg(any(target_pointer_width = "64", not(debug_assertions)))]
    #[cfg(not(miri))]
    use std::{alloc::Layout, ptr::NonNull};

    use oxc_ast::ast::{
        CommentKind, Expression, Statement, TSNamespaceDeclarationBody, TSNamespaceDeclarationKind,
    };
    use oxc_span::GetSpan;

    use super::*;

    #[test]
    fn parse_program_smoke_test() {
        let allocator = Allocator::default();
        let source_type = SourceType::default();
        let source_text = "";
        let ret = Source::from_str(source_text, source_type, &allocator).parse();
        assert!(ret.program.is_empty());
        assert!(ret.diagnostics.is_empty());
        assert!(!ret.is_flow_language);
    }

    #[test]
    fn parse_expression_smoke_test() {
        let allocator = Allocator::default();
        let source_type = SourceType::default();
        let source_text = "a";
        let source = Source::from_str(source_text, source_type, &allocator);
        let expr = source.parse_expression().unwrap();
        assert!(matches!(expr, Expression::Identifier(_)));
    }

    #[test]
    fn parse_expression_rejects_trailing_tokens() {
        let allocator = Allocator::default();
        let source_type = SourceType::default();
        for source_text in ["a b", "a;", "let x = 1"] {
            let source = Source::from_str(source_text, source_type, &allocator);
            assert!(source.parse_expression().is_err());
        }
    }

    #[test]
    fn asserted_exponentiation_preserve_parens() {
        for preserve_parens in [true, false] {
            for source_text in [
                "(-value) as number ** 2",
                "(-value as number) ** 2",
                "(-value) as any satisfies number ** 2",
                "(<number>value) satisfies number ** 2",
                "async () => (await value) as number ** 2",
            ] {
                let allocator = Allocator::default();
                let source = Source::from_str(source_text, SourceType::ts(), &allocator);
                let result = source.parse_expression_with_options(ParseOptions {
                    preserve_parens,
                    ..ParseOptions::default()
                });
                assert!(result.is_ok(), "{source_text}, preserve_parens={preserve_parens}");
            }

            for (source_text, operand) in [
                ("-value as any satisfies number ** 2", "-value"),
                ("<number>value as number ** 2", "<number>value"),
                ("async () => await value as number ** 2", "await value"),
            ] {
                let allocator = Allocator::default();
                let source = Source::from_str(source_text, SourceType::ts(), &allocator);
                let diagnostics = source
                    .parse_expression_with_options(ParseOptions {
                        preserve_parens,
                        ..ParseOptions::default()
                    })
                    .unwrap_err();
                assert_eq!(
                    diagnostics.len(),
                    1,
                    "{source_text}, preserve_parens={preserve_parens}"
                );
                let label = &diagnostics[0].labels[0];
                let start = label.offset() as usize;
                let end = start + label.len() as usize;
                assert_eq!(&source_text[start..end], operand);
            }
        }
    }

    /// An unparenthesized instantiation gives its type arguments to the call, `new`, tag or superclass.
    /// A parenthesized one stays whole as in TypeScript, also when the parentheses are not preserved.
    #[test]
    fn parenthesized_instantiation_expression() {
        for preserve_parens in [true, false] {
            // (source, keeps instantiation, outer has type arguments)
            for (source_text, expected) in [
                ("a<b>()", (false, true)),
                ("(a<b>)()", (true, false)),
                ("new a<b>()", (false, true)),
                ("new a<b>", (false, true)),
                ("new (a<b>)()", (true, false)),
                ("new (a<b>)", (true, false)),
                ("a<b>``", (false, true)),
                ("(a<b>)``", (true, false)),
                ("class extends B<T> {}", (false, true)),
                ("class extends (B<T>) {}", (true, false)),
                ("class extends (B<T>)<U> {}", (true, true)),
            ] {
                let allocator = Allocator::default();
                let source = Source::from_str(source_text, SourceType::ts(), &allocator);
                let expr = source
                    .parse_expression_with_options(ParseOptions {
                        preserve_parens,
                        ..ParseOptions::default()
                    })
                    .unwrap_or_else(|_| panic!("{source_text}, preserve_parens={preserve_parens}"));
                let (target, type_arguments) = match &expr {
                    Expression::CallExpression(call) => (&call.callee, &call.type_arguments),
                    Expression::NewExpression(new) => (&new.callee, &new.type_arguments),
                    Expression::TaggedTemplateExpression(tagged) => {
                        (&tagged.tag, &tagged.type_arguments)
                    }
                    Expression::ClassExpression(class) => {
                        let heritage = class.heritage.as_ref().unwrap();
                        (&heritage.expression, &heritage.type_arguments)
                    }
                    _ => unreachable!("{source_text}"),
                };
                let actual = (
                    matches!(
                        target.without_parentheses(),
                        Expression::TSInstantiationExpression(_)
                    ),
                    type_arguments.is_some(),
                );
                assert_eq!(actual, expected, "{source_text}, preserve_parens={preserve_parens}");
            }
        }
    }

    /// Only a bare array or object is a pattern in a `for-in` or `for-of` head,
    /// also when the parentheses are not preserved.
    #[test]
    fn parenthesized_for_in_of_pattern() {
        let allocator = Allocator::default();
        for preserve_parens in [true, false] {
            let options = ParseOptions { preserve_parens, ..ParseOptions::default() };
            for source in
                ["for ([x] of xs);", "for ({x} in xs);", "for ((x) of xs);", "for (([x]);;);"]
            {
                let ret = Source::from_str(source, SourceType::default(), &allocator)
                    .parse_with_options(options);
                assert!(ret.diagnostics.is_empty(), "{source}, preserve_parens={preserve_parens}");
            }

            for target in ["([x])", "({x})", "([1])"] {
                for keyword in ["in", "of"] {
                    let source = format!("for ({target} {keyword} xs);");
                    let ret = Source::from_str(&source, SourceType::default(), &allocator)
                        .parse_with_options(options);
                    assert_eq!(
                        ret.diagnostics.len(),
                        1,
                        "{source}, preserve_parens={preserve_parens}"
                    );
                    let label = &ret.diagnostics[0].labels[0];
                    let start = label.offset() as usize;
                    assert_eq!(
                        &source[start..start + label.len() as usize],
                        target,
                        "{source}, preserve_parens={preserve_parens}"
                    );
                }
            }
        }
    }

    /// A nested assignment target cannot be a parenthesized array, object or assignment,
    /// also when the parentheses are not preserved.
    #[test]
    fn parenthesized_nested_assignment_target() {
        let allocator = Allocator::default();
        for preserve_parens in [true, false] {
            let options = ParseOptions { preserve_parens, ..ParseOptions::default() };
            for source in
                ["[(x)] = y", "[(x.y)] = z", "({ a: (x) } = y)", "[(x) = y] = z", "[x = ([])] = y"]
            {
                let ret = Source::from_str(source, SourceType::default(), &allocator)
                    .parse_with_options(options);
                assert!(ret.diagnostics.is_empty(), "{source}, preserve_parens={preserve_parens}");
            }

            // As a script, `[a] = …` is inside parentheses. As a module, it is an array element.
            let source = "await /' /; [/*', (//*/\n[a] = await /' /] = y; /*')//*/\nexport {}";
            let ret = Source::from_str(source, SourceType::unambiguous(), &allocator)
                .parse_with_options(options);
            assert!(ret.diagnostics.is_empty(), "{source}, preserve_parens={preserve_parens}");

            for (source, target) in [
                ("[([])] = y", "([])"),
                ("[(([]))] = y", "([])"),
                ("[(x = y)] = z", "x = y"),
                ("({ a: ({}) } = y)", "({})"),
                ("[...([])] = y", "([])"),
                ("for ([([])] of xs);", "([])"),
                ("([([])]) = y", "([([])])"),
            ] {
                let ret = Source::from_str(source, SourceType::default(), &allocator)
                    .parse_with_options(options);
                assert_eq!(ret.diagnostics.len(), 1, "{source}, preserve_parens={preserve_parens}");
                let label = &ret.diagnostics[0].labels[0];
                let start = label.offset() as usize;
                assert_eq!(
                    &source[start..start + label.len() as usize],
                    target,
                    "{source}, preserve_parens={preserve_parens}"
                );
            }

            let source = "({ ...({}) } = y)";
            let ret = Source::from_str(source, SourceType::default(), &allocator)
                .parse_with_options(options);
            assert_eq!(ret.diagnostics.len(), 2, "preserve_parens={preserve_parens}");
            let label = &ret.diagnostics[1].labels[0];
            let start = label.offset() as usize;
            assert_eq!(
                &source[start..start + label.len() as usize],
                "({})",
                "preserve_parens={preserve_parens}"
            );
        }
    }

    #[test]
    fn simple_arrow_no_side_effects_annotations() {
        for source_text in [
            "/*#__NO_SIDE_EFFECTS__*/ value => value",
            "/*#__NO_SIDE_EFFECTS__*/ async value => value",
            "/*#__NO_SIDE_EFFECTS__*/ async of => of",
        ] {
            let allocator = Allocator::default();
            let source = Source::from_str(source_text, SourceType::default(), &allocator);
            let expr = source.parse_expression().unwrap();
            let Expression::ArrowFunctionExpression(arrow) = expr else { panic!("{source_text}") };
            assert!(arrow.pure, "{source_text}");
        }
    }

    #[test]
    fn identifier_continuation_pure_annotations() {
        for source_text in [
            "/*#__PURE__*/ callee()",
            "/*#__PURE__*/ callee<T>()",
            "/*#__PURE__*/ callee!.method()",
        ] {
            let allocator = Allocator::default();
            let source = Source::from_str(source_text, SourceType::ts(), &allocator);
            let expr = source.parse_expression().unwrap();
            let Expression::CallExpression(call) = expr else { panic!("{source_text}") };
            assert!(call.pure, "{source_text}");
        }

        // Check both the assignment-expression entry and a binary RHS continuation.
        for (source_text, annotated_left) in [
            ("/*#__PURE__*/ callee() + other()", true),
            ("other() + /*#__PURE__*/ callee()", false),
        ] {
            let allocator = Allocator::default();
            let source = Source::from_str(source_text, SourceType::default(), &allocator);
            let expr = source.parse_expression().unwrap();
            let Expression::BinaryExpression(binary) = expr else { panic!("{source_text}") };
            let Expression::CallExpression(left) = &binary.left else { panic!("{source_text}") };
            let Expression::CallExpression(right) = &binary.right else { panic!("{source_text}") };
            assert_eq!(left.pure, annotated_left, "{source_text}");
            assert_eq!(right.pure, !annotated_left, "{source_text}");
        }
    }

    #[test]
    fn flow_error() {
        let allocator = Allocator::default();
        let source_type = SourceType::default();
        let sources = [
            "// @flow\nasdf adsf",
            "/* @flow */\n asdf asdf",
            "/**
             * @flow
             */
             asdf asdf
             ",
            "/* @flow */ super;",
        ];
        for source_text in sources {
            let ret = Source::from_str(source_text, source_type, &allocator).parse();
            assert!(ret.is_flow_language);
            assert_eq!(ret.diagnostics.len(), 1);
            assert_eq!(ret.diagnostics.first().unwrap().to_string(), "Flow is not supported");
        }
    }

    #[test]
    fn ts_module_declaration() {
        let allocator = Allocator::default();
        let source_type = SourceType::from_path(Path::new("module.ts")).unwrap();
        let source_text =
            "declare module 'test'; namespace Foo.Bar {} module Baz {} declare module 'raw' {}";
        let ret = Source::from_str(source_text, source_type, &allocator).parse();
        assert!(ret.diagnostics.is_empty());

        let Statement::TSExternalModuleDeclaration(external) = &ret.program.body[0] else {
            panic!("expected external module declaration");
        };
        assert_eq!(external.id.value, "test");
        assert!(external.body.is_none());
        assert!(external.declare);

        let Statement::TSNamespaceDeclaration(namespace) = &ret.program.body[1] else {
            panic!("expected namespace declaration");
        };
        assert_eq!(namespace.id.name, "Foo");
        assert_eq!(namespace.kind, TSNamespaceDeclarationKind::Namespace);
        let TSNamespaceDeclarationBody::TSNamespaceDeclaration(inner) = &namespace.body else {
            panic!("expected dotted namespace declaration");
        };
        assert_eq!(inner.id.name, "Bar");

        let Statement::TSNamespaceDeclaration(module) = &ret.program.body[2] else {
            panic!("expected identifier module declaration");
        };
        assert_eq!(module.id.name, "Baz");
        assert_eq!(module.kind, TSNamespaceDeclarationKind::Module);

        let Statement::TSExternalModuleDeclaration(external) = &ret.program.body[3] else {
            panic!("expected external module declaration");
        };
        assert_eq!(external.id.value, "raw");
        assert!(external.body.is_some());
        assert!(external.declare);
    }

    #[test]
    fn surrogate_halves_join_across_escape_forms() {
        let allocator = Allocator::default();
        let source_type = SourceType::default();
        // Each spelling escapes U+1F600 as its two surrogate halves.
        let escapes = [
            r"\uD83D\uDE00",
            r"\u{D83D}\u{DE00}",
            r"\uD83D\u{DE00}",
            r"\u{D83D}\uDE00",
            // A LineContinuation contributes no code units, so the halves are adjacent.
            "\\uD83D\\\n\\uDE00",
        ];
        for escape in escapes {
            let source_text = format!("'{escape}'");
            let source = Source::from_str(&source_text, source_type, &allocator);
            let expr = source.parse_expression().unwrap();
            let Expression::StringLiteral(literal) = expr else { panic!("{source_text}") };
            assert_eq!(literal.value.as_str(), Some("😀"), "{source_text}");

            let source = format!("`{escape}`");
            let expr =
                Source::from_str(&source, source_type, &allocator).parse_expression().unwrap();
            let Expression::TemplateLiteral(template) = expr else { panic!("{source}") };
            let cooked = template.quasis[0].value.cooked.and_then(oxc_str::JSStr::as_str);
            assert_eq!(cooked, Some("😀"), "{source}");
        }
    }

    #[test]
    fn template_raw_normalizes_line_terminators() {
        // `(raw, cooked)` of each quasi, as `strings.raw` and `strings` in a tag function (V8).
        type Quasis = &'static [(&'static str, Option<&'static str>)];
        let allocator = Allocator::default();
        let source_type = SourceType::default();
        let cases: &[(&str, Quasis)] = &[
            ("tag`\\unicode\r\n`", &[("\\unicode\n", None)]),
            ("tag`\\xZ\r`", &[("\\xZ\n", None)]),
            ("tag`\\xZ\r\r\n`", &[("\\xZ\n\n", None)]),
            ("tag`a\r\n\\u{}`", &[("a\n\\u{}", None)]),
            ("tag`\\\r\n\\8`", &[("\\\n\\8", None)]),
            (
                "tag`h\\xZ\r\n${0}m\\u{}\r${1}t\\8\r\n`",
                &[("h\\xZ\n", None), ("m\\u{}\n", None), ("t\\8\n", None)],
            ),
            ("tag`\\n\r\n`", &[("\\n\n", Some("\n\n"))]),
            ("tag`a\\\rb`", &[("a\\\nb", Some("ab"))]),
            ("tag`ok\r\n`", &[("ok\n", Some("ok\n"))]),
            ("tag`ok\rx`", &[("ok\nx", Some("ok\nx"))]),
        ];
        for &(source_text, expected) in cases {
            let source = Source::from_str(source_text, source_type, &allocator);
            let expr = source.parse_expression().unwrap();
            let Expression::TaggedTemplateExpression(tagged) = expr else {
                panic!("{source_text:?}")
            };
            let values = tagged
                .quasi
                .quasis
                .iter()
                .map(|quasi| {
                    let cooked = quasi.value.cooked.map(|cooked| cooked.as_str().unwrap());
                    (quasi.value.raw.as_str(), cooked)
                })
                .collect::<Vec<_>>();
            assert_eq!(values, expected, "{source_text:?}");
        }
    }

    #[test]
    fn directives() {
        let allocator = Allocator::default();
        let source_type = SourceType::default();
        let sources = [
            ("import x from 'foo'; 'use strict';", 2),
            ("export {x} from 'foo'; 'use strict';", 2),
            (";'use strict';", 2),
            ("('use strict'); 'use strict';", 2),
        ];
        for preserve_parens in [true, false] {
            for (source_text, body_length) in sources {
                let source = Source::from_str(source_text, source_type, &allocator);
                let ret = source.parse_with_options(ParseOptions {
                    preserve_parens,
                    ..ParseOptions::default()
                });
                assert!(ret.program.directives.is_empty(), "{source_text}");
                assert_eq!(ret.program.body.len(), body_length, "{source_text}");
            }
        }
    }

    /// A label is a bare identifier, also when the parentheses are not preserved.
    #[test]
    fn parenthesized_label() {
        let allocator = Allocator::default();
        for preserve_parens in [true, false] {
            let options = ParseOptions { preserve_parens, ..ParseOptions::default() };
            let ret = Source::from_str("x: /* comment */ y:;", SourceType::default(), &allocator)
                .parse_with_options(options);
            assert!(ret.diagnostics.is_empty(), "preserve_parens={preserve_parens}");
            let Some(Statement::LabeledStatement(outer)) = ret.program.body.first() else {
                panic!("preserve_parens={preserve_parens}");
            };
            assert!(
                matches!(outer.body, Statement::LabeledStatement(_)),
                "preserve_parens={preserve_parens}"
            );

            for source in ["(x):;", "((x)):;", "x: (y):;"] {
                let ret = Source::from_str(source, SourceType::default(), &allocator)
                    .parse_with_options(options);
                assert_eq!(ret.diagnostics.len(), 1, "{source}, preserve_parens={preserve_parens}");
            }
        }
    }

    #[test]
    fn v8_intrinsics() {
        let allocator = Allocator::default();
        let source_type = SourceType::default();
        {
            let source_text = "%DebugPrint('Raging against the Dying Light')";
            let source = Source::from_str(source_text, source_type, &allocator);
            let opts = ParseOptions { allow_v8_intrinsics: true, ..ParseOptions::default() };
            let ret = source.parse_with_options(opts);
            assert!(ret.diagnostics.is_empty());

            if let Some(Statement::ExpressionStatement(expr_stmt)) = ret.program.body.first() {
                if let Expression::V8IntrinsicExpression(expr) = &expr_stmt.expression {
                    assert_eq!(expr.span().source_text(source_text), source_text);
                } else {
                    panic!("Expected V8IntrinsicExpression");
                }
            } else {
                panic!("Expected ExpressionStatement");
            }
        }
        {
            let source_text = "%DebugPrint(...illegalSpread)";
            let source = Source::from_str(source_text, source_type, &allocator);
            let opts = ParseOptions { allow_v8_intrinsics: true, ..ParseOptions::default() };
            let ret = source.parse_with_options(opts);
            assert_eq!(ret.diagnostics.len(), 1);
            assert_eq!(
                ret.diagnostics[0].to_string(),
                "V8 runtime calls cannot have spread elements as arguments"
            );
        }
        {
            let source_text = "%DebugPrint('~~')";
            let ret = Source::from_str(source_text, source_type, &allocator).parse();
            assert_eq!(ret.diagnostics.len(), 1);
            assert_eq!(ret.diagnostics[0].to_string(), "Unexpected token");
        }
        {
            // https://github.com/oxc-project/oxc/issues/12121
            let source_text = "interface Props extends %enuProps {}";
            let source_type = SourceType::default().with_typescript(true);
            let source = Source::from_str(source_text, source_type, &allocator);
            // Should not panic whether `allow_v8_intrinsics` is set or not.
            let opts = ParseOptions { allow_v8_intrinsics: true, ..ParseOptions::default() };
            let ret = source.parse_with_options(opts);
            assert_eq!(ret.diagnostics.len(), 1);
            let ret = Source::from_str(source_text, source_type, &allocator).parse();
            assert_eq!(ret.diagnostics.len(), 1);
        }
    }

    #[test]
    fn comments() {
        let allocator = Allocator::default();
        let source_type = SourceType::default().with_typescript(true);
        let sources = [
            ("// line comment", CommentKind::Line),
            ("/* line comment */", CommentKind::SingleLineBlock),
            (
                "type Foo = ( /* Require properties which are not generated automatically. */ 'bar')",
                CommentKind::SingleLineBlock,
            ),
        ];
        for (source_text, kind) in sources {
            let ret = Source::from_str(source_text, source_type, &allocator).parse();
            let comments = &ret.program.comments;
            assert_eq!(comments.len(), 1, "{source_text}");
            assert_eq!(comments.first().unwrap().kind, kind, "{source_text}");
        }
    }

    #[test]
    fn hashbang() {
        let allocator = Allocator::default();
        let source_type = SourceType::default();
        let source_text = "#!/usr/bin/node\n;";
        let ret = Source::from_str(source_text, source_type, &allocator).parse();
        assert_eq!(ret.program.hashbang.unwrap().value.as_str(), "/usr/bin/node");
    }

    #[test]
    fn unambiguous() {
        let allocator = Allocator::default();
        let source_type = SourceType::unambiguous();
        assert!(source_type.is_unambiguous());
        let sources = ["import x from 'foo';", "export {x} from 'foo';", "import.meta"];
        for source_text in sources {
            let ret = Source::from_str(source_text, source_type, &allocator).parse();
            assert!(ret.program.source_type.is_module());
        }

        let sources = ["", "import('foo')"];
        for source_text in sources {
            let ret = Source::from_str(source_text, source_type, &allocator).parse();
            assert!(ret.program.source_type.is_script());
        }
    }

    #[test]
    fn source_parse() {
        let allocator = Allocator::default();
        let source_text = "let x = (1);";

        // `parse`
        let ret = Source::from_str(source_text, SourceType::mjs(), &allocator).parse();
        assert!(!ret.fatal_error);
        assert!(ret.diagnostics.is_empty());
        assert_eq!(ret.program.body.len(), 1);
        assert_eq!(ret.program.source_text, source_text);
        assert!(ret.tokens.is_empty());

        // `parse_with_options`
        let has_parens = |options: ParseOptions| {
            let source = Source::from_str(source_text, SourceType::mjs(), &allocator);
            let ret = source.parse_with_options(options);
            assert!(ret.diagnostics.is_empty());
            let Statement::VariableDeclaration(decl) = &ret.program.body[0] else { panic!() };
            matches!(decl.declarations[0].init, Some(Expression::ParenthesizedExpression(_)))
        };
        assert!(has_parens(ParseOptions { preserve_parens: true, ..ParseOptions::default() }));
        assert!(!has_parens(ParseOptions { preserve_parens: false, ..ParseOptions::default() }));

        // `parse_with_config`
        let token_count = |config: RuntimeParserConfig| {
            let source = Source::from_str(source_text, SourceType::mjs(), &allocator);
            let ret = source.parse_with_config(ParseOptions::default(), config);
            assert!(ret.diagnostics.is_empty());
            ret.tokens.len()
        };
        assert_eq!(token_count(RuntimeParserConfig::new(false)), 0);
        assert_eq!(token_count(RuntimeParserConfig::new(true)), 7);

        let source = Source::from_str(source_text, SourceType::mjs(), &allocator);
        let ret = source.parse_with_config(ParseOptions::default(), TokensParserConfig);
        assert_eq!(ret.tokens.len(), 7);
    }

    #[test]
    fn source_parse_expression() {
        let allocator = Allocator::default();
        let source_text = "(1 + 2)";

        // `parse_expression`
        let source = Source::from_str(source_text, SourceType::mjs(), &allocator);
        assert!(matches!(source.parse_expression(), Ok(Expression::ParenthesizedExpression(_))));

        // `parse_expression_with_options`
        let source = Source::from_str(source_text, SourceType::mjs(), &allocator);
        let options = ParseOptions { preserve_parens: false, ..ParseOptions::default() };
        let expr = source.parse_expression_with_options(options);
        assert!(matches!(expr, Ok(Expression::BinaryExpression(_))));

        // `parse_expression_with_config`
        for config in [RuntimeParserConfig::new(false), RuntimeParserConfig::new(true)] {
            let source = Source::from_str(source_text, SourceType::mjs(), &allocator);
            let expr = source.parse_expression_with_config(ParseOptions::default(), config);
            assert!(matches!(expr, Ok(Expression::ParenthesizedExpression(_))));
        }

        // Syntax error
        let source = Source::from_str("1 +", SourceType::mjs(), &allocator);
        assert!(source.parse_expression().is_err());
    }

    #[test]
    fn source_from_bytes_parse() {
        let allocator = Allocator::default();

        // Valid UTF-8
        let source_text = "let x = '日本語';";
        let source = Source::from_bytes(source_text.as_bytes(), SourceType::mjs(), &allocator);
        let ret = source.parse();
        assert!(!ret.fatal_error);
        assert!(ret.diagnostics.is_empty());
        assert_eq!(ret.program.body.len(), 1);
        assert_eq!(ret.program.source_text, source_text);

        // Invalid UTF-8
        for source_type in [SourceType::mjs(), SourceType::cjs(), SourceType::unambiguous()] {
            let source = Source::from_bytes(b"let x = '\xFF';", source_type, &allocator);
            let ret = source.parse();
            assert!(ret.fatal_error);
            assert!(ret.program.is_empty());
            assert_eq!(ret.program.source_text, "");
            assert_eq!(ret.program.source_type.is_module(), source_type.is_module());
            assert!(!ret.program.source_type.is_unambiguous());
            assert!(ret.tokens.is_empty());
            assert_eq!(ret.diagnostics.len(), 1);
            assert_eq!(ret.diagnostics[0].to_string(), "File appears to be binary.");
        }
    }

    #[test]
    fn source_from_bytes_parse_expression() {
        let allocator = Allocator::default();
        let parse = |bytes: &[u8]| {
            Source::from_bytes(bytes, SourceType::mjs(), &allocator).parse_expression()
        };

        // Valid UTF-8
        assert!(matches!(parse("'日本語'".as_bytes()), Ok(Expression::StringLiteral(_))));

        // Invalid UTF-8
        let diagnostics = parse(b"'\xFF'").err().unwrap();
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].to_string(), "File appears to be binary.");
    }

    /// Get the `start` and `end` offsets of the 1st occurrence of `section` in `source_text`.
    fn section_offsets(source_text: &str, section: &str) -> (usize, usize) {
        let start = source_text.find(section).unwrap();
        (start, start + section.len())
    }

    /// `Source::parse_section` parses only the section, and leaves the source unaltered.
    #[test]
    fn source_parse_section() {
        let allocator = Allocator::default();

        // The lexer must not read on into what follows a section.
        // If it did, 1st section would end with identifier `foobar` and a comment,
        // and 2nd with an unterminated string.
        let source_text =
            "<script>let x = foo</script>bar // <script lang='ts'>let y: T = 'qux</script>'";
        let mut source = Source::from_str(source_text, SourceType::mjs(), &allocator);

        let (start, end) = section_offsets(source_text, "let x = foo");
        let ret1 = source.parse_section(SourceType::mjs(), start, end);
        assert!(!ret1.fatal_error);
        assert!(ret1.diagnostics.is_empty());
        assert_eq!(ret1.program.source_text, "let x = foo");
        assert_eq!(ret1.program.body.len(), 1);
        assert_eq!(ret1.program.span.end, 11);
        assert!(ret1.program.comments.is_empty());
        assert!(ret1.program.source_type.is_javascript());
        assert_eq!(source.as_bytes(), source_text.as_bytes());

        let (start, end) = section_offsets(source_text, "let y: T = 'qux");
        let options = ParseOptions { preserve_parens: false, ..ParseOptions::default() };
        let ret2 = source.parse_section_with_options(SourceType::ts(), start, end, options);
        assert!(ret2.fatal_error);
        assert_eq!(ret2.diagnostics.len(), 1);
        assert_eq!(ret2.diagnostics[0].to_string(), "Unterminated string");
        assert_eq!(ret2.program.source_text, "let y: T = 'qux");
        assert!(ret2.program.source_type.is_typescript());
        assert_eq!(source.as_bytes(), source_text.as_bytes());

        // Source text of the sections is within the `Source`, not a copy
        let source_text_in_arena = source.into_str().unwrap();
        assert_eq!(source_text_in_arena, source_text);
        let range = source_text_in_arena.as_bytes().as_ptr_range();
        assert!(range.contains(&ret1.program.source_text.as_ptr()));
        assert!(range.contains(&ret2.program.source_text.as_ptr()));
        assert_eq!(ret1.program.source_text, "let x = foo");
    }

    /// `Source::parse_section` handles sections at the start and end of the source,
    /// empty sections, and a section which is the whole source.
    #[test]
    fn source_parse_section_bounds() {
        let allocator = Allocator::default();
        let source_text = "a;b;c";
        let len = source_text.len();

        for (start, end, expected) in
            [(0, 2, "a;"), (2, 2, ""), (2, 4, "b;"), (4, len, "c"), (len, len, "")]
        {
            let mut source = Source::from_str(source_text, SourceType::mjs(), &allocator);
            let ret = source.parse_section(SourceType::mjs(), start, end);
            assert!(ret.diagnostics.is_empty());
            assert_eq!(ret.program.source_text, expected);
            assert_eq!(ret.program.body.len(), usize::from(!expected.is_empty()));
            assert_eq!(source.as_bytes(), source_text.as_bytes());
        }

        // All sections of 1 source, in order. 2 sections can share a boundary.
        let mut source = Source::from_str(source_text, SourceType::mjs(), &allocator);
        for (start, end, expected) in [(0, 2, "a;"), (2, 4, "b;"), (4, 4, ""), (4, len, "c")] {
            let ret = source.parse_section(SourceType::mjs(), start, end);
            assert!(ret.diagnostics.is_empty());
            assert_eq!(ret.program.source_text, expected);
        }
        assert_eq!(source.into_str(), Ok(source_text));

        // Whole source, followed by parsing the `Source` itself
        let mut source = Source::from_str(source_text, SourceType::mjs(), &allocator);
        let ret = source.parse_section(SourceType::mjs(), 0, len);
        assert_eq!(ret.program.body.len(), 3);
        let ret = source.parse();
        assert_eq!(ret.program.body.len(), 3);
        assert_eq!(ret.program.source_text, source_text);

        // Section longer than the padding, followed by more than the padding
        let section = format!("x = [{}];", "1,".repeat(Source::PADDING * 2));
        let source_text = format!("{}{section}{}", "(".repeat(100), ")".repeat(100));
        let mut source = Source::from_str(&source_text, SourceType::mjs(), &allocator);
        let ret = source.parse_section(SourceType::mjs(), 100, 100 + section.len());
        assert!(ret.diagnostics.is_empty());
        assert_eq!(ret.program.source_text, section);
        assert_eq!(source.into_str(), Ok(source_text.as_str()));
    }

    /// `Source::parse_section` only requires the section itself to be valid UTF-8.
    #[test]
    fn source_parse_section_utf8() {
        let allocator = Allocator::default();

        // Source which is known to be valid UTF-8. Section on character boundaries.
        let source_text = "日本語;'日本語';日本語";
        let (start, end) = section_offsets(source_text, "'日本語';");
        let mut source = Source::from_str(source_text, SourceType::mjs(), &allocator);
        let ret = source.parse_section(SourceType::mjs(), start, end);
        assert!(ret.diagnostics.is_empty());
        assert_eq!(ret.program.source_text, "'日本語';");

        // Same source, but section starts or ends in the middle of a character
        for (start, end) in [(start - 2, end), (start, end + 1), (start + 2, end)] {
            let mut source = Source::from_str(source_text, SourceType::mjs(), &allocator);
            let ret = source.parse_section(SourceType::mjs(), start, end);
            assert!(ret.fatal_error);
            assert_eq!(ret.program.source_text, "");
            assert_eq!(ret.diagnostics.len(), 1);
            assert_eq!(ret.diagnostics[0].to_string(), "File appears to be binary.");
            assert_eq!(source.as_bytes(), source_text.as_bytes());
        }

        // Source which is not valid UTF-8, but the section is
        let source_bytes = b"\xFF;'abc';\xFF";
        let mut source = Source::from_bytes(source_bytes, SourceType::mjs(), &allocator);
        let ret = source.parse_section(SourceType::mjs(), 2, 8);
        assert!(ret.diagnostics.is_empty());
        assert_eq!(ret.program.source_text, "'abc';");
        assert_eq!(source.as_bytes(), source_bytes);
        assert!(source.into_str().is_err());

        // Source which is not valid UTF-8, and nor is the section
        let mut source = Source::from_bytes(source_bytes, SourceType::mjs(), &allocator);
        let ret = source.parse_section(SourceType::mjs(), 2, source_bytes.len());
        assert!(ret.fatal_error);
        assert_eq!(ret.diagnostics.len(), 1);
        assert_eq!(ret.diagnostics[0].to_string(), "File appears to be binary.");
    }

    /// `Source::parse_section` panics if section ends before it starts.
    #[test]
    #[should_panic(expected = "Section is out of bounds")]
    fn source_parse_section_start_after_end() {
        let allocator = Allocator::default();
        let mut source = Source::from_str("a;b;c", SourceType::mjs(), &allocator);
        source.parse_section(SourceType::mjs(), 3, 2);
    }

    /// `Source::parse_section` panics if section ends after end of the source.
    #[test]
    #[should_panic(expected = "Section is out of bounds")]
    fn source_parse_section_end_out_of_bounds() {
        let allocator = Allocator::default();
        let mut source = Source::from_str("a;b;c", SourceType::mjs(), &allocator);
        source.parse_section(SourceType::mjs(), 2, 6);
    }

    /// `Source::parse_section` panics if section starts before the end of the previous section.
    #[test]
    #[should_panic(expected = "Section overlaps a section which is already parsed")]
    fn source_parse_section_overlap() {
        let allocator = Allocator::default();
        let mut source = Source::from_str("a;b;c", SourceType::mjs(), &allocator);
        source.parse_section(SourceType::mjs(), 2, 4);
        source.parse_section(SourceType::mjs(), 3, 5);
    }

    /// `Parser` parses the source text in place, without copying it.
    #[test]
    fn parser_new_does_not_copy_source_text() {
        let allocator = Allocator::default();
        let source_text = "let x = 1;";
        #[expect(clippy::disallowed_methods)]
        let ret = Parser::new(&allocator, source_text, SourceType::mjs()).parse();
        assert_eq!(ret.program.source_text, source_text);
        assert_eq!(ret.program.source_text.as_ptr(), source_text.as_ptr());
    }

    /// `Parser` passes its options and config on to the parser.
    #[test]
    fn parser_options_and_config() {
        let allocator = Allocator::default();
        let options = ParseOptions { preserve_parens: false, ..ParseOptions::default() };

        #[expect(clippy::disallowed_methods)]
        let ret = Parser::new(&allocator, "(x);", SourceType::mjs())
            .with_options(options)
            .with_config(config::TokensParserConfig)
            .parse();
        assert!(ret.diagnostics.is_empty());
        let Statement::ExpressionStatement(stmt) = &ret.program.body[0] else { unreachable!() };
        assert!(matches!(stmt.expression, Expression::Identifier(_)));
        assert!(!ret.tokens.is_empty());

        #[expect(clippy::disallowed_methods)]
        let expr = Parser::new(&allocator, "(x)", SourceType::mjs())
            .with_options(options)
            .with_config(config::TokensParserConfig)
            .parse_expression()
            .unwrap();
        assert!(matches!(expr, Expression::Identifier(_)));
    }

    #[test]
    fn binary_file() {
        let allocator = Allocator::default();
        let source_type = SourceType::default();

        // U+FFFD as a standalone token — file appears to be binary
        let ret = Source::from_str("\u{FFFD}", source_type, &allocator).parse();
        assert!(ret.program.is_empty());
        assert_eq!(ret.diagnostics.len(), 1);
        assert_eq!(ret.diagnostics[0].to_string(), "File appears to be binary.");

        // U+FFFD inside string literals — should parse fine
        let ret = Source::from_str("\"oops \u{FFFD} oops\";", source_type, &allocator).parse();
        assert!(!ret.program.is_empty());
        assert!(ret.diagnostics.is_empty());
    }

    #[test]
    fn memory_leak() {
        let allocator = Allocator::default();
        let source_type = SourceType::default();
        let sources = ["2n", ";'1234567890123456789012345678901234567890'"];
        for source_text in sources {
            let ret = Source::from_str(source_text, source_type, &allocator).parse();
            assert!(!ret.program.body.is_empty());
        }
    }

    /// Create a [`Source`] which is `len` bytes long, directly in `allocator`'s arena.
    ///
    /// It starts with `head`, ends with `foot`, and every byte in between is `fill`.
    ///
    /// Returns the `Source`, and a pointer to the start of its bytes.
    ///
    /// This is much faster than building a `String` that long, and copying it into the arena.
    //
    // `cfg`s match the tests which use this: `overlong_source` and `legal_length_source`
    #[cfg(any(target_pointer_width = "64", not(debug_assertions)))]
    #[cfg(not(miri))]
    fn filled_source<'a>(
        len: usize,
        fill: u8,
        head: &str,
        foot: &str,
        allocator: &'a Allocator,
    ) -> (Source<'a>, NonNull<u8>) {
        assert!(fill.is_ascii());
        assert!(head.len() + foot.len() <= len);

        let layout = Layout::from_size_align(len + Source::PADDING, Source::ALIGNMENT).unwrap();
        let ptr = allocator.alloc_layout(layout);

        // SAFETY: `ptr` points to an allocation of `len + PADDING` bytes.
        // `head.len() + foot.len() <= len`, so all these writes are within its first `len` bytes.
        unsafe {
            ptr.write_bytes(fill, len);
            let head_ptr = NonNull::from(head.as_bytes()).cast::<u8>();
            ptr.copy_from_nonoverlapping(head_ptr, head.len());
            let foot_ptr = NonNull::from(foot.as_bytes()).cast::<u8>();
            ptr.add(len - foot.len()).copy_from_nonoverlapping(foot_ptr, foot.len());
        }

        // SAFETY:
        // - `ptr` points to a new allocation of `len + PADDING` bytes in `allocator`'s arena.
        //   No reference to it exists.
        // - The first `len` bytes were initialized just above.
        // - They are `head`, then ASCII bytes, then `foot`, which together are valid UTF-8.
        // - `ptr` is aligned on `Source::ALIGNMENT`, so there are no bytes before it
        //   which must be readable.
        let source =
            unsafe { Source::from_raw_parts(ptr, len, true, SourceType::default(), allocator) };

        (source, ptr)
    }

    // Source with length MAX_LEN + 1 fails to parse.
    // Skip this test on 32-bit systems as impossible to allocate a source longer than `isize::MAX`.
    // Also skip running under Miri since it takes so long.
    #[cfg(target_pointer_width = "64")]
    #[cfg(not(miri))]
    #[test]
    fn overlong_source() {
        const LEN: usize = MAX_LEN + 1;

        // Create long source (MAX_LEN + 1 bytes)
        let allocator = Allocator::default();
        let (source, ptr) = filled_source(LEN, 0, "", "", &allocator);

        // Attempt to parse the source as a program - parsing should fail
        let ret = source.parse();

        assert!(ret.program.is_empty());
        assert!(ret.fatal_error);
        assert_eq!(ret.diagnostics.len(), 1);
        assert_eq!(ret.diagnostics.first().unwrap().to_string(), MAX_LEN_ERROR);

        drop(ret);

        // Create a 2nd `Source` from the same bytes, to avoid allocating and filling another 4 GiB.
        // SAFETY: `ptr` and `LEN` are the same as the 1st `Source` was created from.
        // The 1st `Source` has been consumed, and the `ParserReturn` it produced was dropped above,
        // so no reference to the bytes exists.
        // `allocator` has not been reset, so the bytes are still valid.
        let source =
            unsafe { Source::from_raw_parts(ptr, LEN, true, SourceType::default(), &allocator) };

        // Attempt to parse the source as an expression - parsing should fail
        let ret = source.parse_expression();

        assert!(ret.is_err());
        let diagnostics = ret.err().unwrap();
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics.first().unwrap().to_string(), MAX_LEN_ERROR);
    }

    // Source with length `MAX_LEN` parses OK.
    // This test takes over 1 minute on an M1 Macbook Pro unless compiled in release mode.
    // `not(debug_assertions)` is a proxy for detecting release mode.
    // Also skip running under Miri since it takes so long.
    #[cfg(not(debug_assertions))]
    #[cfg(not(miri))]
    #[test]
    fn legal_length_source() {
        // Build a source MAX_LEN bytes long which doesn't take too long to parse
        let allocator = Allocator::default();
        let (source, ptr) = filled_source(MAX_LEN, b'x', "x(/*", "*/)", &allocator);
        assert_eq!(source.len(), MAX_LEN);

        // Parse as a program
        let ret = source.parse();
        assert!(!ret.fatal_error);
        assert!(ret.diagnostics.is_empty());
        assert_eq!(ret.program.body.len(), 1);
        drop(ret);

        // Create a 2nd `Source` from the same bytes, to avoid allocating and filling another 4 GiB.
        // SAFETY: `ptr` and `MAX_LEN` are the same as the 1st `Source` was created from.
        // The 1st `Source` has been consumed, and the `ParserReturn` it produced was dropped above,
        // so no reference to the bytes exists.
        // `allocator` has not been reset, so the bytes are still valid.
        let source = unsafe {
            Source::from_raw_parts(ptr, MAX_LEN, true, SourceType::default(), &allocator)
        };

        // Parse as an expression
        let ret = source.parse_expression();
        assert!(ret.is_ok());
        let expr = ret.ok().unwrap();
        assert!(matches!(expr, Expression::CallExpression(_)));
    }

    // Where the lexer cannot lex any further it emits `Undetermined`, and no `Eof` follows.
    // That final token ends the input just as `Eof` does, so it is discarded, and discarding it
    // must not take the real token before it with it.
    #[test]
    fn tokens_when_lexing_ends_in_error() {
        let allocator = Allocator::default();
        let source = Source::from_str("foo();\n'unterminated", SourceType::default(), &allocator);
        let ret = source.parse_with_config(ParseOptions::default(), config::TokensParserConfig);

        assert!(!ret.fatal_error);
        assert_eq!(ret.diagnostics.len(), 1);
        assert_eq!(ret.diagnostics.first().unwrap().to_string(), "Unterminated string");

        let tokens = ret
            .tokens
            .iter()
            .map(|token| (token.kind(), token.start(), token.end()))
            .collect::<Vec<_>>();
        assert_eq!(
            tokens,
            [
                (Kind::Ident, 0, 3),
                (Kind::LParen, 3, 4),
                (Kind::RParen, 4, 5),
                (Kind::Semicolon, 5, 6),
            ]
        );
    }

    #[test]
    fn tokens_after_unambiguous_await_reparse() {
        for source_text in [
            "await /x/u; export {};",
            // Reparsing merges `/a/`, but splits `/b/g`, increasing the token count.
            "await /a/ /b/g; export {};",
            "before(); await /a/ /b/g; between(); await /x/u; export {}; tail();",
            "before(); await /x/u; after(); export {}; tail();",
            "before(); await /x/u; between(); await /y/g; export {}; tail();",
            "await /x/u\nawait /y/g\nexport {};",
            "await\nawait /x/u; export {};",
            "before(); await\nawait /x/u; between(); await\nawait /y/g; export {}; tail();",
            "const x = await /x/u; between(); const y = await /y/g; export {};",
            "/before/.test(await /x/u); /after/.test('after'); export {};",
            "await /x/u, import.meta;",
            "#!/usr/bin/env node\n'use strict';\nawait /* regexp */ /x/u; export {};",
            "export {}; await /x/u;",
        ] {
            let allocator = Allocator::default();
            let parse = |source_type| {
                let source = Source::from_str(source_text, source_type, &allocator);
                source.parse_with_config(ParseOptions::default(), config::TokensParserConfig)
            };
            let unambiguous = parse(SourceType::unambiguous());
            let module = parse(SourceType::mjs());
            assert_eq!(unambiguous.tokens.as_slice(), module.tokens.as_slice(), "{source_text}");
        }
    }

    // A fatal error fast-forwards the lexer to end of file. Re-lexing the `}` of a template
    // substitution after that would derive a token position from the moved cursor, and so
    // overwrite an unrelated token in the collected stream.
    #[test]
    fn tokens_when_template_substitution_fails() {
        let allocator = Allocator::default();
        let source = Source::from_str("`${}`", SourceType::default(), &allocator);
        let ret = source.parse_with_config(ParseOptions::default(), config::TokensParserConfig);

        assert!(ret.fatal_error);
        assert!(ret.tokens.is_empty());
    }

    fn nested_type_source() -> String {
        format!("type Z={}1{}", "([a=0 as ".repeat(20), "]) => 0".repeat(20))
    }

    #[test]
    fn rewind_limit_stops_pathological_nested_types() {
        let allocator = Allocator::default();
        let source_text = nested_type_source();
        let ret = Source::from_str(&source_text, SourceType::ts(), &allocator).parse();

        assert!(ret.fatal_error);
        assert!(
            ret.diagnostics.iter().any(|d| d.to_string().contains("rewind limit")),
            "{:?}",
            ret.diagnostics
        );
    }

    #[test]
    fn rewind_limit_does_not_charge_comparisons_for_fatal_eof_jump() {
        let allocator = Allocator::default();
        let source_text = "a < (b);\n".repeat(1000);
        let ret = Source::from_str(&source_text, SourceType::ts(), &allocator).parse();

        assert!(!ret.fatal_error);
        assert!(ret.diagnostics.is_empty(), "{:?}", ret.diagnostics);
    }

    #[test]
    fn rewind_limit_charges_lexer_only_rescans() {
        let allocator = Allocator::default();
        let source_text = "static\n".repeat(2000);
        let ret = Source::from_str(&source_text, SourceType::ts(), &allocator).parse();

        assert!(ret.fatal_error);
        assert!(ret.diagnostics.iter().any(|d| d.to_string().contains("rewind limit")));
    }

    #[test]
    fn rewind_limit_diagnostic_survives_lexer_error() {
        let allocator = Allocator::default();
        let source_text = format!("'\\u{{zz}}';\n{}", nested_type_source());
        let ret = Source::from_str(&source_text, SourceType::ts(), &allocator).parse();

        assert!(ret.fatal_error);
        assert!(
            ret.diagnostics.iter().any(|d| d.to_string().contains("rewind limit")),
            "{:?}",
            ret.diagnostics
        );
    }

    #[test]
    fn rewind_limit_replaces_restored_script_fatal_error() {
        let allocator = Allocator::default();
        let source_text = format!("await x;\n{}\n", nested_type_source());
        let ret = Source::from_str(&source_text, SourceType::ts(), &allocator).parse();

        assert!(ret.fatal_error);
        assert!(
            ret.diagnostics.iter().any(|d| d.to_string().contains("rewind limit")),
            "{:?}",
            ret.diagnostics
        );
        assert_eq!(ret.diagnostics.len(), 1, "{:?}", ret.diagnostics);
    }

    #[test]
    fn rewind_limit_applies_to_expression_parser() {
        let allocator = Allocator::default();
        let nested = nested_type_source();
        let rhs = nested.strip_prefix("type Z=").unwrap();
        let source_text = format!("x as ({rhs})");
        let errors = Source::from_str(&source_text, SourceType::ts(), &allocator)
            .parse_expression_with_options(ParseOptions::default())
            .expect_err("expected rewind limit error");

        assert!(errors.iter().any(|d| d.to_string().contains("rewind limit")), "{errors:?}");
    }

    #[test]
    fn rewind_limit_can_be_tightened_or_disabled() {
        let allocator = Allocator::default();
        let source_text = "static\n".repeat(1000);

        let default_ret = Source::from_str(&source_text, SourceType::ts(), &allocator)
            .parse_with_options(ParseOptions::default());
        assert!(default_ret.fatal_error);

        let zero_ret = Source::from_str(&source_text, SourceType::ts(), &allocator)
            .parse_with_options(ParseOptions { rewind_limit: 0, ..ParseOptions::default() });
        assert!(zero_ret.fatal_error);

        let unlimited_ret = Source::from_str(&source_text, SourceType::ts(), &allocator)
            .parse_with_options(ParseOptions { rewind_limit: u64::MAX, ..ParseOptions::default() });
        assert!(!unlimited_ret.fatal_error);
    }
}
