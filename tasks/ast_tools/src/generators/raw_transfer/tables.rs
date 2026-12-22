//! Tables which all deserializers share (`tables.js`).
//!
//! This file generates the `REGEXP_FLAGS` table and empty typed arrays. `ENUM_PAYLOADS` is
//! generated in `enums.rs`, and `STRING_DECODE_ARRAYS` in `strings.rs`. [`generate_tables`] combines
//! them into 1 file.

use super::{enums::FieldlessEnums, strings::generate_string_decode_arrays};

/// Generate JS code for the file of tables which all deserializers share.
pub(super) fn generate_tables(enum_payloads: &FieldlessEnums) -> String {
    let enum_payloads_table = enum_payloads.generate_table();
    let regexp_flags = generate_regexp_flags();
    let string_decode_arrays = generate_string_decode_arrays();
    let empty_typed_arrays = generate_empty_typed_arrays();

    #[rustfmt::skip]
    let code = format!("
        // Tables shared by all raw transfer deserializers.

        {enum_payloads_table}
        {regexp_flags}
        {string_decode_arrays}
        {empty_typed_arrays}
    ");
    code
}

/// Generate JS code which defines empty typed arrays.
fn generate_empty_typed_arrays() -> &'static str {
    "
        // Empty typed arrays, which deserializers' `STATE` holds when not deserializing a file.
        // `STATE.uint8`, `STATE.int32` and `STATE.float64` always contain a typed array of the same
        // type, never `null`. So V8 tracks the type of those properties, and optimized code which
        // reads them doesn't need to check their type.
        const EMPTY_ARRAY_BUFFER = new ArrayBuffer(0);
        export const EMPTY_UINT8_ARRAY = new Uint8Array(EMPTY_ARRAY_BUFFER);
        export const EMPTY_INT32_ARRAY = new Int32Array(EMPTY_ARRAY_BUFFER);
        export const EMPTY_FLOAT64_ARRAY = new Float64Array(EMPTY_ARRAY_BUFFER);
    "
}

/// Generate JS code which defines the `REGEXP_FLAGS` table.
fn generate_regexp_flags() -> String {
    let regexp_flags = regexp_flags_string();

    #[rustfmt::skip]
    let code = format!("
        // `RegExp` flags string for each possible value of `RegExpFlags`, indexed by its bits.
        // Deserializer for `RegExpFlags` gets the string from this table, rather than building it.
        // Created with `split`, as V8 internalizes strings of 1 or 2 characters which `split`
        // creates. That covers the flags of almost all `RegExp`s. The rest are sequential strings.
        export const REGEXP_FLAGS = {regexp_flags}.split('.');
    ");
    code
}

/// Generate the string literal which deserializers split on `.` to create `REGEXP_FLAGS` table.
///
/// Contains the flags string for each possible value of `RegExpFlags`, in order of its bits,
/// wrapped in quotes. e.g. 4th string (index 3) is `gi` (`g` is bit 0, `i` is bit 1).
fn regexp_flags_string() -> String {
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
