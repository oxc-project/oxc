//! Classify a scanned identifier as a keyword or [`Kind::Ident`].
//!
//! This lookup lets all ASCII letters that can start a keyword share one identifier handler,
//! reducing the number of indirect-call targets in byte dispatch. It accepts either a source
//! slice or the decoded spelling of an escaped identifier; scanning and decoding happen elsewhere.
//!
//! Keywords are 2 to 11 bytes long. For those lengths, in-bounds loads pack the complete
//! spelling into an eight-byte prefix and a three-byte suffix, with the length stored
//! alongside the suffix. A multiply-and-shift hash of the prefix selects one entry in a
//! 256-entry (4 KiB) static table. Each keyword has a unique prefix, so the table lookup
//! can proceed independently of assembling the suffix. Comparing the complete spelling and
//! length rejects non-keywords that hash to the same slot. Lookup needs no allocation,
//! padded input, or collision probing.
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
const HASH_SEED: u64 = 11_038_023_778_300_389_573;

// Only eight hash bits are retained, so the result fits usize on every target.
const fn slot(prefix: u64) -> usize {
    (prefix.wrapping_mul(HASH_SEED) >> 56) as usize
}

// Each 16-byte entry stores the complete keyword and its length. Hash matches alone
// do not establish equality; non-keywords which share a slot are rejected below.
static TABLE: [Entry; 256] = {
    let mut table = [Entry { prefix: 0, suffix_and_len: 0, kind: Kind::Ident }; 256];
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
        let slot = slot(prefix);
        assert!(matches!(table[slot].kind, Kind::Ident), "keyword hash collision");
        table[slot] = Entry { prefix, suffix_and_len, kind };
    }
    table
};

/// Escaped spellings and identifiers close to EOF may not have twelve readable bytes.
#[cold]
pub(super) fn match_keyword(bytes: &[u8]) -> Kind {
    if !(2..12).contains(&bytes.len()) {
        return Kind::Ident;
    }
    let mut buf = [0; 12];
    buf[..bytes.len()].copy_from_slice(bytes);
    match_bytes(&buf, bytes.len())
}

/// Scan an identifier of length `len` at the beginning of `source`. With enough
/// source bytes available, use the same two loads for all supported lengths.
/// Mask out any bytes following the identifier before hashing and comparing.
#[inline]
pub(super) fn match_source_keyword(source: &[u8], len: usize) -> Kind {
    if !(2..12).contains(&len) {
        return Kind::Ident;
    }

    let Some(bytes) = source.first_chunk::<12>() else {
        oxc_data_structures::branch_hints::cold_path();
        return match_keyword(&source[..len]);
    };
    match_bytes(bytes, len)
}

#[inline]
fn match_bytes(bytes: &[u8; 12], len: usize) -> Kind {
    let (prefix_mask, suffix_mask, len_bits) = MASKS[len];
    let prefix = u64::from_le_bytes(bytes[..8].try_into().unwrap()) & prefix_mask;
    let suffix = u32::from_le_bytes(bytes[8..].try_into().unwrap()) & suffix_mask;
    lookup(prefix, suffix | len_bits)
}

static MASKS: [(u64, u32, u32); 12] = {
    let mut masks = [(0, 0, 0); 12];
    let mut len = 2;
    while len < 12 {
        let mask = (1_u128 << (len * 8)) - 1;
        // Split the low `len` bytes across the prefix and suffix. The top byte
        // of the suffix is reserved for the length (at most 11).
        #[expect(clippy::cast_possible_truncation)]
        let parts = (mask as u64, (mask >> 64) as u32, (len as u32) << 24);
        masks[len] = parts;
        len += 1;
    }
    masks
};

#[inline]
fn lookup(prefix: u64, suffix_and_len: u32) -> Kind {
    let entry = TABLE[slot(prefix)];
    let diff = (entry.prefix ^ prefix) | u64::from(entry.suffix_and_len ^ suffix_and_len);
    if diff == 0 { entry.kind } else { Kind::Ident }
}
