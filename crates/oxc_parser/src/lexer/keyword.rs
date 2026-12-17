//! Classify a scanned identifier as a keyword or [`Kind::Ident`].
//!
//! This lookup lets all ASCII letters that can start a keyword share one identifier handler,
//! reducing the number of indirect-call targets in byte dispatch. It accepts either a source
//! slice or the decoded spelling of an escaped identifier.
//!
//! Keywords are 2 to 11 bytes long. A hash of the first two or four bytes and the length
//! selects one entry in a 256-entry (4 KiB) static table. Overlapping, in-bounds loads
//! capture the entire spelling for the equality check, without padding or collision probing.
//!
//! The table is built at compile time from [`Kind::VARIANTS`], using [`Kind::is_any_keyword`]
//! and [`Kind::to_str`] as the source of keyword spellings. The hash gives each current keyword
//! a distinct slot. Compile-time assertions reject collisions or unsupported keyword lengths.
//! Adding a keyword may require a new hash multiplier and an update to the byte-handler table
//! if its first letter currently bypasses keyword lookup.

use super::Kind;

#[derive(Clone, Copy)]
struct Entry {
    ends: u64,
    middle_and_len: u32,
    kind: Kind,
}

// Collision-free for the current keywords. Table construction checks this at compile time.
const HASH_SEED: u32 = 0x9d3e_3bf9;

// Only the first word and length are needed to start the lookup. The length fits
// in a byte and the top eight bits of the product select the slot.
#[expect(clippy::cast_possible_truncation)]
const fn slot(ends: u64, len: usize) -> usize {
    let prefix = ends as u32;
    ((prefix ^ ((len as u32) << 24)).wrapping_mul(HASH_SEED) >> 24) as usize
}

/// Pack the first and last words together, and up to three middle bytes with the length.
/// Use the same packing to build the table and to look up identifiers.
#[expect(clippy::inline_always, clippy::cast_possible_truncation)]
#[inline(always)]
const fn key(bytes: &[u8]) -> (u64, u32) {
    let len = bytes.len();
    assert!(len >= 2 && len <= 11);

    if len < 4 {
        let first = u16::from_le_bytes(*bytes.first_chunk().unwrap());
        let last = u16::from_le_bytes(*bytes.last_chunk().unwrap());
        return ((first as u64) | ((last as u64) << 32), len as u32);
    }

    let (first, rest) = bytes.split_first_chunk().unwrap();
    let last = bytes.last_chunk().unwrap();
    // At most three bytes separate the first and last words. Include them
    // from the word after the first. For shorter names, reuse the first word.
    let middle = if let Some(word) = rest.first_chunk() { word } else { first };
    let first = u32::from_le_bytes(*first);
    let last = u32::from_le_bytes(*last);
    let middle = u32::from_le_bytes(*middle);
    ((first as u64) | ((last as u64) << 32), (middle << 8) | len as u32)
}

// Each 16-byte entry stores the complete keyword and its length so we can
// reject non-keywords that hash to the same slot.
static TABLE: [Entry; 256] = {
    let mut table = [Entry { ends: 0, middle_and_len: 0, kind: Kind::Ident }; 256];
    let mut index = 0;
    while index < Kind::VARIANTS.len() {
        let kind = Kind::VARIANTS[index];
        index += 1;
        if !kind.is_any_keyword() {
            continue;
        }
        let bytes = kind.to_str().as_bytes();
        let (ends, middle_and_len) = key(bytes);
        let slot = slot(ends, bytes.len());
        assert!(matches!(table[slot].kind, Kind::Ident), "keyword hash collision");
        table[slot] = Entry { ends, middle_and_len, kind };
    }
    table
};

#[expect(clippy::inline_always)]
#[inline(always)]
pub(super) fn match_keyword(bytes: &[u8]) -> Kind {
    let len = bytes.len();
    if !(2..12).contains(&len) {
        return Kind::Ident;
    }

    let (ends, middle_and_len) = key(bytes);
    let entry = TABLE[slot(ends, len)];
    if entry.ends == ends && entry.middle_and_len == middle_and_len {
        entry.kind
    } else {
        Kind::Ident
    }
}
