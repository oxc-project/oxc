//! Structs and macros for searching source for combinations of byte values.
//!
//! * `SafeByteMatchTable` is a lookup table type for byte values.
//! * The `safe_byte_match_table!` macro creates those tables at compile time.
//! * The `byte_search!` macro searches source text for the first byte matching a
//!   `SafeByteMatchTable`.

/// Batch size for searching
pub const SEARCH_BATCH_SIZE: usize = 16;

/// Safe byte matcher lookup table.
///
/// Create table at compile time as a `static` or `const` with `safe_byte_match_table!` macro.
/// Test bytes against table with `SafeByteMatchTable::matches`.
/// Or use `byte_search!` macro to search for first matching byte in source.
///
/// `byte_search!` using this table is guaranteed to leave `lexer.source` positioned on a UTF-8
/// character boundary, provided that its starting position is already on a UTF-8 character
/// boundary.
///
/// To make this guarantee, one of the following must be true:
///
/// 1. Table contains `true` for all byte values 192 - 247
///    i.e. first byte of any multi-byte Unicode character matches.
///    (NB: 248 - 255 cannot occur in UTF-8 strings)
///    e.g.
///    * `safe_byte_match_table!(|b| b >= 192)`
///    * `safe_byte_match_table!(|b| !b.is_ascii())`
///
/// 2. Table contains `false` for all byte values 128 - 191
///    i.e. the continuation bytes of any multi-byte Unicode chars will be consumed in full.
///    e.g.
///    * `safe_byte_match_table!(|b| b < 128 || b >= 192)`
///    * `safe_byte_match_table!(|b| b.is_ascii())`
///    * `safe_byte_match_table!(|b| b == ' ' || b == '\t')`
///
/// This is statically checked by `SafeByteMatchTable::new`, and will fail to compile if match
/// pattern does not satisfy one of the above.
///
/// # NUL bytes
///
/// Source text is followed by zero bytes of padding (see `LexerSource`), and `byte_search!`
/// relies on finding the first of them to stop a search at the end of the source text.
/// So the table which `byte_search!` searches with (`search_table`) matches 0, whatever
/// the pattern is. `matches_nul` records whether the pattern itself matches 0. If it does not,
/// `byte_search!` skips over NUL characters in the source text.
///
/// [`SafeByteMatchTable::matches`] tests a byte against the pattern, not against `search_table`.
///
/// # Examples
/// ```rust,ignore
/// use crate::lexer::search::{SafeByteMatchTable, safe_byte_match_table};
///
/// static NOT_ASCII: SafeByteMatchTable = safe_byte_match_table!(|b| !b.is_ascii());
/// assert_eq!(NOT_ASCII.matches(b'X'), false);
/// assert_eq!(NOT_ASCII.matches(192), true);
///
/// impl<'a> Lexer<'a> {
///   fn eat_ascii(&mut self) {
///     // NB: Using `byte_search!` macro with a `SafeByteMatchTable` is safe
///     byte_search! {
///       lexer: self,
///       table: NOT_ASCII,
///       handle_match: |matched_byte, start| {},
///       handle_eof: |start| {},
///     };
///   }
/// }
/// ```
#[repr(C, align(64))]
pub struct SafeByteMatchTable {
    /// `true` for each byte value which the pattern matches, and for 0.
    search_table: [bool; 256],
    /// `true` if the pattern matches 0.
    matches_nul: bool,
}

impl SafeByteMatchTable {
    // Create new `SafeByteMatchTable`.
    pub const fn new(bytes: [bool; 256]) -> Self {
        let mut table = Self { search_table: [false; 256], matches_nul: bytes[0] };

        // Check if contains either:
        // 1. `true` for all byte values 192..248
        // 2. `false` for all byte values 128..192
        let mut unicode_start_all_match = true;
        let mut unicode_cont_all_no_match = true;

        let mut i = 0;
        loop {
            let matches = bytes[i];
            table.search_table[i] = matches;

            if matches {
                if i >= 128 && i < 192 {
                    unicode_cont_all_no_match = false;
                }
            } else if i >= 192 && i < 248 {
                unicode_start_all_match = false;
            }

            i += 1;
            if i == 256 {
                break;
            }
        }

        assert!(
            unicode_start_all_match || unicode_cont_all_no_match,
            "Cannot create a `SafeByteMatchTable` with an unsafe pattern"
        );

        // The first byte of padding after the source text must end a search
        table.search_table[0] = true;

        table
    }

    /// Declare that using this table for searching is safe.
    /// `byte_search!` calls `.use_table()` on the table it is provided.
    #[expect(clippy::unused_self)]
    #[inline]
    pub const fn use_table(&self) {}

    /// Test a value against this `SafeByteMatchTable`'s pattern.
    ///
    /// This costs a comparison more than a lookup in a plain table does.
    /// Use a `[bool; 256]` instead for a table which is not searched with.
    #[inline]
    pub const fn matches(&self, b: u8) -> bool {
        self.search_table[b as usize] && (b != 0 || self.matches_nul)
    }

    /// Test a value against the pattern, where 0 always passes the test.
    /// `byte_search!` searches with this.
    #[inline]
    pub const fn matches_or_is_nul(&self, b: u8) -> bool {
        self.search_table[b as usize]
    }

    /// Returns `true` if this `SafeByteMatchTable`'s pattern matches 0.
    #[inline]
    pub const fn matches_nul(&self) -> bool {
        self.matches_nul
    }
}

/// Macro to create a `SafeByteMatchTable` at compile time.
///
/// `safe_byte_match_table!(|b| !b.is_ascii())` expands to:
///
/// ```rust,ignore
/// {
///   use crate::lexer::search::SafeByteMatchTable;
///   #[allow(clippy::eq_op, clippy::allow_attributes)]
///   const TABLE: SafeByteMatchTable = SafeByteMatchTable::new([
///     (!0u8.is_ascii()),
///     (!1u8.is_ascii()),
///     /* ... */
///     (!255u8.is_ascii()),
///   ]);
///   TABLE
/// }
/// ```
macro_rules! safe_byte_match_table {
    (|$byte:ident| $res:expr) => {{
        use crate::lexer::search::SafeByteMatchTable;
        // Clippy creates warnings because e.g. `safe_byte_match_table!(|b| b == 0)`
        // is expanded to `SafeByteMatchTable([0 == 0, ... ])`
        #[allow(clippy::eq_op, clippy::allow_attributes)]
        const TABLE: SafeByteMatchTable = seq_macro::seq!($byte in 0u8..=255 {
            SafeByteMatchTable::new([#($res,)*])
        });
        TABLE
    }};
}
pub(crate) use safe_byte_match_table;

/// Macro to search for first byte matching a `SafeByteMatchTable`.
///
/// Search processes source in batches of `SEARCH_BATCH_SIZE` bytes for speed.
///
/// Source text is followed by at least `SEARCH_BATCH_SIZE` zero bytes of padding
/// (see `LexerSource`), so a batch can always be read, however close to the end of the source
/// text it starts. The search does not check how many bytes of source text remain. Instead,
/// the table matches 0 (see `SafeByteMatchTable`), so the search always stops at the first byte
/// of padding, if not before. That is the only place where it checks for the end of the source
/// text, so that check costs nothing until a zero byte is found.
///
/// This is a macro rather than a function because searching is a bit faster when all the code
/// is in a single function, and some parts (e.g. `continue_if`) can be statically removed by
/// the compiler if they're not used.
///
/// Used as follows:
///
/// ```rust,ignore
/// static NOT_STUFF_TABLE: SafeByteMatchTable = safe_byte_match_table!(|b| !is_stuff(b));
///
/// impl<'a> Lexer<'a> {
///   fn eat_stuff(&mut self) -> bool {
///     let matched_byte = byte_search! {
///       lexer: self,
///       table: NOT_STUFF_TABLE,
///       handle_eof: {
///         // No bytes from start position to end of source matched the table.
///         // `lexer.source` is now positioned at EOF.
///         // Evaluate to a `u8` which macro call will evaluate to.
///         0xFF
///         // Or can `return` from enclosing function e.g. `return false;`
///       },
///     };
///
///     // Matching byte has been found.
///     // `matched_byte` is `u8` value of first byte which matched the table
///     // (or `0xFF` if EOF, because `handle_eof` evaluates to `0xFF`).
///     // `lexer.source` is now positioned on first matching byte.
///     // Handle the next matching byte (deal with any special cases).
///     matched_byte == b'X'
///   }
/// }
/// ```
///
/// or provide the `SourcePosition` to start searching from:
///
/// ```rust,ignore
/// impl<'a> Lexer<'a> {
///   fn eat_stuff(&mut self) -> bool {
///     let start = unsafe { self.source.position().add(1) };
///     let matched_byte = byte_search! {
///       lexer: self,
///       table: NOT_STUFF_TABLE,
///       start: start,
///       handle_eof: {
///         // No bytes from start position to end of source matched the table.
///         // `lexer.source` is now positioned at EOF.
///         return false;
///       },
///     };
///
///     // Matching byte has been found.
///     // `matched_byte` is `u8` value of first byte which matched the table.
///     // `lexer.source` is now positioned on first matching byte.
///     // Handle the next matching byte (deal with any special cases).
///     matched_byte == b'X'
///   }
/// }
/// ```
///
/// Can also add a block to decide whether to continue searching for some matches:
///
/// ```rust,ignore
/// impl<'a> Lexer<'a> {
///   fn eat_stuff(&mut self) -> bool {
///     let matched_byte = byte_search! {
///       lexer: self,
///       table: NOT_STUFF_TABLE,
///       continue_if: (matched_byte, pos) {
///         // Matching byte found. Decide whether it's really a match.
///         // Return `true` to continue searching, or `false` to end search.
///         // NB: `lexer.source` has NOT been updated at this point.
///         if matched_byte == 0xE2 {
///           // Only match a specific Unicode char (in this case 0xE2, 0x80, 0xA8).
///           // `pos` is not at EOF here, and reading past the end of the source text
///           // reads padding, which is 0.
///           unsafe { pos.add(1).read2() != [0x80, 0xA8] }
///         } else {
///           // End search for all other possibilities
///           false
///         }
///       },
///       handle_eof: {
///         // No bytes from start position to end of source matched the table.
///         // `lexer.source` is now positioned at EOF.
///         return false;
///       },
///     };
///
///     // Matching byte has been found.
///     // `matched_byte` is `u8` value of first byte which matched the table.
///     // `lexer.source` is now positioned on first matching byte.
///     // Handle the next matching byte (deal with any special cases).
///     matched_byte == b'X'
///   }
/// }
/// ```
///
/// Where the table's pattern matches 0, `handle_eof` can be omitted:
///
/// ```rust,ignore
/// impl<'a> Lexer<'a> {
///   fn eat_stuff(&mut self) -> bool {
///     let matched_byte = byte_search! {
///       lexer: self,
///       table: NOT_STUFF_TABLE,
///     };
///
///     // `matched_byte` is `u8` value of first byte which matched the table,
///     // or 0 if no byte matched before the end of the source.
///     // `lexer.source` is now positioned on that byte, or at EOF.
///     matched_byte == b'X'
///   }
/// }
/// ```
///
/// This search does not check for the end of the source at all. A NUL character in the source
/// and the end of the source both end the search, and both produce 0. So it's for where
/// the two are handled the same way, or where what follows the search tells them apart
/// (e.g. dispatching on the byte to a byte handler). `continue_if` is not supported.
///
/// Where the table's pattern does not match 0, the same search is available by replacing
/// `handle_eof` with `stop_at_nul: true`. The search still ends at a NUL character, or the end
/// of the source, and produces 0. The caller must tell the two apart, and continue the search
/// if it is a NUL character. This is for where the byte which is searched for is tested first,
/// so that the test for 0 is off the common path.
///
/// # SAFETY
///
/// This macro consumes bytes from `lexer.source` according to the provided `SafeByteMatchTable`.
///
/// The `start` position must be on a UTF-8 character boundary. The overloads without an explicit
/// `start` use the current position of `lexer.source`.
///
/// Using `byte_search!` with the provided `SafeByteMatchTable` is guaranteed to leave
/// `lexer.source` positioned on a UTF-8 character boundary when entering `handle_match`, which
/// makes the internal calls to `LexerSource`'s unsafe methods sound.
macro_rules! byte_search {
    // Without `handle_eof`. Table must match 0.
    // `start` is calculated from current position of `lexer.source`.
    (
        lexer: $lexer:ident,
        table: $table:ident,
    ) => {{
        let start = $lexer.source.position();
        byte_search! {
            lexer: $lexer,
            table: $table,
            start: start,
        }
    }};

    // Without `handle_eof`, with provided `start` position. Table must match 0.
    (
        lexer: $lexer:ident,
        table: $table:ident,
        start: $start:ident,
    ) => {{
        // Without `handle_eof`, a zero byte ends the search, so the pattern must match 0
        const { assert!($table.matches_nul()) };

        byte_search! {
            lexer: $lexer,
            table: $table,
            start: $start,
            stop_at_nul: true,
        }
    }};

    // Without `handle_eof`, with provided `start` position. Search stops at a zero byte,
    // whether table matches 0 or not.
    (
        lexer: $lexer:ident,
        table: $table:ident,
        start: $start:ident,
        stop_at_nul: true,
    ) => {{
        // SAFETY: See the implementation with `handle_eof` below, for why reading a batch
        // from `pos`, and advancing `pos`, cannot go out of bounds, and why the search ends
        // on a UTF-8 character boundary.
        #[allow(clippy::unnecessary_safety_comment, clippy::allow_attributes)]
        $table.use_table();

        let mut pos = $start;
        // Silence warnings if macro called in unsafe code
        #[allow(unused_unsafe, clippy::unnecessary_safety_comment, clippy::allow_attributes)]
        let byte = 'outer: loop {
            // SAFETY: See above
            let batch = unsafe { pos.slice(crate::lexer::search::SEARCH_BATCH_SIZE) };
            for (i, &byte) in batch.iter().enumerate() {
                if $table.matches_or_is_nul(byte) {
                    // SAFETY: See above
                    pos = unsafe { pos.add(i) };
                    break 'outer byte;
                }
            }
            // No match in batch - search next batch.
            // SAFETY: See above
            pos = unsafe { pos.add(crate::lexer::search::SEARCH_BATCH_SIZE) };
        };

        // Advance `lexer.source`'s position up to `pos`, consuming unmatched bytes
        $lexer.source.set_position(pos);

        byte
    }};

    // Simple version.
    // `start` is calculated from current position of `lexer.source`.
    (
        lexer: $lexer:ident,
        table: $table:ident,
        handle_eof: $eof_handler:expr,
    ) => {{
        let start = $lexer.source.position();
        byte_search! {
            lexer: $lexer,
            table: $table,
            start: start,
            continue_if: (byte, pos) false,
            handle_eof: $eof_handler,
        }
    }};

    // With `continue_if`.
    // `start` is calculated from current position of `lexer.source`.
    (
        lexer: $lexer:ident,
        table: $table:ident,
        continue_if: ($byte:ident, $pos:ident) $should_continue:expr,
        handle_eof: $eof_handler:expr,
    ) => {{
        let start = $lexer.source.position();
        byte_search! {
            lexer: $lexer,
            table: $table,
            start: start,
            continue_if: ($byte, $pos) $should_continue,
            handle_eof: $eof_handler,
        }
    }};

    // With provided `start` position
    (
        lexer: $lexer:ident,
        table: $table:ident,
        start: $start:ident,
        handle_eof: $eof_handler:expr,
    ) => {
        byte_search! {
            lexer: $lexer,
            table: $table,
            start: $start,
            continue_if: (byte, pos) false,
            handle_eof: $eof_handler,
        }
    };

    // Actual implementation - with both `start` and `continue_if`
    (
        lexer: $lexer:ident,
        table: $table:ident,
        start: $start:ident,
        continue_if: ($byte:ident, $pos:ident) $should_continue:expr,
        handle_eof: $eof_handler:expr,
    ) => {{
        // SAFETY:
        // The caller must provide `$start` on a UTF-8 character boundary. Given that precondition,
        // `$table` is always a `SafeByteMatchTable`, so it's guaranteed that `lexer.source` will be
        // positioned on a UTF-8 character boundary before `handle_match` is called. Therefore we
        // can assume this is taken care of and wrap the calls to unsafe functions in this macro
        // with `unsafe {}`.
        #[allow(clippy::unnecessary_safety_comment, clippy::allow_attributes)]
        $table.use_table();

        let mut $pos = $start;
        // Silence warnings if macro called in unsafe code
        #[allow(unused_unsafe, clippy::unnecessary_safety_comment, clippy::allow_attributes)]
        'outer: loop {
            // Search a batch of `SEARCH_BATCH_SIZE` bytes.
            //
            // `'inner: loop {}` is not a real loop - it always exits on first turn.
            // Only using `loop {}` so that can use `break 'inner` to get out of it.
            // This allows complex logic of `$should_continue` and `$match_handler` to be
            // outside the `for` loop, keeping it as minimal as possible, to encourage
            // compiler to unroll it.
            //
            // SAFETY:
            // `$pos` is in bounds of the source text, or at its end, at the start of each turn
            // of `'outer` loop (see below). Source text is followed by at least
            // `SEARCH_BATCH_SIZE` bytes of padding, so `SEARCH_BATCH_SIZE` bytes can be read
            // from `$pos`. `batch` is not used after this turn of the loop.
            //
            // All bytes of `batch` before the first one which matches are non-zero, because
            // the table matches 0. The byte at the end of the source text is 0 (the first byte
            // of padding). So all bytes of `batch` before the first one which matches,
            // and that byte itself, are in bounds of the source text, or at its end.
            // So if byte `i` is the first which matches, `$pos + i` is in bounds, or at the end.
            // If no byte matches, `$pos + SEARCH_BATCH_SIZE` is in bounds, or at the end.
            let batch = unsafe { $pos.slice(crate::lexer::search::SEARCH_BATCH_SIZE) };
            let $byte = 'inner: loop {
                for (i, &byte) in batch.iter().enumerate() {
                    if $table.matches_or_is_nul(byte) {
                        // SAFETY: Cannot go out of bounds (see above).
                        // Also see above about UTF-8 character boundaries invariant.
                        $pos = unsafe { $pos.add(i) };
                        break 'inner byte;
                    }
                }
                // No match in batch - search next batch.
                // SAFETY: Cannot go out of bounds (see above).
                // Also see above about UTF-8 character boundaries invariant.
                $pos = unsafe { $pos.add(crate::lexer::search::SEARCH_BATCH_SIZE) };
                continue 'outer;
            };

            // Found match, or a zero byte.
            // A zero byte is either the first byte of padding, or a NUL character in the source.
            //
            // Both are rare, so hint that this branch is cold. Without the hint, the compiler may
            // compile it to conditional selects instead of a branch, where `$eof_handler` is cheap.
            // That would make `$pos` depend on the comparison with the end of the source,
            // which delays everything which follows the search.
            if $byte == 0 {
                oxc_data_structures::branch_hints::cold_path();
                if $pos.is_end_of(&$lexer.source) {
                    // EOF.
                    // Advance `lexer.source`'s position to end of file.
                    $lexer.source.advance_to_end();

                    // Avoid lint errors if `$eof_handler` contains `return` statement
                    #[allow(
                        unused_variables,
                        unreachable_code,
                        clippy::diverging_sub_expression,
                        clippy::allow_attributes
                    )]
                    {
                        let eof_ret = $eof_handler;
                        break 'outer eof_ret;
                    }
                }

                if !$table.matches_nul() {
                    // A NUL character, which the table's pattern does not match - continue searching.
                    // SAFETY: `pos` is not at end of source, so safe to advance 1 byte.
                    // NUL is ASCII, so `pos + 1` is on a UTF-8 character boundary.
                    $pos = unsafe { $pos.add(1) };
                    continue;
                }
            }

            // Found match. Check if should continue.
            if $should_continue {
                // Not a match after all - continue searching.
                // SAFETY: `pos` is not at end of source, so safe to advance 1 byte.
                // See above about UTF-8 character boundaries invariant.
                $pos = unsafe { $pos.add(1) };
                continue;
            }

            // Match confirmed.
            // Advance `lexer.source`'s position up to `$pos`, consuming unmatched bytes.
            // SAFETY: See above about UTF-8 character boundaries invariant.
            $lexer.source.set_position($pos);

            break $byte;
        }
    }};
}
pub(crate) use byte_search;
