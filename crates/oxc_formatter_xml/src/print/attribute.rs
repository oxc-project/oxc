//! Attributes: their quoting and their order.

use std::cmp::Ordering;

use oxc_formatter_core::{
    builders::{text, token},
    write,
};
use oxc_xml_parser::ast::{Attribute, Quote};

use super::XmlFormatter;
use cow_utils::CowUtils;

use crate::options::QuoteAttributes;

/// `name="value"`, quoted as `xmlQuoteAttributes` says.
pub fn write_attribute(attribute: &Attribute, f: &mut XmlFormatter<'_, '_>) {
    let source = f.context().source();
    let quote_attributes = f.options().quote_attributes;
    let value = attribute.value.span.slice(source);
    write!(f, [text(attribute.name.span.slice(source)), token("=")]);
    let (quote, escaped) = match (quote_attributes, attribute.value.quote) {
        (QuoteAttributes::Double, _) => (token("\""), Some(("\"", "&quot;"))),
        (QuoteAttributes::Single, _) => (token("'"), Some(("'", "&apos;"))),
        (QuoteAttributes::Preserve, Quote::Double) => (token("\""), None),
        (QuoteAttributes::Preserve, Quote::Single) => (token("'"), None),
    };
    write!(f, quote);
    match escaped {
        Some((from, to)) if value.contains(from) => {
            let replaced = value.cow_replace(from, to);
            let replaced = f.allocator().alloc_str(&replaced);
            write!(f, text(replaced).without_expand_parent());
        }
        _ => write!(f, text(value).without_expand_parent()),
    }
    write!(f, quote);
}

/// The attributes in `xmlSortAttributesByKey` order.
///
/// The plugin sorts with an inconsistent comparator (`xmlns` first, then the namespaced, then the rest) and V8's
/// `Array.prototype.sort`, so this runs the same algorithm: for fewer than 64 attributes, one run made by
/// V8's `CountAndMakeRun` and `BinaryInsertionSort`, which is all there is to V8's TimSort at that size.
/// Past that, a merge sort of the same comparator (the order of an inconsistent comparator may then differ).
pub fn sorted<'b>(attributes: &'b [Attribute], source: &str) -> Vec<&'b Attribute> {
    let mut sorted: Vec<&Attribute> = attributes.iter().collect();
    let compare = |left: &&Attribute, right: &&Attribute| {
        compare_keys(left.name.span.slice(source), right.name.span.slice(source))
    };
    if sorted.len() < 64 {
        v8_sort(&mut sorted, &compare);
    } else {
        // `Vec::sort_by` may panic on a comparator that is no total order; a merge sort never does.
        merge_sort(&mut sorted, &compare);
    }
    sorted
}

fn compare_keys(left: &str, right: &str) -> Ordering {
    // `xmlns` first: the plugin returns -1 whenever the left one is `xmlns`, then 1 when the right one is.
    if left == "xmlns" {
        return Ordering::Less;
    }
    if right == "xmlns" {
        return Ordering::Greater;
    }
    if left.contains(':') && right.contains(':') {
        let (left_namespace, left_key) = left.split_once(':').unwrap();
        let (right_namespace, right_key) = right.split_once(':').unwrap();
        // `split(":")` keeps the part before the second colon as the key: `a:b:c` is `a`, `b`.
        let left_key = left_key.split(':').next().unwrap();
        let right_key = right_key.split(':').next().unwrap();
        if left_namespace == right_namespace {
            return locale_compare(left_key, right_key);
        }
        if left_namespace == "xmlns" {
            return Ordering::Less;
        }
        if right_namespace == "xmlns" {
            return Ordering::Greater;
        }
        return locale_compare(left_namespace, right_namespace);
    }
    if left.contains(':') {
        return Ordering::Less;
    }
    if right.contains(':') {
        return Ordering::Greater;
    }
    locale_compare(left, right)
}

/// An approximation of `String.prototype.localeCompare` under the ICU root collation, for ASCII:
/// whitespace and punctuation, then digits, then letters ignoring case; on a tie a lowercase letter sorts first.
/// Other letters sort after the ASCII ones by code point, other marks among the punctuation.
fn locale_compare(left: &str, right: &str) -> Ordering {
    const PUNCTUATION: &str = "_-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$";
    fn primary(c: char) -> (u8, u32) {
        if c.is_ascii_whitespace() {
            (0, c as u32)
        } else if let Some(i) = PUNCTUATION.find(c) {
            (1, u32::try_from(i).unwrap_or(u32::MAX))
        } else if c.is_ascii_digit() {
            (2, c as u32)
        } else if !c.is_alphanumeric() {
            // A non-ASCII mark such as U+00B7 is punctuation, after the ASCII ones.
            (1, 1000 + c as u32)
        } else if c.is_ascii_alphabetic() {
            (3, c.to_ascii_lowercase() as u32)
        } else {
            (4, c as u32)
        }
    }
    let by_primary = left.chars().map(primary).cmp(right.chars().map(primary));
    if by_primary != Ordering::Equal {
        return by_primary;
    }
    // Tertiary: at the first difference of case, lowercase first.
    for (l, r) in left.chars().zip(right.chars()) {
        if l != r {
            return if l.is_ascii_lowercase() { Ordering::Less } else { Ordering::Greater };
        }
    }
    Ordering::Equal
}

/// V8's sort of fewer than 64 elements: `CountAndMakeRun` then `BinaryInsertionSort`.
fn v8_sort<T: Copy>(items: &mut [T], compare: &impl Fn(&T, &T) -> Ordering) {
    let high = items.len();
    if high < 2 {
        return;
    }
    // CountAndMakeRun(0, high)
    let mut run = 2;
    let descending = compare(&items[1], &items[0]) == Ordering::Less;
    let mut previous = items[1];
    for item in &items[2..high] {
        let order = compare(item, &previous);
        if descending {
            if order != Ordering::Less {
                break;
            }
        } else if order == Ordering::Less {
            break;
        }
        previous = *item;
        run += 1;
    }
    if descending {
        items[..run].reverse();
    }
    // BinaryInsertionSort(0, run, high)
    for start in run..high {
        let pivot = items[start];
        let (mut left, mut right) = (0, start);
        while left < right {
            let mid = left + ((right - left) >> 1);
            if compare(&pivot, &items[mid]) == Ordering::Less {
                right = mid;
            } else {
                left = mid + 1;
            }
        }
        items.copy_within(left..start, left + 1);
        items[left] = pivot;
    }
}

fn merge_sort<T: Copy>(items: &mut [T], compare: &impl Fn(&T, &T) -> Ordering) {
    if items.len() < 2 {
        return;
    }
    let middle = items.len() / 2;
    let (left, right) = items.split_at_mut(middle);
    merge_sort(left, compare);
    merge_sort(right, compare);
    let mut merged = Vec::with_capacity(items.len());
    let (mut i, mut j) = (0, middle);
    while i < middle && j < items.len() {
        if compare(&items[j], &items[i]) == Ordering::Less {
            merged.push(items[j]);
            j += 1;
        } else {
            merged.push(items[i]);
            i += 1;
        }
    }
    merged.extend_from_slice(&items[i..middle]);
    merged.extend_from_slice(&items[j..]);
    items.copy_from_slice(&merged);
}
