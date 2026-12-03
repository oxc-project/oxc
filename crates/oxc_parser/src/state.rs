use rustc_hash::{FxHashMap, FxHashSet};

use oxc_allocator::{Allocator, ArenaVec};
use oxc_ast::ast::Expression;
use oxc_span::Span;

use crate::{js::CoverElement, top_level_await::StatementCheckpoint, ts::TypeArgumentLookahead};

/// The initializer and diagnostic span of a shorthand property awaiting cover validation.
pub struct CoverInitializedName<'a> {
    pub span: Span,
    pub initializer: Expression<'a>,
}

pub struct ParserState<'a> {
    /// Start offsets of arrow function heads whose `: Type =>` continuation was rejected, so
    /// that enclosing speculation does not try the same return type twice.
    pub not_parenthesized_arrow: FxHashSet<u32>,

    /// Start offsets of the arrow functions in the consequent of a TypeScript conditional
    /// expression that took a return type only because a `:` followed them, and whose return
    /// type also reads as arrow function parameters.
    ///
    /// That `:` may belong to an enclosing conditional expression, so
    /// `parse_ts_conditional_consequent` parses the consequent again without the rightmost
    /// one if no `:` follows it.
    pub colon_return_type_arrows: Vec<u32>,

    /// Elements of the `CoverParenthesizedExpressionAndArrowParameterList`s being parsed.
    ///
    /// A stack shared by nested cover lists: each list owns the elements above the length it
    /// recorded when it started, and removes them once the token after `)` decides whether
    /// they are arrow function parameters or a parenthesized expression.
    ///
    /// Kept in the arena, like `cover_parenthesized`, so that parsing a small file does not
    /// pay for heap allocations.
    pub cover_elements: ArenaVec<'a, CoverElement<'a>>,

    /// Whether an identifier named `await` was checked where `await` is not reserved.
    /// Tells whether the arguments of `async(…)` have to be parsed again as parameters.
    pub mentions_await: bool,

    /// Number of cover lists whose elements are currently being parsed.
    pub cover_depth: u32,

    /// Start offsets of the expressions directly inside parentheses that were parsed while an
    /// enclosing cover list was still undecided, in source order.
    ///
    /// `([(a)]) => 0` and `([(a) = 1]) => 0` are Syntax Errors, but the parentheses do not
    /// survive in the AST: `ParenthesizedExpression` is omitted without `preserve_parens`,
    /// and assignment targets never keep it.
    /// Like `cover_elements`, each cover list owns the entries above its recorded length.
    pub cover_parenthesized: ArenaVec<'a, u32>,

    /// Zero outside speculative expression type arguments; otherwise their nesting depth.
    pub type_argument_depth: u32,

    /// Allocated only after nested speculation fails or needs delimiter lookahead.
    pub type_argument_lookahead: Option<Box<TypeArgumentLookahead>>,

    /// Temporary storage for `CoverInitializedName` `({ foo = bar })`.
    /// Keyed by `ObjectProperty`'s span.start.
    pub cover_initialized_name: FxHashMap<u32, CoverInitializedName<'a>>,

    /// Trailing comma spans for `ArrayExpression` and `ObjectExpression` ending in a spread.
    /// Used for error reporting when covering a rest assignment target.
    /// Keyed by the expression start and consumed when checked.
    pub trailing_commas: FxHashMap<u32, Span>,

    /// `invalid_assignment` spans of the array, object and assignment expressions directly inside
    /// parentheses that `preserve_parens: false` omits, keyed by the expression start and sorted
    /// by it. Checked when covering a nested assignment target, as in `[([])] = x` and
    /// `[(a = b)] = x`.
    ///
    /// The span is the innermost parentheses around an array or object, or the assignment itself.
    /// The entries inside parentheses are removed when they close, and those of a statement when
    /// it ends: neither can be a nested assignment target anymore.
    pub parenthesized_targets: ArenaVec<'a, (u32, Span)>,

    /// Checkpoints of the top-level statements from the first with an `await` identifier on,
    /// when `sourceType` is `unambiguous` and no module syntax has been found yet.
    ///
    /// See `top_level_await.rs`.
    pub statement_checkpoints: Vec<StatementCheckpoint<'a>>,

    /// Flag to track if an `await` identifier was encountered during statement parsing.
    /// Used to determine if a statement needs to be stored for potential reparsing
    /// in unambiguous mode.
    pub encountered_await_identifier: bool,
}

impl<'a> ParserState<'a> {
    pub fn new(allocator: &'a Allocator) -> Self {
        Self {
            not_parenthesized_arrow: FxHashSet::default(),
            colon_return_type_arrows: Vec::new(),
            cover_elements: ArenaVec::new_in(&allocator),
            mentions_await: false,
            cover_depth: 0,
            cover_parenthesized: ArenaVec::new_in(&allocator),
            type_argument_depth: 0,
            type_argument_lookahead: None,
            cover_initialized_name: FxHashMap::default(),
            trailing_commas: FxHashMap::default(),
            parenthesized_targets: ArenaVec::new_in(&allocator),
            statement_checkpoints: Vec::new(),
            encountered_await_identifier: false,
        }
    }
}
