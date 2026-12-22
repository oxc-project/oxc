//! Deserializers for strings (`&str`, `Str`, `Ident` and `JSStr`).
//!
//! Strings are deserialized in 3 ways:
//!
//! - Deserializer functions (see [`generate_string_primitive`]).
//! - A hand-written deserializer function for `Option`s of strings
//!   (see [`generate_option_string`]).
//! - An expression with the deserializer's fast path inlined at the call site
//!   (see [`generate_string_deser_expr`]).
//!
//! Also generates the `STRING_DECODE_ARRAYS` table, which the slow path uses
//! (see [`generate_string_decode_arrays`]).

use crate::{
    schema::{Def, PrimitiveDef, Schema},
    utils::write_it,
};

use super::{
    deser_name::DeserializeFunctionName,
    pos::{pos_offset, pos_offset_shift},
};

/// Offset of length field in `&str`
pub(super) const STR_LEN_OFFSET: u32 = 8;

/// Strings of up to this many bytes are decoded with `fromCharCode`, and longer strings
/// with `utf8Slice`. See `generate_str_slow_deserializer` for how this value was chosen.
const STRING_DECODE_CROSSOVER: u32 = 30;

/// Generate JS code which defines the `STRING_DECODE_ARRAYS` table.
///
/// It goes in the file of tables which all deserializers share.
pub(super) fn generate_string_decode_arrays() -> String {
    let len = STRING_DECODE_CROSSOVER + 1;

    #[rustfmt::skip]
    let code = format!("
        // Arrays used by `deserializeStrSlow` for passing to `String.fromCharCode`,
        // indexed by length. These arrays are reused over and over, avoiding allocating
        // a new temporary array for each string.
        export const STRING_DECODE_ARRAYS = new Array({len}).fill(null);
        for (let i = 0; i <= {STRING_DECODE_CROSSOVER}; i++) {{
            STRING_DECODE_ARRAYS[i] = new Array(i).fill(0);
        }}
    ");
    code
}

/// Returns `true` if `primitive_def` is a string type (`&str`, `Str`, `Ident` or `JSStr`).
pub(super) fn is_string_type(primitive_def: &PrimitiveDef) -> bool {
    matches!(primitive_def.name(), "&str" | "Str" | "Ident" | "JSStr")
}

/// Generate deserialize functions for a string type.
///
/// `&str` and `JSStr` each get 2 functions - a fast path for strings which are in source text
/// (e.g. `deserializeStr`), and a slow path for all other strings (e.g. `deserializeStrSlow`).
///
/// `Str` and `Ident` get no functions of their own. They use the functions for `&str`.
pub(super) fn generate_string_primitive(
    primitive_def: &PrimitiveDef,
    code: &mut String,
    schema: &Schema,
) {
    match primitive_def.name() {
        "Str" | "Ident" => return, // Reuse deserializer for `&str`
        "&str" => generate_str_slow_deserializer(code),
        "JSStr" => generate_js_str_slow_deserializer(code),
        type_name => panic!("`{type_name}` is not a string type"),
    }

    // Fast path. It's the same for `&str` and `JSStr`, except for which slow path it calls.
    //
    // Source text is towards the end of the buffer, and all other strings are before it.
    // Rust side moves strings in source text which contain non-ASCII characters to earlier
    // in the arena, so all strings that point to within the source text are ASCII.
    //
    // Subtracting `sourceStartPos` cannot overflow `int32`, and `| 0` removes TurboFan's
    // overflow check (see `generate_string_deser_expr`).
    let fn_name = primitive_def.deser_name(schema);
    let slow_deser_fn = slow_deser_name(primitive_def);

    #[rustfmt::skip]
    write_it!(code, "
        const {fn_name} = (pos) => {{
            var {{ int32 }} = STATE,
                pos32 = pos >> 2,
                offset = (int32[pos32] - STATE.sourceStartPos) | 0;

            // String which starts at or after start of source text is within source text,
            // and all ASCII. So slice it from `sourceTextLatin`.
            if (offset >= 0) return STATE.sourceTextLatin.substr(offset, int32[pos32 + 2]);

            return {slow_deser_fn}(pos);
        }};
    ");
}

/// Generate `deserializeStrSlow` function, for strings which are not in source text.
///
/// `pos` is position of the string (`&str`, `Str`, `Ident` or `JSStr`). The function reads
/// the string's pointer and length from there.
///
/// This slow path is in a separate function, to keep the fast path small, so V8 can inline it
/// into callers.
fn generate_str_slow_deserializer(code: &mut String) {
    #[rustfmt::skip]
    write_it!(code, "
        const deserializeStrSlow = (pos) => {{
            var {{ int32, uint8 }} = STATE,
                pos32 = pos >> 2,
                len = int32[pos32 + 2];

            pos = int32[pos32];

            // `STRING_DECODE_CROSSOVER` is the length above which `utf8Slice` is faster than the loop below
            // plus `fromCharCode`. `utf8Slice` has a high fixed cost (it calls into C++), but is cheap
            // per byte. The loop is the opposite.
            //
            // The value was chosen with a microbenchmark which replays every string which takes this
            // slow path when parsing the T3 Code repo (8,662 files), on Apple Silicon with Node.js 26:
            // - For all-ASCII strings, the loop and `utf8Slice` cost the same at about 31 bytes.
            // - About 5% of strings which the loop scans contain non-ASCII bytes. They fall through
            //   to `utf8Slice`, so pay for both. That moves the optimum down to about 30.
            // - All values from 24 to 48 performed the same, within noise. 16 and 64 were slower.
            //
            // Strings which start before `nonAsciiStrsEndPos` are copies of strings from source text
            // which contain non-ASCII characters. Don't check their bytes, as they'd fail the check.
            // Use `utf8Slice` for them instead (below).
            if (len <= {STRING_DECODE_CROSSOVER} && pos >= STATE.nonAsciiStrsEndPos) {{
                // Use `fromCharCode.apply` with a temp array of correct length.
                // Copy bytes into temp array, and combine them with `|` to check for non-ASCII bytes
                // once at the end. If any byte is non-ASCII, use `utf8Slice`.
                //
                // This loop is byte-by-byte, because strings outside source text contain arbitrary AST data
                // or uninitialized bytes before/after them, so checking several bytes at a time would often
                // produce false positives.
                //
                // Empty strings in the AST are in source text, so they take the fast path, and don't get here.
                // An empty string created after parsing (e.g. in an error) can. For it, the loop doesn't run,
                // and `fromCharCode.apply` is called with an empty array, which returns an empty string.
                // So this can't read bytes outside of the committed region of the buffer.
                //
                // `len = arr.length` is a no-op - always `STRING_DECODE_ARRAYS[len].length === len`.
                // But bounding the loop with `arr.length` gives that to V8 as a static fact,
                // and allows it to remove the bounds checks on assignments to `arr[i]` in the loop.
                var arr = STRING_DECODE_ARRAYS[len],
                    bits = 0,
                    i = 0;
                len = arr.length;
                for (; i < len; i++) {{
                    bits |= arr[i] = uint8[(pos + i) | 0];
                }}

                // If all ASCII, call `fromCharCode` with temp array
                if (bits < 128) return fromCharCode.apply(null, arr);
            }}

            // Fall back to `utf8Slice` for strings longer than {STRING_DECODE_CROSSOVER} bytes, or containing non-ASCII bytes
            // (including copies of strings from source text)
            return utf8Slice.call(uint8, pos, (pos + len) | 0);
        }};
    ");
}

/// Generate `deserializeJSStrSlow` function, for `JSStr`s which are not in source text.
///
/// If string contains no lone surrogates, it's valid UTF-8, so it uses `&str`'s slow path.
///
/// This slow path is in a separate function, for same reasons as `&str`.
fn generate_js_str_slow_deserializer(code: &mut String) {
    #[rustfmt::skip]
    write_it!(code, "
        const deserializeJSStrSlow = (pos) => {{
            var {{ uint8 }} = STATE;
            if (uint8[(pos + 12) | 0] === 0) return deserializeStrSlow(pos);
            var {{ int32 }} = STATE;
            {WTF8_DESERIALIZER_BODY}
        }};
    ");
}

/// Decode canonical WTF-8 into a JavaScript string, including lone surrogates.
/// The caller provides `uint8`, `int32`, and the address of a `JSStr` in `pos`.
/// UTF-8 values use the existing string decoder before reaching this slow path.
pub static WTF8_DESERIALIZER_BODY: &str = "
    var pos32 = pos >> 2,
        len = int32[pos32 + 2];
    pos = int32[pos32];
    var end = (pos + len) | 0,
        out = '';
    while (pos < end) {
        var first = uint8[pos++],
            codePoint;
        if (first < 0x80) {
            codePoint = first;
        } else if (first < 0xE0) {
            codePoint = ((first & 0x1F) << 6) | (uint8[pos++] & 0x3F);
        } else if (first < 0xF0) {
            codePoint = ((first & 0x0F) << 12)
                | ((uint8[pos++] & 0x3F) << 6) | (uint8[pos++] & 0x3F);
        } else {
            codePoint = ((first & 7) << 18) | ((uint8[pos++] & 0x3F) << 12)
                | ((uint8[pos++] & 0x3F) << 6) | (uint8[pos++] & 0x3F);
        }
        // Unlike UTF-8 decoders, `fromCodePoint` preserves surrogate code points
        out += String.fromCodePoint(codePoint);
    }
    return out;
";

/// Generate deserialize function for an `Option` of a string type.
///
/// `None` is a null pointer. Check for it first, and then use the same fast path as
/// `deserializeStr`, reading the string's pointer only once.
///
/// Subtracting `sourceStartPos` cannot overflow `int32`, and `| 0` removes TurboFan's
/// overflow check (see [`generate_string_deser_expr`]).
///
/// Caller must ensure that `None` is a null pointer at start of the `Option`.
pub(super) fn generate_option_string(
    primitive_def: &PrimitiveDef,
    fn_name: &str,
    code: &mut String,
) {
    let slow_deser_fn = slow_deser_name(primitive_def);

    #[rustfmt::skip]
    write_it!(code, "
        const {fn_name} = (pos) => {{
            var {{ int32 }} = STATE,
                pos32 = pos >> 2,
                offset = int32[pos32];

            if (offset === 0) return null;

            // String which starts at or after start of source text is within source text,
            // and all ASCII. So slice it from `sourceTextLatin`.
            offset = (offset - STATE.sourceStartPos) | 0;
            return offset >= 0
                ? STATE.sourceTextLatin.substr(offset, int32[pos32 + 2])
                : {slow_deser_fn}(pos);
        }};
    ");
}

/// Generate a JS expression to deserialize a string at `pos + offset`,
/// with the fast path of `deserializeStr` / `deserializeJSStr` inlined.
///
/// The expression slices the string from `sourceTextLatin` if it's in source text,
/// and otherwise calls the slow path deserializer.
///
/// Returns the expression, and its preamble (code which must run before the expression).
/// See [`generate_deser_expr`] for what `minimal_preamble` does.
///
/// [`generate_deser_expr`]: super::deser_expr::generate_deser_expr
pub(super) fn generate_string_deser_expr(
    primitive_def: &PrimitiveDef,
    offset: u32,
    minimal_preamble: bool,
) -> (String, String) {
    // Subtracting `sourceStartPos` cannot overflow `int32`. Every string is in the source text
    // or the arena, so its pointer is an offset in the buffer, which is less than `2 ** 31`.
    //
    // V8 doesn't know that, so TurboFan guards the subtraction with an overflow check,
    // which deoptimizes if it fails. `| 0` truncates the result to `int32`, so an overflow
    // would just wrap around, and TurboFan emits a plain subtraction with no check.
    // The subtraction cannot overflow, so `| 0` never changes the result.
    let str_offset =
        format!("(STATE.int32[{}] - STATE.sourceStartPos) | 0", pos_offset_shift(offset, 2));

    let (preamble, str_offset) = if minimal_preamble {
        ("var strOffset;".to_string(), format!("(strOffset = {str_offset})"))
    } else {
        (format!("var strOffset = {str_offset};"), "strOffset".to_string())
    };

    let slow_deser_fn = slow_deser_name(primitive_def);

    // `JSStr` has its pointer and length at same offsets as `&str`
    let expr = format!(
        "({str_offset} >= 0
            ? STATE.sourceTextLatin.substr(strOffset, STATE.int32[{len}])
            : {slow_deser_fn}({pos}))",
        len = pos_offset_shift(offset + STR_LEN_OFFSET, 2),
        pos = pos_offset(offset)
    );

    (expr, preamble)
}

/// Get name of the slow path deserializer function for a string type.
///
/// `JSStr` has its own. `&str`, `Str` and `Ident` share `deserializeStrSlow`.
fn slow_deser_name(primitive_def: &PrimitiveDef) -> &'static str {
    if primitive_def.name() == "JSStr" { "deserializeJSStrSlow" } else { "deserializeStrSlow" }
}
