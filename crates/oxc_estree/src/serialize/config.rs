/// The program consumes any leftover comments after its children have been
/// serialized. Its actual ID (zero) is also used by synthetic nodes.
pub const PROGRAM_COMMENT_ID: u32 = u32::MAX;

/// Trait for configs for AST serialization.
pub trait Config {
    const COMMENTS: bool = false;

    /// Consume the comments for one ESTree node. A flattened wrapper can contribute
    /// additional comments immediately before this call.
    fn take_comments(&mut self, _id: u32, _depth: usize) -> impl super::ESTree + use<Self> {}

    fn append_comments(&mut self, _id: u32, _dangling: bool) {}

    /// Remember a null array element's comments until its enclosing array ends.
    fn record_elision(&mut self, _id: u32, _array_depth: usize) {}

    fn new(include_ts_fields: bool, ranges: bool) -> Self;

    /// `true` if output should contain TS fields.
    fn include_ts_fields(&self) -> bool;

    /// `true` if should record paths to `Literal` nodes that need fixing on JS side.
    fn fixes(&self) -> bool;

    /// Get whether output should contain `range` fields.
    fn ranges(&self) -> bool;
}

/// Config for serializing AST without fixes.
pub struct ConfigNoFixes {
    include_ts_fields: bool,
    ranges: bool,
}

impl Config for ConfigNoFixes {
    #[inline(always)]
    fn new(include_ts_fields: bool, ranges: bool) -> Self {
        Self { include_ts_fields, ranges }
    }

    #[inline(always)]
    fn include_ts_fields(&self) -> bool {
        self.include_ts_fields
    }

    #[inline(always)]
    fn fixes(&self) -> bool {
        false
    }

    #[inline(always)]
    fn ranges(&self) -> bool {
        self.ranges
    }
}

/// Config for serializing AST with fixes.
pub struct ConfigFixes {
    include_ts_fields: bool,
    ranges: bool,
}

impl Config for ConfigFixes {
    #[inline(always)]
    fn new(include_ts_fields: bool, ranges: bool) -> Self {
        Self { include_ts_fields, ranges }
    }

    #[inline(always)]
    fn include_ts_fields(&self) -> bool {
        self.include_ts_fields
    }

    #[inline(always)]
    fn fixes(&self) -> bool {
        true
    }

    #[inline(always)]
    fn ranges(&self) -> bool {
        self.ranges
    }
}
