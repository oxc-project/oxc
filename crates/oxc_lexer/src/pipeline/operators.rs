//! Perfect hash table mapping multi-byte operators (e.g. `==`, `>>>`) to their [`TokenKind`].
//!
//! The key of an operator is its bytes as a little-endian `u32`, with zeros after them.
//! [`OpTable`] hashes a key by multiplying it and taking the top bits of the product.
//!
//! The hash multiplier is hard-coded. Building the tables panics at compile time if it produces
//! collisions. If a change to the operator list breaks that, `test_perfect_hash` gives another.

use oxc_simd::{Const, Cpu, cpu_multiversion};

use crate::token::TokenKind;

use crate::pipeline::bytes::is_digit;

/// Number of bits in an [`OpTable`] hash.
const OP_HASH_BITS: u32 = 6;

/// Multiplier for the operator perfect hash.
const OP_MUL: u32 = 0x3E36_96CD;

/// An operator and its corresponding [`TokenKind`].
///
/// Only exists at build time and in tests, not referenced from any runtime code.
struct OpDef {
    txt: &'static str,
    kind: TokenKind,
}

impl OpDef {
    /// Create new [`OpDef`].
    const fn new(txt: &'static str, kind: TokenKind) -> Self {
        assert!(txt.len() >= 2 && txt.len() <= 4, "`txt` must be 2 to 4 bytes long");
        Self { txt, kind }
    }

    /// Get a `[u8; 4]` containing all the bytes of this operator and 0 for any remaining bytes.
    const fn bytes(&self) -> [u8; 4] {
        first_4_bytes(self.txt.as_bytes())
    }

    /// Get hash key for this operator.
    const fn key(&self) -> u32 {
        u32::from_le_bytes(self.bytes())
    }
}

/// All operators of more than 1 byte.
///
/// Only exists at build time and in tests, not referenced from any runtime code.
static OPMAP_OPS: [OpDef; 33] = [
    OpDef::new("<=", TokenKind::Le),
    OpDef::new(">=", TokenKind::Ge),
    OpDef::new("==", TokenKind::EqEq),
    OpDef::new("!=", TokenKind::BangEq),
    OpDef::new("===", TokenKind::EqEqEq),
    OpDef::new("!==", TokenKind::BangEqEq),
    OpDef::new("**", TokenKind::StarStar),
    OpDef::new("++", TokenKind::PlusPlus),
    OpDef::new("--", TokenKind::MinusMinus),
    OpDef::new("<<", TokenKind::LShift),
    OpDef::new(">>", TokenKind::RShift),
    OpDef::new(">>>", TokenKind::URShift),
    OpDef::new("&&", TokenKind::AmpAmp),
    OpDef::new("||", TokenKind::PipePipe),
    OpDef::new("??", TokenKind::Nullish),
    OpDef::new("?.", TokenKind::OptionalChain),
    OpDef::new("=>", TokenKind::Arrow),
    OpDef::new("+=", TokenKind::PlusEq),
    OpDef::new("-=", TokenKind::MinusEq),
    OpDef::new("*=", TokenKind::StarEq),
    OpDef::new("%=", TokenKind::PercentEq),
    OpDef::new("<<=", TokenKind::LShiftEq),
    OpDef::new(">>=", TokenKind::RShiftEq),
    OpDef::new("&=", TokenKind::AmpEq),
    OpDef::new("|=", TokenKind::PipeEq),
    OpDef::new("^=", TokenKind::CaretEq),
    OpDef::new("&&=", TokenKind::AmpAmpEq),
    OpDef::new("||=", TokenKind::PipePipeEq),
    OpDef::new("??=", TokenKind::NullishEq),
    OpDef::new("**=", TokenKind::StarStarEq),
    OpDef::new("...", TokenKind::Ellipsis),
    OpDef::new("/=", TokenKind::SlashEq),
    OpDef::new(">>>=", TokenKind::URShiftEq),
];

/// Returns `true` if a byte is one of the operator characters `=!<>+-*&|^%?.`.
///
/// Note `/` is excluded - callers handle it separately.
#[cpu_multiversion]
#[inline(always)]
pub(super) const fn is_op_char(c: u8, _cpu: impl Cpu) -> bool {
    const OPCH_LO: [u8; 16] = [0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 1, 1, 10, 3, 7, 2];
    const OPCH_HI: [u8; 16] = [0, 0, 1, 2, 0, 4, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0];

    (OPCH_LO[(c & 15) as usize] & OPCH_HI[(c >> 4) as usize]) != 0
}

/// Every operator.
pub(super) static OPERATORS: OpTable = OpTable::new(false);

/// Every operator without a char that may be a bracket of a TypeScript type argument list.
pub(super) static OPERATORS_NOT_BRACKETS: OpTable = OpTable::new(true);

/// Operator hash table.
#[repr(align(64))]
pub(super) struct OpTable {
    keys: [u32; 1 << OP_HASH_BITS],
    kinds: [TokenKind; 1 << OP_HASH_BITS],
}

impl OpTable {
    /// Called at compile time only.
    const fn new(skip_brackets: bool) -> Self {
        // No operator has the bytes of an empty slot.
        let mut table = Self {
            keys: [u32::MAX; 1 << OP_HASH_BITS],
            kinds: [TokenKind::Eof; 1 << OP_HASH_BITS],
        };
        let mut i = 0;
        while i < OPMAP_OPS.len() {
            let op = &OPMAP_OPS[i];
            let [first, second, ..] = op.bytes();
            if !(skip_brackets && (first == b'>' || second == b'<')) {
                let slot = op_slot(op.key(), OP_MUL, Const);
                assert!(table.keys[slot] == u32::MAX, "`OP_MUL` produces collisions");
                table.keys[slot] = op.key();
                table.kinds[slot] = op.kind;
            }
            i += 1;
        }
        table
    }

    /// Get the operator whose bytes are those of `bytes` before `len`, which is 1 to 5.
    ///
    /// `?.` followed by a digit is rejected, as the dot starts a number.
    #[cpu_multiversion]
    #[inline(always)]
    pub(super) fn get(&self, bytes: u64, len: u32, cpu: impl Cpu) -> Option<TokenKind> {
        let key = bytes & !(u64::MAX << (8 * len));
        let slot = op_slot(key as u32, OP_MUL, cpu);
        let kind = self.kinds[slot];
        let is_operator = u64::from(self.keys[slot]) == key
            && !(kind == TokenKind::OptionalChain && is_digit((bytes >> 16) as u8, cpu));
        if is_operator { Some(kind) } else { None }
    }
}

/// Get the hash of `key`, which is the slot index into the table.
#[cpu_multiversion]
#[inline(always)]
const fn op_slot(key: u32, mul: u32, _cpu: impl Cpu) -> usize {
    (key.wrapping_mul(mul) >> (32 - OP_HASH_BITS)) as usize
}

/// Find the longest operator of at most `max_len` bytes that `bytes` starts with.
///
/// Returns its kind and length, or `None` and 1 if there is none.
#[cpu_multiversion]
#[inline(always)]
pub(super) fn opmap_longest(
    bytes: [u8; 4],
    max_len: u32,
    cpu: impl Cpu,
) -> (Option<TokenKind>, u32) {
    let bytes = u32::from_le_bytes(bytes);
    for len in [4, 3, 2] {
        if len <= max_len
            && let Some(kind) = OPERATORS.get(bytes.into(), len, cpu)
        {
            // In the padding after the source, 3 or 4 bytes with zeros at the end have a shorter key.
            let zeros = (bytes << (32 - 8 * len)).leading_zeros() / 8;
            return (Some(kind), len - zeros);
        }
    }
    (None, 1)
}

/// Get a `[u8; 4]` containing all the bytes of `txt` and 0 for any remaining bytes.
///
/// Called at compile time and in tests only.
const fn first_4_bytes(txt: &[u8]) -> [u8; 4] {
    let mut bytes = [0; 4];
    let mut i = 0;
    while i < txt.len() {
        bytes[i] = txt[i];
        i += 1;
    }
    bytes
}

#[cfg(test)]
mod tests {
    use std::mem;

    use oxc_simd::{BASELINE, test_cpus};

    use crate::token::{OP_KIND_BASE, OP_KIND_MAX};

    use super::*;

    #[test_cpus]
    fn test_is_op_char(cpu: impl Cpu) {
        const OPCHARS: &[u8] = b"=!<>+-*&|^%?.";

        let mut in_set = [false; 256];
        for &q in OPCHARS {
            in_set[q as usize] = true;
        }

        for c in 0..256usize {
            assert!(is_op_char(c as u8, cpu) == in_set[c], "OPCH_LO/HI wrong at byte {c:#04x}");
        }
    }

    #[test]
    fn test_op_defs_token_kind_range() {
        for op_def in &OPMAP_OPS {
            let kind = op_def.kind as u8;
            assert!(
                kind >= OP_KIND_BASE && kind <= OP_KIND_MAX,
                "OpDef {}: `kind` out of range",
                op_def.txt
            );
        }
    }

    #[test]
    fn test_op_defs_unique_token_kinds() {
        let mut seen = [false; 256];
        for op_def in &OPMAP_OPS {
            let kind = op_def.kind;
            assert!(!seen[kind as usize], "duplicate `TokenKind`: {kind}");
            seen[kind as usize] = true;
        }
    }

    #[test]
    fn test_op_defs_no_key_collisions() {
        for (i, op_def1) in OPMAP_OPS.iter().enumerate() {
            for op_def2 in OPMAP_OPS.iter().skip(i + 1) {
                assert!(
                    op_def1.key() != op_def2.key(),
                    "OpDef {}, {}: key collision",
                    op_def1.txt,
                    op_def2.txt
                );
            }
        }
    }

    #[test_cpus]
    fn test_opmap_longest_finds_operators(cpu: impl Cpu) {
        for op_def in &OPMAP_OPS {
            let expected = (Some(op_def.kind), op_def.txt.len() as u32);
            assert_eq!(opmap_longest(op_def.bytes(), 4, cpu), expected, "`{}`", op_def.txt);
        }
    }

    #[test_cpus]
    fn test_opmap_longest_not_whole_window(cpu: impl Cpu) {
        let cases = [
            ("..", 4, None),
            ("=/", 4, None),
            ("\0\0\0\0", 4, None),
            ("?.5", 4, None),
            ("==", 1, None),
            ("<<<", 4, Some((TokenKind::LShift, 2))),
            ("?..", 4, Some((TokenKind::OptionalChain, 2))),
            (">>>=", 3, Some((TokenKind::URShift, 3))),
            (">>>=", 2, Some((TokenKind::RShift, 2))),
        ];
        for (txt, max_len, expected) in cases {
            let expected = expected.map_or((None, 1), |(kind, len)| (Some(kind), len));
            let found = opmap_longest(first_4_bytes(txt.as_bytes()), max_len, cpu);
            assert_eq!(found, expected, "{txt:?}");
        }
    }

    /// If `OP_MUL` has collisions, panic with a multiplier which has none, if there is one.
    #[test]
    fn test_perfect_hash() {
        let is_perfect = |mul: u32| {
            let mut used = [false; 1 << OP_HASH_BITS];
            OPMAP_OPS
                .iter()
                .all(|op| !mem::replace(&mut used[op_slot(op.key(), mul, BASELINE)], true))
        };
        if !is_perfect(OP_MUL) {
            let mul = (1u32..).step_by(0x1357_9ABE).take(1 << 24).find(|&mul| is_perfect(mul));
            panic!("`OP_MUL` produces collisions. This one doesn't: {mul:#x?}");
        }
    }
}
