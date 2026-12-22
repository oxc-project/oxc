//! Tables which all deserializers share (`tables.js`).
//!
//! The JS code which defines the tables is in `generate_deserializers` (in `mod.rs`),
//! except for `STRING_DECODE_ARRAYS`, which is in `strings.rs`.

/// Generate the string literal which deserializers split on `.` to create `REGEXP_FLAGS` table.
///
/// Contains the flags string for each possible value of `RegExpFlags`, in order of its bits,
/// wrapped in quotes. e.g. 4th string (index 3) is `gi` (`g` is bit 0, `i` is bit 1).
pub(super) fn regexp_flags_string() -> String {
    // Flags in alphabetical order, with their bits in `RegExpFlags`
    // (defined in `oxc_ast/src/ast/literal.rs`)
    const FLAGS: [(u8, char); 8] =
        [(64, 'd'), (1, 'g'), (2, 'i'), (4, 'm'), (8, 's'), (16, 'u'), (128, 'v'), (32, 'y')];

    // Each flag is set in half of the 256 possible values, and there are 255 `.` separators
    // and 2 quotes
    const LEN: usize = FLAGS.len() * 128 + 257;

    let mut string = String::with_capacity(LEN);
    for bits in 0..=u8::MAX {
        string.push('.');
        for &(bit, flag) in &FLAGS {
            if bits & bit != 0 {
                string.push(flag);
            }
        }
    }

    string.replace_range(..1, "\"");
    string.push('"');

    debug_assert_eq!(string.len(), LEN);

    string
}
