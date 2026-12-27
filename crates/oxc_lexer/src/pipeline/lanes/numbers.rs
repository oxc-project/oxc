use std::{array, io::Write, str};

use oxc_simd::{Avx2, BASELINE, Cpu, Vec256, VecData256, cpu_multiversion, cpu_version};
use oxc_span::Span;
use oxc_syntax::identifier::is_identifier_start;

use crate::{error::DiagCode, token::StringSpan};

use crate::pipeline::bytes::{decode_char_at, hex_digit};

use super::Lanes;

impl Lanes {
    /// Identifier start or digit right after a number (3in), spanning the identifier run after it.
    #[cpu_version(Generic)]
    #[cold]
    #[inline(never)]
    pub(crate) fn push_num_end_diag(&mut self, src: &[u8], number_end: usize, code: DiagCode) {
        let end = ident_start_run_end(src, number_end + 1);
        self.push_diag(number_end as u32, (end - number_end) as u32, code);
    }

    /// Non-ASCII char right after a number: only a Unicode identifier start (1π) is an error.
    #[cpu_version(Generic)]
    #[cold]
    #[inline(never)]
    pub(crate) fn push_num_end_diag_unicode(&mut self, src: &[u8], number_end: usize) {
        let Some(ch) = decode_char_at(src, number_end) else { return };
        if !is_identifier_start(ch) {
            return;
        }
        let end = ident_start_run_end(src, number_end + ch.len_utf8());
        self.push_diag(
            number_end as u32,
            (end - number_end) as u32,
            DiagCode::InvalidNumericLiteral,
        );
    }

    #[cpu_multiversion]
    #[inline(always)]
    pub(crate) fn push_number(&mut self, src: &[u8], s: usize, e: usize, cpu: impl Cpu) {
        let value = match short_decimal(src, s, e, cpu) {
            Some(value) => value,
            None => self.other_number(src, s, e, cpu),
        };
        self.numbers.push(value);
    }

    /// Push the values of 4 numbers.
    #[cpu_version(Avx2)]
    #[inline(always)]
    pub(crate) fn push_four_numbers(&mut self, src: &[u8], spans: [Span; 4], cpu: Avx2) {
        // `.opaque()` makes LLVM keep the spans in one vector.
        let halves = spans.map(|span| u64::from(span.start) | (u64::from(span.end) << 32));
        let halves = Vec256::read_unaligned(&halves, cpu).opaque().to_u64s();
        let (mut values, others) =
            four_short_decimals(src, spans.map(|span| span.start as usize), halves, cpu);
        if others != 0 {
            values = self.other_numbers(src, halves, values, others, cpu);
        }
        self.numbers.extend_from_slice(&values);
    }

    /// Replace the values that have a bit in `others`, which [`four_short_decimals`] can't parse.
    #[cpu_version(Avx2)]
    #[inline(never)]
    fn other_numbers(
        &mut self,
        src: &[u8],
        spans: [u64; 4],
        mut values: [f64; 4],
        others: u32,
        cpu: Avx2,
    ) -> [f64; 4] {
        for (i, (value, span)) in values.iter_mut().zip(spans).enumerate() {
            if (others >> i) & 1 != 0 {
                *value = self.other_number(src, span as u32 as usize, (span >> 32) as usize, cpu);
            }
        }
        values
    }

    /// The value of a number which [`short_decimal`] can't parse. Flags it if it's invalid.
    #[cpu_multiversion]
    #[inline(never)]
    fn other_number(&mut self, src: &[u8], s: usize, e: usize, cpu: impl Cpu) -> f64 {
        if let Some(value) = short_exponent(src, s, e, cpu) {
            return value;
        }
        let code = validate_number(src, s, e, cpu);
        if code != DiagCode::Ok {
            self.push_diag(s as u32, (e - s) as u32, code);
        }
        parse_number(src, s, e, cpu)
    }

    /// BigInt value as decimal digits in the cooked bytes, without separators or the `n`.
    #[cpu_version(Generic)]
    #[cold]
    #[inline(never)]
    pub(crate) fn push_bigint(&mut self, src: &[u8], s: usize, e: usize) {
        let code = validate_number(src, s, e, BASELINE);
        if code != DiagCode::Ok {
            self.push_diag(s as u32, (e - s) as u32, code);
        }
        let start = self.cooked.len() as u32;
        let body = &src[s..e - 1];
        let radix = match body {
            [b'0', b'x' | b'X', ..] => 16,
            [b'0', b'o' | b'O', ..] => 8,
            [b'0', b'b' | b'B', ..] => 2,
            _ => 10,
        };
        if radix == 10 {
            self.cooked.extend(body.iter().filter(|&&c| c != b'_'));
        } else {
            let digits = &body[2..];
            // At most 64 bits and no separators: one u64, no limbs.
            if let Some(v) =
                str::from_utf8(digits).ok().and_then(|d| u64::from_str_radix(d, radix).ok())
            {
                write!(self.cooked, "{v}").unwrap();
            } else {
                write_radix_decimal(digits, radix.trailing_zeros(), &mut self.cooked);
            }
        }
        let end = self.cooked.len() as u32;
        self.bigints.push(StringSpan::new(start, end & StringSpan::END_MASK, false, BASELINE));
    }
}

/// The value of src[s..e] if it's at most 8 digits and dots, like most numbers, and not `07`.
#[cpu_multiversion]
#[inline(always)]
fn short_decimal(src: &[u8], s: usize, e: usize, _cpu: impl Cpu) -> Option<f64> {
    let chars = short_chars(src, s, e)?;
    // The lowest bit of each char that isn't a digit, so of the dot if there is one.
    let dot = ((chars | chars.wrapping_add(ONES * (0x80 - 10))) >> 7) & ONES;
    // All bits of the chars before the dot, or of all chars without one.
    let before = dot.wrapping_sub(1);
    // These bits are zero if it is a dot.
    let digits = chars ^ dot.wrapping_mul(u64::from(b'.' ^ b'0'));
    if (digits & dot.wrapping_mul(0xFF)) | (dot & before) != 0 {
        return None; // another char, or a second dot
    }
    // The chars after the dot move over it, which leaves a zero at the end.
    let digits = (digits & before) | ((digits >> 8) & !before);
    // Join the digits to pairs, those to groups of 4, and those to the whole number.
    let pairs = digits.wrapping_mul(1 + (10 << 8)) >> 8;
    let fours = (pairs & 0x00FF_00FF_00FF_00FF).wrapping_mul(1 + (100 << 16)) >> 16;
    let value = (fours & 0x0000_FFFF_0000_FFFF).wrapping_mul(1 + (10_000 << 32)) >> 32;
    // Both operands are exact, so the division rounds to the double nearest to the number.
    Some(value as f64 / DIVISORS[dot.leading_zeros() as usize / 8])
}

/// The chars of src[s..e] with the first in the lowest byte, padded to 8 with zeros before it.
///
/// Digits have their value, and other chars more than 9.
/// `None` if there are more than 8 chars, or a zero with a digit after it.
#[inline(always)]
fn short_chars(src: &[u8], s: usize, e: usize) -> Option<u64> {
    let len = e - s;
    if !(1..=8).contains(&len) {
        return None;
    }
    let raw = u64::from_le_bytes(src[s..s + 8].try_into().unwrap());
    let chars = raw ^ (ONES * u64::from(b'0'));
    if len > 1 + 8 * (chars & 0xF0FF) as usize {
        return None;
    }
    Some(chars << (64 - len * 8))
}

const ONES: u64 = 0x0101_0101_0101_0101;

/// [`short_decimal`] for 4 numbers. The second result has a bit for each which it can't parse.
///
/// Each of `spans` has the start in the lower half and the end in the upper half.
#[cpu_version(Avx2)]
#[inline(always)]
fn four_short_decimals(
    src: &[u8],
    starts: [usize; 4],
    spans: [u64; 4],
    cpu: Avx2,
) -> ([f64; 4], u32) {
    // The upper halves of the powers of 10 as `f64`s. The lower halves are zero.
    static POWERS_HIGH: VecData256 = VecData256::from_u32s([
        high_half(1e0),
        high_half(1e1),
        high_half(1e2),
        high_half(1e3),
        high_half(1e4),
        high_half(1e5),
        high_half(1e6),
        high_half(1e7),
    ]);

    const TWO_POW_52: f64 = 4_503_599_627_370_496.0;

    // As in `short_chars`, but without a branch. The 0xFF bytes aren't digits.
    let raw = starts.map(|s| u64::from_le_bytes(src[s..s + 8].try_into().unwrap()));
    let chars: [u64; 4] = array::from_fn(|i| {
        let len = (spans[i] >> 32) as i64 - (spans[i] & 0xFFFF_FFFF) as i64;
        let chars = raw[i] ^ (ONES * u64::from(b'0'));
        let max_len = if chars & 0xF0FF == 0 { 1 } else { 8 };
        if len > max_len { u64::MAX } else { chars << ((-8 * len) & 63) }
    });
    let chars = Vec256::read_unaligned(&chars, cpu);
    let dots = chars.eq_u8(b'.' ^ b'0');
    // All bits of the chars before the first dot, or of all chars without one.
    let before = dots.add_u64(Vec256::splat(0xFF, cpu)) & !dots;
    // The chars after the dot move over it, which leaves a zero at the end.
    let next = Vec256::read_unaligned(&chars.to_u64s().map(|chars| chars >> 8), cpu);
    let digits = next.blend(chars, before);
    // The number of chars from the dot on.
    let decimals = (!before & 1).sum_u8s();
    // There is no power for 8 of them, as in `.1234567`.
    let others = !(digits.saturating_sub_u8(9) | (decimals & 8)).zero_u64s() & 0b1111;
    // Join the digits to pairs, those to groups of 4, and those to the whole number.
    let pairs = digits.mul_add_u8s(Vec256::splat_u16(10 | (1 << 8), cpu));
    let fours = pairs.mul_add_i16s(Vec256::splat_u32(100 | (1 << 16), cpu)).to_u64s();
    let powers = Vec256::read(&POWERS_HIGH, cpu).shuffle_u32s(decimals).to_u64s();
    // Both operands are exact, so the division rounds to the double nearest to the number.
    let values = array::from_fn(|i| {
        let number = (fours[i] & 0xFFFF_FFFF) * 10_000 + (fours[i] >> 32);
        // Below 2^52, a number is the lower bits of the `f64` that is 2^52 more.
        let number = f64::from_bits(number | TWO_POW_52.to_bits()) - TWO_POW_52;
        number / f64::from_bits(powers[i] << 32)
    });
    (values, others)
}

/// The upper half of the bits of an `f64` whose lower half is zero.
const fn high_half(value: f64) -> u32 {
    let bits = value.to_bits();
    assert!(bits.trailing_zeros() >= 32);
    (bits >> 32) as u32
}

/// The value of src[s..e] if it's at most 8 digits, an `e` and a digit, like a minified `1e3`.
#[cpu_multiversion]
#[inline(always)]
fn short_exponent(src: &[u8], s: usize, e: usize, cpu: impl Cpu) -> Option<f64> {
    let [digits @ .., b'e', exponent] = &src[s..e] else { return None };
    let power = POWERS.get(usize::from(exponent.wrapping_sub(b'0')))?;
    if digits.contains(&b'.') {
        return None; // the value of the digits may not be exact
    }
    // Both operands are exact, so the product rounds to the double nearest to the number.
    Some(short_decimal(src, s, e - 2, cpu)? * power)
}

/// The powers of 10 that a digit can be the exponent of.
static POWERS: [f64; 10] = [1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9];

/// By the number of chars after the dot, where 8 means no dot. The zero counts as a decimal.
static DIVISORS: [f64; 9] = [1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1.0];

/// End of the run of identifier start chars from i, where a digit ends the run.
#[cpu_version(Generic)]
fn ident_start_run_end(s: &[u8], mut i: usize) -> usize {
    while i < s.len() {
        let b = s[i];
        if b < 0x80 {
            if !(b.is_ascii_alphabetic() || b == b'_' || b == b'$') {
                break;
            }
            i += 1;
        } else {
            let Some(c) = decode_char_at(s, i) else { break };
            if !is_identifier_start(c) {
                break;
            }
            i += c.len_utf8();
        }
    }
    i
}

#[cpu_multiversion]
fn parse_number(src: &[u8], s: usize, e: usize, cpu: impl Cpu) -> f64 {
    let mut i = s;
    let mut radix: u64 = 0;
    if e - s >= 2 && src[s] == b'0' {
        let d = src[s + 1];
        radix = match d {
            b'x' | b'X' => 16,
            b'b' | b'B' => 2,
            b'o' | b'O' => 8,
            _ => 0,
        };
        if radix != 0 {
            i = s + 2;
        } else if d.is_ascii_digit() && src[s + 1..e].iter().all(|&c| matches!(c, b'0'..=b'7')) {
            // Legacy octal: 070 is 56, while an 8 or 9 keeps the run decimal (08, 0779, 08.5).
            radix = 8;
            i = s + 1;
        }
    }
    if radix != 0 {
        // Up to 16 hex, 21 octal or 64 binary bytes always fit in the u64 below.
        let fast_len = match radix {
            16 => 16,
            8 => 21,
            _ => 64,
        };
        if e - i > fast_len {
            return parse_radix_slow(&src[i..e], radix.trailing_zeros());
        }
        let mut v: u64 = 0;
        while i < e {
            let c = src[i];
            i += 1;
            if c == b'_' {
                continue;
            }
            match hex_digit(c, cpu) {
                Some(h) => v = v.wrapping_mul(radix).wrapping_add(h as u64),
                None => break,
            }
        }
        return v as f64;
    }

    let mut flt = false;
    let mut sep = false;
    let mut dl = 0usize;
    let mut v: u64 = 0;
    for k in s..e {
        let c = src[k];
        if c == b'.' || c == b'e' || c == b'E' {
            flt = true;
        } else if c.is_ascii_digit() {
            dl += 1;
            v = v.wrapping_mul(10).wrapping_add((c - b'0') as u64);
        } else if c == b'_' {
            sep = true;
        }
    }
    if !flt && dl <= 19 {
        return v as f64;
    }

    let text = &src[s..e];
    if sep { parse_decimal_separated(text) } else { parse_decimal(text) }
}

/// Decimal text without separators, rounded to nearest, ties to even.
#[cpu_version(Generic)]
fn parse_decimal(text: &[u8]) -> f64 {
    str::from_utf8(text).ok().and_then(|st| st.parse::<f64>().ok()).unwrap_or(0.0)
}

/// Decimal text with separators, copied without them: on the stack, or the heap past 64 bytes.
#[cpu_version(Generic)]
#[cold]
#[inline(never)]
fn parse_decimal_separated(text: &[u8]) -> f64 {
    let mut stack = [0u8; 64];
    let mut heap = Vec::new();
    let buf: &mut [u8] = if text.len() <= stack.len() {
        &mut stack
    } else {
        heap.resize(text.len(), 0);
        &mut heap
    };
    let mut len = 0;
    for &c in text {
        if c != b'_' {
            buf[len] = c;
            len += 1;
        }
    }
    parse_decimal(&buf[..len])
}

/// Hex, octal or binary digits after the prefix, any length, rounded to nearest, ties to even.
#[cpu_version(Generic)]
#[cold]
#[inline(never)]
fn parse_radix_slow(digits: &[u8], bits: u32) -> f64 {
    let cpu = BASELINE;
    let mut significand = 0u64;
    let mut exponent = 0u32;
    let mut sticky = 0u32;
    for &c in digits {
        if c == b'_' {
            continue;
        }
        let Some(d) = hex_digit(c, cpu) else { break };
        if significand < 1 << 54 {
            significand = (significand << bits) | u64::from(d);
        } else {
            exponent += bits;
            if exponent > 1023 {
                return f64::INFINITY;
            }
            sticky |= u32::from(d);
        }
    }
    // Bit 0 records any dropped nonzero digit; with 55+ bits kept it sits below the rounding bit.
    significand |= u64::from(sticky != 0);
    (significand as f64) * f64::from_bits(u64::from(exponent + 1023) << 52)
}

/// Hex, octal or binary digits after the prefix, `bits` per digit, appended to `out` in decimal.
#[cpu_version(Generic)]
fn write_radix_decimal(digits: &[u8], bits: u32, out: &mut Vec<u8>) {
    // Base 10^9 limbs, least significant first, fed at most 32 bits at a time so nothing overflows.
    let mut limbs = Vec::new();
    let (mut chunk, mut chunk_bits) = (0u64, 0u32);
    for &c in digits {
        if c == b'_' {
            continue;
        }
        let Some(d) = hex_digit(c, BASELINE) else { break };
        if chunk_bits + bits > 32 {
            shift_add(&mut limbs, chunk_bits, chunk);
            (chunk, chunk_bits) = (0, 0);
        }
        chunk = (chunk << bits) | u64::from(d);
        chunk_bits += bits;
    }
    shift_add(&mut limbs, chunk_bits, chunk);
    let Some((top, rest)) = limbs.split_last() else {
        out.push(b'0');
        return;
    };
    write!(out, "{top}").unwrap();
    for limb in rest.iter().rev() {
        write!(out, "{limb:09}").unwrap();
    }
}

/// `limbs = limbs * 2^shift + add`, in base 10^9.
#[cpu_version(Generic)]
fn shift_add(limbs: &mut Vec<u64>, shift: u32, add: u64) {
    const BASE: u64 = 1_000_000_000;
    let mut carry = add;
    for limb in &mut *limbs {
        let x = (*limb << shift) + carry;
        *limb = x % BASE;
        carry = x / BASE;
    }
    while carry != 0 {
        limbs.push(carry % BASE);
        carry /= BASE;
    }
}

/// First error in the number src[s..e], or Ok when unsure, so no valid number is ever flagged.
#[cpu_multiversion]
#[inline(never)]
fn validate_number(src: &[u8], s: usize, e: usize, cpu: impl Cpu) -> DiagCode {
    let bytes = &src[s..e];
    let Some((&last, head)) = bytes.split_last() else { return DiagCode::Ok };
    let is_bigint = last == b'n';
    let body = if is_bigint { head } else { bytes };
    if body.is_empty() {
        return DiagCode::Ok;
    }

    // Radix prefix: the scanner stops before an out of range digit, so that arm is a safety net.
    if body.len() >= 2 && body[0] == b'0' {
        let radix = match body[1] | 0x20 {
            b'x' => 16u8,
            b'o' => 8,
            b'b' => 2,
            _ => 0,
        };
        if radix != 0 {
            let mut prev_us = true; // a '_' immediately after the prefix is invalid
            let mut any = false;
            for &c in &body[2..] {
                if c == b'_' {
                    if prev_us {
                        return DiagCode::InvalidNumericSeparator;
                    }
                    prev_us = true;
                } else if matches!(hex_digit(c, cpu), Some(v) if v < radix) {
                    any = true;
                    prev_us = false;
                } else {
                    return DiagCode::InvalidNumericLiteral;
                }
            }
            if any && prev_us {
                return DiagCode::InvalidNumericSeparator; // trailing '_'
            }
            if !any {
                return DiagCode::InvalidNumericLiteral; // empty radix, e.g. 0x
            }
            return DiagCode::Ok;
        }

        // Legacy octal (012, 08): no separators, no bigint suffix, exponent only after an 8 or 9.
        if matches!(body[1], b'0'..=b'9' | b'_') {
            // Only the integer part: separators in a fraction or exponent are checked below.
            if bytes.iter().take_while(|&&c| c.is_ascii_digit() || c == b'_').any(|&c| c == b'_') {
                return DiagCode::InvalidNumericSeparator;
            }
            if is_bigint {
                return DiagCode::InvalidBigint;
            }
            let run = bytes.iter().take_while(|c| c.is_ascii_digit()).count();
            match bytes.get(run) {
                // 08e1 is a valid exponent; its digits are still checked below.
                Some(&b'e' | &b'E') if bytes[..run].iter().any(|&c| c >= b'8') => {}
                Some(&b'e' | &b'E') => return DiagCode::InvalidNumericLiteral,
                _ => {}
            }
            // fall through: the valid shapes still get the generic checks
        }
    }

    // Every '_' must sit between two digits.
    let mut prev_digit = false;
    let mut exp_at: Option<usize> = None;
    for (i, &c) in body.iter().enumerate() {
        if c == b'_' {
            let next_digit = matches!(body.get(i + 1), Some(&d) if d.is_ascii_digit());
            if !prev_digit || !next_digit {
                return DiagCode::InvalidNumericSeparator;
            }
            prev_digit = false;
        } else {
            prev_digit = c.is_ascii_digit();
            if (c | 0x20) == b'e' && exp_at.is_none() {
                exp_at = Some(i); // radix bodies returned above, so this is the marker
            }
        }
    }
    // Empty exponent (1e, 1e+, .5e), never valid.
    if let Some(ep) = exp_at {
        let mut k = ep + 1;
        if matches!(body.get(k), Some(&s) if s == b'+' || s == b'-') {
            k += 1;
        }
        if !matches!(body.get(k), Some(d) if d.is_ascii_digit()) {
            return DiagCode::InvalidNumericLiteral;
        }
    }
    DiagCode::Ok
}
