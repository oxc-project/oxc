use oxc_ecmascript::constant_evaluation::{ConstantValue, ValueType};
use oxc_str::Ident;
use oxc_syntax::{reference::ReferenceFlags, symbol::SymbolId};

use crate::peephole::PeepholeOptimizations;

/// The kind of fresh value a binding was initialized with, or `None` when the
/// value may alias another binding (or is untracked).
///
/// A fresh value cannot alias another binding, so a property write to a
/// provably-unused fresh local is normally unobservable and droppable. But the
/// *kind* matters: writing certain keys on a function/class/array throws a
/// strict-mode `TypeError` (non-writable own properties, the `caller` /
/// `arguments` poison) or has an observable value-domain effect (`Array`
/// `length`). The kind drives the key denylist in
/// `remove_unused_member_assignment` that keeps those writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FreshValueKind {
    /// Not a fresh value (may alias another binding), or not tracked.
    None,
    /// Function expression, arrow function, or function declaration
    /// (including generator and async forms).
    Function,
    /// Class expression or class declaration.
    Class,
    /// Object literal.
    Object,
    /// Array literal.
    Array,
}

/// Counts of a symbol's resolved references that are still in the AST.
///
/// `SymbolState`'s usage table holds one per symbol and keeps it exact:
/// minting a reference records it, adding `Read` counts the read, and
/// dropping a reference forgets it at once. A symbol value layers one rule on
/// top through `SymbolState::references`: a write dropped during the pass
/// still counts until the next one (see `SymbolValue::written`). Declaration
/// removal uses the live count (`TraverseCtx::symbol_has_no_live_references`);
/// that is sound because a merged write such as `var x; x = 1` → `var x = 1`
/// leaves no assignment behind. See
/// `TraverseCtx::debug_assert_reference_counts_current`.
///
/// Keep queries here so consumers do not have to coordinate related counters
/// or repeat the invariant that member-write target reads are a subset of all
/// reads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReferenceCounts {
    reads: u32,
    writes: u32,
    member_write_target_reads: u32,
    /// Resolved references still in the AST, reads and writes alike. Unlike
    /// `writes`, this drops when a write reference is dropped, so it answers
    /// "is the binding referenced at all" within a pass.
    live: u32,
}

impl ReferenceCounts {
    #[inline]
    pub fn record(&mut self, flags: ReferenceFlags) {
        debug_assert!(!flags.is_member_write_target() || flags.is_read());
        self.live += 1;
        if flags.is_read() {
            self.reads += 1;
        }
        if flags.is_write() {
            self.writes += 1;
        }
        if flags.is_member_write_target() {
            self.member_write_target_reads += 1;
        }
    }

    /// Count `Read` added to a reference that [`Self::record`] already counted.
    #[inline]
    pub fn add_read(&mut self) {
        self.reads += 1;
    }

    /// Undo [`Self::record`] for a reference that left the AST.
    #[inline]
    pub fn forget(&mut self, flags: ReferenceFlags) -> bool {
        debug_assert!(self.live > 0);
        self.live -= 1;
        let became_unused = self.live == 0;
        if flags.is_read() {
            debug_assert!(self.reads > 0);
            self.reads -= 1;
        }
        if flags.is_write() {
            debug_assert!(self.writes > 0);
            self.writes -= 1;
        }
        if flags.is_member_write_target() {
            debug_assert!(self.member_write_target_reads > 0);
            self.member_write_target_reads -= 1;
        }
        became_unused
    }

    /// Transforms can't tell counts with the same limits apart.
    pub fn limits(self) -> impl PartialEq {
        // `can_inline_number` depends on up to three reads.
        (
            self.reads.min(4),
            self.has_writes(),
            self.is_unused(),
            self.has_only_member_write_target_reads(),
        )
    }

    /// These counts, but with at least one write when `written` is set.
    #[inline]
    #[must_use]
    pub fn with_written(mut self, written: bool) -> Self {
        if written && self.writes == 0 {
            self.writes = 1;
        }
        self
    }

    /// No resolved reference to the binding is left in the AST.
    #[inline]
    pub fn is_unused(self) -> bool {
        self.live == 0
    }

    #[inline]
    pub fn live_references(self) -> usize {
        self.live as usize
    }

    #[inline]
    pub fn has_reads(self) -> bool {
        self.reads > 0
    }

    #[inline]
    pub fn has_writes(self) -> bool {
        self.writes > 0
    }

    #[inline]
    pub fn has_single_read(self) -> bool {
        self.reads == 1
    }

    #[inline]
    pub fn has_multiple_reads(self) -> bool {
        self.reads > 1
    }

    #[inline]
    pub fn has_only_member_write_target_reads(self) -> bool {
        self.writes == 0 && self.reads == self.member_write_target_reads
    }
}

#[derive(Debug, Clone, Copy)]
pub enum ValueOrigin {
    Other,
    InitializedLocal,
    /// IIFE arguments stay at the call site, so their constants guide folding but are not inlined.
    IifeArgument,
    /// A bare `let` (including a removable `= undefined`) with no earlier
    /// reference in traversal order. Hoisted functions can still capture it.
    BareLet,
    /// Inert class initializer at a straight-line declarator in its own binding scope.
    /// Only later reads in that body during the in-order walk may use this fact.
    /// `derived` records that the default constructor also calls its current superclass.
    InertClass {
        derived: bool,
    },
}

#[derive(Debug)]
pub enum InitializedValue<'a> {
    Constant(ConstantValue<'a>),
    LocalAlias(Ident<'a>, SymbolId),
    StablePrimitive(ValueType),
}

/// How much a [`SymbolValue`] says about the value, for the reads that depend on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ValueKnowledge {
    Nothing,
    Object,
    Falsy,
    StablePrimitive,
    Alias,
    Constant,
}

#[derive(Debug)]
pub struct SymbolValue<'a> {
    pub origin: ValueOrigin,
    pub initialized_value: Option<InitializedValue<'a>>,

    /// The `initialized_constant` originates from the implicit `undefined` of
    /// a declaration with no initializer, possibly through direct aliases.
    /// Textually inlining such a read prints `void 0` — longer than a mangled
    /// identifier read — and can also preempt more profitable alias collapsing,
    /// so `inline_identifier_reference` skips it (rolldown#10174).
    /// Constant-driven folds (`if (x)`, `x === void 0`, `return x`) are
    /// unaffected: they resolve the value through `initialized_constant`.
    pub implicit_undefined: bool,

    /// The binding had a write when this value was initialized, or gained
    /// one later in the pass.
    ///
    /// Read counts live in [`crate::symbol_state::SymbolState::references`]
    /// and drop as soon as a reference leaves the AST. A dropped write does
    /// not always drop the write: merging `var x; x = 1` into `var x = 1`
    /// moves the value into an initializer that `initialized_constant` never
    /// saw. So for a value, a write stays counted until the next pass.
    pub written: bool,

    /// The kind of fresh value the symbol holds (cannot alias another binding),
    /// or `FreshValueKind::None` when the value may alias. Set for function/class
    /// declarations and variable declarations initialized with
    /// object/array/function/class literals. See `FreshValueKind`.
    pub kind: FreshValueKind,

    /// The symbol is provably falsy in **boolean context** but not necessarily
    /// foldable in value context. Set for a write-once binding with a falsy
    /// constant initializer whose `initialized_constant` was withheld (a hoisted
    /// `var` whose declarative prelude isn't clean): a read before the
    /// initializer sees `undefined`, but `undefined` and the falsy init are
    /// indistinguishable inside `if (x)` / `x ? …` / `!x`, so such reads fold to
    /// `false` there. See `minimize_expression_in_boolean_context` / #14001.
    pub boolean_falsy: bool,
}

impl<'a> SymbolValue<'a> {
    pub fn knowledge(&self) -> ValueKnowledge {
        match &self.initialized_value {
            Some(InitializedValue::Constant(_)) => ValueKnowledge::Constant,
            Some(InitializedValue::LocalAlias(..)) => ValueKnowledge::Alias,
            Some(InitializedValue::StablePrimitive(_)) => ValueKnowledge::StablePrimitive,
            None if self.boolean_falsy => ValueKnowledge::Falsy,
            None if self.kind == FreshValueKind::Object => ValueKnowledge::Object,
            None => ValueKnowledge::Nothing,
        }
    }

    pub fn stable_primitive_type(&self) -> Option<ValueType> {
        match self.initialized_value {
            Some(InitializedValue::StablePrimitive(ty)) => Some(ty),
            _ => None,
        }
    }

    pub fn initialized_constant(&self) -> Option<&ConstantValue<'a>> {
        match &self.initialized_value {
            Some(InitializedValue::Constant(value)) => Some(value),
            _ => None,
        }
    }

    /// Constants with one read can always be inlined without duplication:
    /// `const value = "a long string"; use(value)` -> `use("a long string")`.
    ///
    /// With multiple reads, only cheap numeric literals, strings with `len() <= 3`,
    /// booleans, `null`, and `undefined` can be inlined. Bindings with writes or an
    /// implicit `undefined` cannot be inlined.
    ///
    /// A declaration that stays in the output whatever its references, such as
    /// a module export or a Script global, gets no such exemption: every inlined
    /// copy, even of a single read, duplicates the constant. `retained_name_len`
    /// is then `Some` with the length the name is expected to print with, and
    /// beyond the cheap constants above, a constant is inlined only when it
    /// prints no longer than that name.
    ///
    /// Inspired by [esbuild's constant inliner][esbuild] and [SWC's variable inliner][swc].
    ///
    /// [esbuild]: https://github.com/evanw/esbuild/blob/f6058f8364fe7ab91ca57a83e02577ed74c9cae4/internal/js_ast/js_ast.go#L1650-L1685
    /// [swc]: https://github.com/swc-project/swc/blob/6c778430811853d4feee2ab3af1473669deb7b2a/crates/swc_ecma_minifier/src/compress/optimize/inline.rs#L277-L295
    pub fn can_inline_initialized_constant(
        &self,
        references: ReferenceCounts,
        retained_name_len: Option<usize>,
    ) -> bool {
        if matches!(self.origin, ValueOrigin::IifeArgument)
            || references.has_writes()
            || self.implicit_undefined
        {
            return false;
        }
        let Some(constant) = self.initialized_constant() else { return false };
        Self::can_inline_constant(constant, references, retained_name_len)
    }

    pub fn can_inline_constant(
        constant: &ConstantValue<'_>,
        references: ReferenceCounts,
        retained_name_len: Option<usize>,
    ) -> bool {
        if retained_name_len.is_none() && references.has_single_read() {
            return true;
        }
        let cheap = match constant {
            ConstantValue::Number(value) => Self::can_inline_number(*value, references),
            ConstantValue::BigInt(_) => false,
            // A lone surrogate is 3 bytes but prints as a 6-character escape.
            ConstantValue::String(s) => s.as_str().is_some_and(|s| s.len() <= 3),
            ConstantValue::Boolean(_) | ConstantValue::Undefined | ConstantValue::Null => true,
        };
        match retained_name_len {
            None => cheap,
            // The declaration is retained, so the value has to be no longer
            // than the name at every read. The cheap-constant exception is only
            // valid when the declaration can be removed.
            Some(name_len) => {
                Self::printed_len_upper_bound(constant).is_some_and(|len| len <= name_len)
            }
        }
    }

    /// An upper bound of the printed length of a number or a string. `None`
    /// for anything else.
    fn printed_len_upper_bound(constant: &ConstantValue<'_>) -> Option<usize> {
        match constant {
            ConstantValue::Number(value) if value.is_nan() => Some(3),
            ConstantValue::Number(value) if value.is_infinite() => Some(6),
            ConstantValue::Number(value) => {
                PeepholeOptimizations::number_literal_source_len(*value)
            }
            ConstantValue::String(s) => {
                let chars = s.as_str()?.chars().map(|c| match c {
                    '\\' | '\'' | '"' | '`' | '$' => 2,
                    ' '..='~' => 1,
                    // `\uXXXX` for each UTF-16 code unit at most.
                    _ => 6 * c.len_utf16(),
                });
                Some(2 + chars.sum::<usize>())
            }
            // Minified codegen prints these as `!0`, `!1`, `null`, and `void 0`.
            ConstantValue::Boolean(_) => Some(2),
            ConstantValue::Null => Some(4),
            ConstantValue::Undefined => Some(6),
            ConstantValue::BigInt(_) => None,
        }
    }

    /// Keep inlining short numbers even with many reads: names can be longer
    /// than one byte, especially in scripts. For longer numbers, removing
    /// `var x=N;` and the first read leaves eight bytes for extra copies:
    /// `(printed_len - 1) * (reads - 1) <= 8` for a one-byte mangled name.
    fn can_inline_number(value: f64, references: ReferenceCounts) -> bool {
        if (-99.0..=999.0).contains(&value) && value.fract() == 0.0 {
            return true;
        }
        let max_len = match references.reads {
            2 => 9,
            3 => 5,
            _ => 3,
        };
        PeepholeOptimizations::number_literal_source_len(value).is_some_and(|len| len <= max_len)
    }
}
