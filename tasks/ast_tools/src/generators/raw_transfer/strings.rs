//! JS code and constants for deserializing strings (`&str`, `Str`, `Ident` and `JSStr`).
//!
//! Other code for deserializing strings is in `primitives.rs` (deserializer functions),
//! `options.rs` (`Option`s of strings), and `deser_expr.rs` (fast path inlined at call sites).

/// Offset of length field in `&str`
pub(super) const STR_LEN_OFFSET: u32 = 8;

/// Strings of up to this many bytes are decoded with `fromCharCode`, and longer strings
/// with `utf8Slice`. See `STR_SLOW_DESERIALIZER_BODY` for how this value was chosen.
pub(super) const STRING_DECODE_CROSSOVER: u32 = 30;

/// Body of `deserializeStr` (fast path).
///
/// Source text is towards the end of the buffer, and all other strings are before it.
/// Rust side moves strings in source text which contain non-ASCII characters to earlier
/// in the arena, so all strings that point to within the source text are ASCII.
///
/// Subtracting `sourceStartPos` cannot overflow `int32`, and `| 0` removes TurboFan's
/// overflow check (see `generate_deser_expr`).
pub(super) static STR_DESERIALIZER_BODY: &str = "
    var { int32 } = STATE,
        pos32 = pos >> 2,
        offset = (int32[pos32] - STATE.sourceStartPos) | 0;

    // String which starts at or after start of source text is within source text, and all ASCII.
    // So slice it from `sourceTextLatin`.
    if (offset >= 0) return STATE.sourceTextLatin.substr(offset, int32[pos32 + 2]);

    return deserializeStrSlow(pos);
";

/// Body of `deserializeJSStr` (fast path). Same fast path as `deserializeStr`.
pub(super) static JS_STR_DESERIALIZER_BODY: &str = "
    var { int32 } = STATE,
        pos32 = pos >> 2,
        offset = (int32[pos32] - STATE.sourceStartPos) | 0;

    // String which starts at or after start of source text is within source text, and all ASCII.
    // So slice it from `sourceTextLatin`.
    if (offset >= 0) return STATE.sourceTextLatin.substr(offset, int32[pos32 + 2]);

    return deserializeJSStrSlow(pos);
";

/// Body of `deserializeStrSlow`, for strings which are not in source text.
/// `pos` is position of the string (`&str`, `Str`, `Ident` or `JSStr`). It reads the string's
/// pointer and length from there.
pub(super) static STR_SLOW_DESERIALIZER_BODY: &str = "
    var { int32, uint8 } = STATE,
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
    if (len <= STRING_DECODE_CROSSOVER && pos >= STATE.nonAsciiStrsEndPos) {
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
        for (; i < len; i++) {
            bits |= arr[i] = uint8[(pos + i) | 0];
        }

        // If all ASCII, call `fromCharCode` with temp array
        if (bits < 128) return fromCharCode.apply(null, arr);
    }

    // Fall back to `utf8Slice` for strings longer than 30 bytes, or containing non-ASCII bytes
    // (including copies of strings from source text)
    return utf8Slice.call(uint8, pos, (pos + len) | 0);
";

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
