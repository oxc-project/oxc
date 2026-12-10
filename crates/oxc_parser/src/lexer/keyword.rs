//! Classify a scanned identifier as a keyword or [`Kind::Ident`].
//!
//! This lookup lets all ASCII letters that can start a keyword share one identifier handler,
//! reducing the number of indirect-call targets in byte dispatch. It accepts either a source
//! slice or the decoded spelling of an escaped identifier; scanning and decoding happen elsewhere.
//!
//! Keywords are 2 to 11 bytes long. For those lengths, overlapping, in-bounds loads pack the
//! complete spelling into an eight-byte prefix and a three-byte suffix, with the length stored
//! alongside the suffix. A multiply-and-shift hash selects one entry in a 512-entry (8 KiB)
//! static table. Comparing the full spelling and length rejects non-keywords that hash to the
//! same slot. Lookup needs no allocation or collision probing.
//!
//! There are 2 versions of the lookup, which differ only in how they load the spelling:
//!
//! * [`match_keyword`] takes a slice, and reads only the bytes of the slice. It selects which
//!   overlapping loads to perform from the length, which costs 2 branches on the length.
//! * [`match_keyword_in_source`] is for an identifier in source text. Source text is followed
//!   by padding, so it loads 12 bytes from the start of the identifier whatever its length,
//!   and masks off the bytes after the identifier. It has no branches on the length,
//!   other than the check that it's a length a keyword can have.
//!
//! The table is built at compile time from [`Kind::VARIANTS`], using [`Kind::is_any_keyword`]
//! and [`Kind::to_str`] as the source of keyword spellings. The hash gives each current keyword
//! a distinct slot; compile-time assertions reject collisions or unsupported keyword lengths.
//! Adding a keyword may require a new hash multiplier and an update to the byte-handler table
//! if its first letter currently bypasses keyword lookup.

use super::Kind;

#[derive(Clone, Copy)]
struct Entry {
    prefix: u64,
    suffix_and_len: u32,
    kind: Kind,
}

// Collision-free for the current keywords. Table construction rejects collisions
// when keywords change; choose a new multiplier if needed. Update the byte-handler
// table if a new keyword starts with a letter currently routed to IDT.
const HASH_SEED: u64 = 17_825_894_737_173_976_417;

// Only nine hash bits are retained, so the result fits usize on every target.
const fn slot(prefix: u64, suffix_and_len: u32) -> usize {
    ((prefix ^ ((suffix_and_len as u64) << 21)).wrapping_mul(HASH_SEED) >> 55) as usize
}

// Each 16-byte entry stores the complete keyword and its length. Hash matches alone
// do not establish equality; non-keywords which share a slot are rejected below.
static TABLE: [Entry; 512] = {
    let mut table = [Entry { prefix: 0, suffix_and_len: 0, kind: Kind::Ident }; 512];
    let mut index = 0;
    while index < Kind::VARIANTS.len() {
        let kind = Kind::VARIANTS[index];
        index += 1;
        if !kind.is_any_keyword() {
            continue;
        }
        let bytes = kind.to_str().as_bytes();
        assert!(bytes.len() >= 2 && bytes.len() <= 11);
        let mut prefix = [0; 8];
        let mut suffix_and_len = [0; 4];
        // The length check above proves this fits in a byte.
        #[expect(clippy::cast_possible_truncation)]
        let len = bytes.len() as u8;
        suffix_and_len[3] = len;
        let mut byte_index = 0;
        while byte_index < bytes.len() {
            if byte_index < 8 {
                prefix[byte_index] = bytes[byte_index];
            } else {
                suffix_and_len[byte_index - 8] = bytes[byte_index];
            }
            byte_index += 1;
        }
        let prefix = u64::from_le_bytes(prefix);
        let suffix_and_len = u32::from_le_bytes(suffix_and_len);
        let slot = slot(prefix, suffix_and_len);
        assert!(matches!(table[slot].kind, Kind::Ident), "keyword hash collision");
        table[slot] = Entry { prefix, suffix_and_len, kind };
    }
    table
};

/// Number of bytes which [`match_keyword_in_source`] requires to be readable from the start
/// of an identifier.
pub(super) const KEYWORD_LOAD_LEN: usize = 12;

/// Classify an identifier in source text as a keyword or [`Kind::Ident`].
///
/// `bytes` is the [`KEYWORD_LOAD_LEN`] bytes of source starting at the start of the identifier.
/// `len` is the length of the identifier in bytes. Where the identifier is shorter than
/// `KEYWORD_LOAD_LEN`, the rest of `bytes` is whatever follows it in source (possibly padding),
/// and is ignored.
#[expect(clippy::inline_always)]
#[inline(always)]
pub(super) fn match_keyword_in_source(bytes: [u8; KEYWORD_LOAD_LEN], len: usize) -> Kind {
    if !(2..12).contains(&len) {
        return Kind::Ident;
    }

    let [b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11] = bytes;
    let prefix = u64::from_le_bytes([b0, b1, b2, b3, b4, b5, b6, b7]);
    let suffix = u32::from_le_bytes([b8, b9, b10, b11]);

    // Mask off bytes after the end of the identifier.
    // 2 <= len <= 11, so number of bytes in prefix is 2 to 8, and number in suffix is 0 to 3.
    // So the shifts are 0 to 48 bits for prefix, and 0 to 24 bits for suffix.
    let prefix_len = if len < 8 { len } else { 8 };
    let prefix = prefix & (u64::MAX >> ((8 - prefix_len) * 8));
    let suffix_len = len - prefix_len;
    let suffix = suffix & ((1u32 << (suffix_len * 8)) - 1);

    lookup(prefix, suffix, len)
}

#[expect(clippy::inline_always)]
#[inline(always)]
pub(super) fn match_keyword(bytes: &[u8]) -> Kind {
    let len = bytes.len();
    if !(2..12).contains(&len) {
        return Kind::Ident;
    }

    // Overlapping loads assemble the identifier without reading beyond its slice.
    // Decoded escaped identifiers are not followed by padding, as source text is.
    // SAFETY: The length check proves 2 <= len <= 11. Each branch reads the first
    // 2/4/8 bytes and the last 2/4 bytes, all within the slice. Unaligned loads do not
    // require the identifier to start at an aligned address.
    let (prefix, suffix) = unsafe {
        let ptr = bytes.as_ptr();
        if len <= 4 {
            let first = u64::from(u16::from_le(ptr.cast::<u16>().read_unaligned()));
            let last = u64::from(u16::from_le(ptr.add(len - 2).cast::<u16>().read_unaligned()));
            (first | (last << ((len - 2) * 8)), 0)
        } else if len <= 8 {
            let first = u64::from(u32::from_le(ptr.cast::<u32>().read_unaligned()));
            let last = u64::from(u32::from_le(ptr.add(len - 4).cast::<u32>().read_unaligned()));
            (first | (last << ((len - 4) * 8)), 0)
        } else {
            let first = u64::from_le(ptr.cast::<u64>().read_unaligned());
            let last = u32::from_le(ptr.add(len - 4).cast::<u32>().read_unaligned());
            (first, last >> ((12 - len) * 8))
        }
    };
    lookup(prefix, suffix, len)
}

/// Look up an identifier in the table.
///
/// `prefix` is the first 8 bytes of the identifier, and `suffix` the rest of them.
/// Both are little-endian, and zero in the bytes after the end of the identifier.
/// `len` is the length of the identifier in bytes, which must be 2 to 11.
#[expect(clippy::inline_always)]
#[inline(always)]
fn lookup(prefix: u64, suffix: u32, len: usize) -> Kind {
    debug_assert!((2..12).contains(&len));
    // Caller guarantees `len <= 11`, so it fits in u32.
    #[expect(clippy::cast_possible_truncation)]
    let suffix_and_len = suffix | ((len as u32) << 24);
    let entry = TABLE[slot(prefix, suffix_and_len)];
    if entry.prefix == prefix && entry.suffix_and_len == suffix_and_len {
        entry.kind
    } else {
        Kind::Ident
    }
}
