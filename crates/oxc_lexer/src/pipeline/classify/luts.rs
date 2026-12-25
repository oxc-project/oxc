use oxc_simd::{VecData128, cpu_version};

use crate::{
    pipeline::keywords::{is_kw_init, is_kw_init_ts},
    token::tk,
};

/// Nibble lookup tables which classify bytes as keyword-initial letters, operator chars, or `.`.
///
/// "Merged" because one lookup answers all three questions.
/// Neon and SIMD128 look up each byte's low nibble in `lo`
/// and its high nibble in `hi`, and AND the results.
/// For an ASCII byte `b`, `lo[b & 15] & hi[b >> 4]` has these bits set:
///
/// - Bits 0-1: Keyword start.
/// - Bits 2-5: Operator char.
/// - Bit  7:   Dot (`.`).
///
/// Bit 6 is unused.
///
/// Dot is the top bit, so a movemask extracts it without a compare.
///
/// Neon and SIMD128 detect operator chars with an unsigned `> KWINIT_MASK`, which includes `.`.
/// They rely on bit 6 staying unused.
///
/// Each bit covers only one row of 16 bytes which share a high nibble.
/// `hi[h]` sets the bits whose row is `h`, and `lo[l]` sets a bit if byte `(h << 4) | l`
/// is in its class, so the AND is exact. A class spanning several rows needs a bit per row
/// (e.g. keyword-initial letters take 2 bits, one for `a`-`o` and one for `p`-`z`).
///
/// Non-ASCII bytes (>= 0x80) get no bits set, because `hi` has no entries for rows 8-15.
/// Neon masks `b & 15` and relies on `hi`.
///
/// `lo_ts` is the TypeScript version of `lo`, which has more keyword-initial letters.
/// The other bits, and `hi`, are the same for both.
pub(super) struct MergedLuts {
    pub lo: VecData128,
    pub hi: VecData128,
    pub lo_ts: VecData128,
}

/// Bits of a [`MERGED_LUTS`] lookup which are set if a byte can start a keyword.
pub(super) const KWINIT_MASK: u8 = 0b_0000_0011;
/// Bits of a [`MERGED_LUTS`] lookup which are set if a byte is an operator char.
///
/// Only used in tests. No SIMD implementation needs it (see [`MergedLuts`]).
#[cfg(test)]
pub(super) const OPCH_MASK: u8 = 0b_0011_1100;
/// Bit of a [`MERGED_LUTS`] lookup which is set if a byte is `.`.
pub(super) const DOT_MASK: u8 = 0b_1000_0000;

pub(super) const MERGED_LUTS: MergedLuts = {
    let mut lo = [0; 16];
    let mut hi = [0; 16];
    let mut lo_ts = [0; 16];

    let mut b = 0u8;
    while b < 128 {
        // `bits_ts` is the TS variant - only the keyword-start bits differ
        let mut bits = 0;
        let mut bits_ts = 0;

        let keyword_bit_index = match b {
            b'a'..=b'o' => Some(0), // Row 6
            b'p'..=b'z' => Some(1), // Row 7
            _ => None,
        };
        if let Some(bit_index) = keyword_bit_index {
            if is_kw_init(b) {
                bits |= 1 << bit_index;
            } else if is_kw_init_ts(b) {
                bits_ts |= 1 << bit_index;
            }
        }

        let op_bit_index = match b {
            b'!' | b'%' | b'&' | b'*' | b'+' | b'-' | b'.' => Some(2), // Row 2
            b'<' | b'=' | b'>' | b'?' => Some(3),                      // Row 3
            b'^' => Some(4),                                           // Row 5
            b'|' => Some(5),                                           // Row 7
            _ => None,
        };
        if let Some(bit_index) = op_bit_index {
            bits |= 1 << bit_index;
        }

        if b == b'.' {
            bits |= 1 << 7;
        }

        lo[(b & 15) as usize] |= bits;
        lo_ts[(b & 15) as usize] |= bits | bits_ts;
        hi[(b >> 4) as usize] |= bits | bits_ts;

        b += 1;
    }

    MergedLuts {
        lo: VecData128::from_bytes(lo),
        hi: VecData128::from_bytes(hi),
        lo_ts: VecData128::from_bytes(lo_ts),
    }
};

/// Nibble lookup tables which classify bytes as identifier chars or whitespace.
///
/// Works the same way as [`MergedLuts`].
/// For an ASCII byte `b`, `lo[b & 15] & hi[b >> 4]` has these bits set:
///
/// - Bits 0-3: Identifier chars (a-z, A-Z, _, $).
/// - Bit  4:   Irregular ASCII whitespace (VT, FF).
/// - Bits 4-6: ASCII whitespace (space, tab, LF, CR, VT, FF).
/// - Bit  7:   Digits (0-9), which are identifier chars too.
///
/// Non-ASCII bytes (>= 0x80) get no bits.
/// Neon and SIMD128 count them as identifier chars separately.
pub(super) struct WordLuts {
    pub lo: VecData128,
    pub hi: VecData128,
}

/// Bits of a [`WORD_LUTS`] lookup which are set if a byte is an identifier char.
pub(super) const WORD_MASK: u8 = 0b_1000_1111;
/// Bit of a [`WORD_LUTS`] lookup which is set if a byte is a digit.
pub(super) const DIGIT_MASK: u8 = 0b_1000_0000;
/// Bits of a [`WORD_LUTS`] lookup which are set if a byte is whitespace.
pub(super) const WS_MASK: u8 = 0b_0111_0000;
/// Bit of a [`WORD_LUTS`] lookup which is set if a byte is vertical tab or form feed.
pub(super) const VT_FF_MASK: u8 = 0b_0001_0000;

/// [`WORD_LUTS`]'s `hi` for SIMD128, whose rows 8-15 make every byte >= 0x80 a word byte.
pub(super) const WORD_HI_SIMD128: VecData128 = {
    let mut hi = *WORD_LUTS.hi.as_bytes();
    let mut row = 8;
    while row < 16 {
        hi[row] = 0b_0000_0110;
        row += 1;
    }
    VecData128::from_bytes(hi)
};

pub(super) const WORD_LUTS: WordLuts = {
    const VT: u8 = 0xB;
    const FF: u8 = 0xC;

    let mut lo = [0; 16];
    let mut hi = [0; 16];

    let mut b = 0u8;
    while b < 128 {
        let bit_index = match b {
            // Word bits.
            // A-O and a-o share bit 1, which stays exact because their low nibbles are the same.
            b'$' => Some(0),               // Row 2
            b'0'..=b'9' => Some(7),        // Row 3
            b'A'..=b'O' => Some(1),        // Row 4
            b'a'..=b'o' => Some(1),        // Row 6
            b'P'..=b'Z' | b'_' => Some(2), // Row 5
            b'p'..=b'z' => Some(3),        // Row 7

            // Whitespace bits.
            // Space is in a different row from the others, so needs its own bit.
            b' ' => Some(5),                            // Row 2
            b'\t' | b'\n' | b'\r' | VT | FF => Some(6), // Row 0

            _ => None,
        };

        if let Some(bit_index) = bit_index {
            let bits = 1 << bit_index;
            lo[(b & 15) as usize] |= bits;
            hi[(b >> 4) as usize] |= bits;
        }
        // VT and FF have a bit of their own as well.
        if matches!(b, VT | FF) {
            lo[(b & 15) as usize] |= VT_FF_MASK;
            hi[(b >> 4) as usize] |= VT_FF_MASK;
        }

        b += 1;
    }

    WordLuts { lo: VecData128::from_bytes(lo), hi: VecData128::from_bytes(hi) }
};

/// Lookup tables for AVX2, which classify an ASCII byte `b` by `lo[b & 15] & hi[b >> 3]`.
///
/// A bit is set if one of its bytes has the same low nibble as `b`, and one has the same bits 3-6.
/// That can be a byte too many, but bit 3 is in both, so bytes with and without it don't mix.
/// The lookup in `lo` is 0 for a non-ASCII byte.
pub(super) struct TablePair {
    pub lo: VecData128,
    pub hi: VecData128,
}

/// Bits of the bytes that [`WORD_TABLES`] tells from the others.
///
/// - Bits 0-2: Letters, `$` and `_`.
/// - Bit 3: Vertical tab and form feed.
/// - Bit 4: Non-ASCII bytes. No column has it, and all rows do.
/// - Bit 7: Digits.
///
/// AVX2 flips the tables and ORs the lookups, so a byte in no class is all ones.
const fn word_bits(byte: u8) -> u8 {
    match byte {
        b'A'..=b'O' | b'a'..=b'o' => 1 << 0,
        b'P'..=b'Z' | b'p'..=b'z' => 1 << 1,
        b'$' | b'_' => 1 << 2,
        0x0B | 0x0C => 1 << 3,
        b'0'..=b'9' => 1 << 7,
        _ => 0,
    }
}

/// Bits of [`CHAR_TABLES`] for a byte.
///
/// - Bit 0: `#`, `\`, and `<` with JSX, which is also an operator char.
/// - Bit 1: `"`, `'`, `` ` ``, `/`, and `.`, which is also an operator char.
///   The lookup also gives it to a space, `b` and `g`, which classify leaves out by other bits.
/// - Bits 2-6: Operator chars and letters that start a keyword.
/// - Bit 7: ASCII whitespace.
const fn char_bits(byte: u8, ts: bool, jsx: bool) -> u8 {
    let is_keyword_initial = if ts { is_kw_init_ts(byte) } else { is_kw_init(byte) };
    match byte {
        b'#' | b'\\' => 1 << 0,
        b'<' if jsx => (1 << 5) | (1 << 0),
        b'"' | b'\'' | b'`' | b'/' => 1 << 1,
        b'.' => (1 << 6) | (1 << 1),
        b'!' | b'%' | b'&' | b'*' | b'+' | b'-' => 1 << 6,
        b'<' | b'=' | b'>' | b'?' => 1 << 5,
        b'^' => 1 << 4,
        b'a'..=b'o' if is_keyword_initial => 1 << 3,
        b'p'..=b'z' if is_keyword_initial => 1 << 2,
        b'|' => 1 << 2,
        b'\t'..=b'\r' | b' ' => 1 << 7,
        _ => 0,
    }
}

/// The tables for [`word_bits`].
pub(super) const WORD_TABLES: TablePair = {
    let mut bits = [0; 128];
    let mut byte = 0;
    while byte < 128 {
        bits[byte as usize] = word_bits(byte);
        byte += 1;
    }
    table_pair(bits, 1 << 4)
};

/// The tables for [`char_bits`], by whether the source has TypeScript and whether it has JSX.
pub(super) static CHAR_TABLES: [[TablePair; 2]; 2] = [
    [char_tables(false, false), char_tables(false, true)],
    [char_tables(true, false), char_tables(true, true)],
];

const fn char_tables(ts: bool, jsx: bool) -> TablePair {
    let mut bits = [0; 128];
    let mut byte = 0;
    while byte < 128 {
        bits[byte as usize] = char_bits(byte, ts, jsx);
        byte += 1;
    }
    table_pair(bits, 0)
}

/// The tables for the bits of each ASCII byte, with `all_rows` set in all rows.
#[cpu_version(Generic)]
const fn table_pair(bits: [u8; 128], all_rows: u8) -> TablePair {
    let (mut lo, mut hi) = ([0; 16], [all_rows; 16]);
    let mut byte = 0;
    while byte < 128 {
        lo[byte & 15] |= bits[byte];
        hi[byte >> 3] |= bits[byte];
        byte += 1;
    }
    TablePair { lo: VecData128::from_bytes(lo), hi: VecData128::from_bytes(hi) }
}

/// The kind of a token by bits 3-6 of its first byte, unless that is whitespace or a punctuator.
///
/// A punctuator is its own kind, which is more than `Ident` and `Number` but less than `Invalid`,
/// so AVX2 takes the larger of the byte and its entry here.
pub(super) const ROW_KINDS: VecData128 = {
    let mut kinds = [tk!(Ident); 16];
    kinds[0x00 >> 3] = tk!(Invalid);
    kinds[0x08 >> 3] = tk!(Invalid);
    kinds[0x10 >> 3] = tk!(Invalid);
    kinds[0x18 >> 3] = tk!(Invalid);
    kinds[b'0' as usize >> 3] = tk!(Number);
    kinds[b'8' as usize >> 3] = tk!(Number);
    VecData128::from_bytes(kinds)
};

#[cfg(test)]
mod tests {
    use oxc_simd::BASELINE;

    use crate::pipeline::{
        bytes::{is_digit, is_word, is_ws},
        operators::is_op_char,
    };

    use super::*;

    #[test]
    fn test_merged_luts() {
        for c in 0..256usize {
            let cb = c as u8;

            let t = if c < 0x80 { MERGED_LUTS.lo[c & 15] & MERGED_LUTS.hi[c >> 4] } else { 0 };
            let kw = (t & KWINIT_MASK) != 0;
            let opp = (t & OPCH_MASK) != 0;
            let dt = (t & DOT_MASK) != 0;
            assert!(
                kw == is_kw_init(cb) && opp == is_op_char(cb, BASELINE) && dt == (cb == b'.'),
                "MERGED_LUTS.lo / hi wrong at byte {c:#04x}"
            );

            let ts_t =
                if c < 0x80 { MERGED_LUTS.lo_ts[c & 15] & MERGED_LUTS.hi[c >> 4] } else { 0 };
            let ts_kw = (ts_t & KWINIT_MASK) != 0;
            let ts_opp = (ts_t & OPCH_MASK) != 0;
            let ts_dt = (ts_t & DOT_MASK) != 0;
            assert!(
                ts_kw == is_kw_init_ts(cb) && ts_opp == opp && ts_dt == dt,
                "MERGED_LUTS.lo_ts wrong at byte {c:#04x}"
            );
        }
    }

    #[test]
    fn test_avx2_tables() {
        let lookup = |tables: &TablePair, b: u8| {
            tables.lo[usize::from(b & 15)] & tables.hi[usize::from(b >> 3)]
        };
        for b in 0..128 {
            assert_eq!(lookup(&WORD_TABLES, b), word_bits(b), "WORD_TABLES wrong at {b:#04x}");
            let extra = if matches!(b, b' ' | b'b' | b'g') { 1 << 1 } else { 0 };
            for (ts, jsx) in [(false, false), (false, true), (true, false), (true, true)] {
                let bits = lookup(&CHAR_TABLES[usize::from(ts)][usize::from(jsx)], b);
                assert_eq!(bits, char_bits(b, ts, jsx) | extra, "CHAR_TABLES wrong at {b:#04x}");
            }
        }
    }

    #[test]
    fn test_word_luts() {
        for c in 0..256usize {
            let cb = c as u8;

            let tb = if c < 0x80 { WORD_LUTS.lo[c & 15] & WORD_LUTS.hi[c >> 4] } else { 0 };
            let wd = (c >= 0x80) || (tb & WORD_MASK) != 0;
            let ws = (tb & WS_MASK) != 0;
            let dg = (tb & DIGIT_MASK) != 0;
            let vt_ff = (tb & VT_FF_MASK) != 0;
            assert!(
                wd == is_word(cb, BASELINE)
                    && ws == is_ws(cb, BASELINE)
                    && dg == is_digit(cb, BASELINE)
                    && vt_ff == matches!(cb, 0x0b | 0x0c),
                " WORD_LUTS.lo / hi wrong at byte {c:#04x}"
            );

            // SIMD128's table: the same for ASCII, and only word bits for the rest
            let simd = WORD_LUTS.lo[c & 15] & WORD_HI_SIMD128[c >> 4];
            let want = if c < 0x80 { tb } else { simd & WORD_MASK };
            assert!(
                simd == want && (simd & WORD_MASK != 0) == wd,
                "WORD_HI_SIMD128 wrong at {c:#04x}"
            );
        }
    }
}
