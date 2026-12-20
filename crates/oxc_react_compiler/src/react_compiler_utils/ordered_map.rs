//! Insertion-ordered map and set backed by a `Vec` of entries plus an
//! `FxHashMap` index for O(1) key lookup.
//!
//! These are drop-in replacements for the `indexmap`-based [`FxIndexMap`] /
//! [`FxIndexSet`] used by the HIR (`HIR.blocks`, `BasicBlock.preds`,
//! `Phi.operands`). They exist because `indexmap` has no arena-allocator variant,
//! whereas `Vec` and hash maps do (`oxc_allocator::Vec` / `oxc_allocator::HashMap`).
//! Rebuilding the ordered map from those primitives is the first step toward
//! moving the HIR into an arena; the container semantics (insertion order + O(1)
//! lookup) match `IndexMap`/`IndexSet` so behavior is unchanged.
//!
//! [`FxIndexMap`]: crate::react_compiler_utils::FxIndexMap
//! [`FxIndexSet`]: crate::react_compiler_utils::FxIndexSet

use std::alloc::Layout;
use std::fmt;
use std::hash::Hash;

use oxc_allocator::{
    Allocator, ArenaHashMap, ArenaVec, CloneIn, CloneInOptions, clone_in::clone_in_alloc_size,
};
use rustc_hash::FxHashMap;

/// Insertion-ordered map with O(1) keyed lookup. Mirrors the subset of the
/// `IndexMap` API used by the HIR. Keys are `Copy` (all current keys are ids).
#[derive(Clone)]
pub struct OrderedMap<K, V> {
    /// Entries in insertion order.
    entries: Vec<(K, V)>,
    /// Maps a key to its position in `entries`.
    index: FxHashMap<K, usize>,
}

impl<K, V> Default for OrderedMap<K, V> {
    fn default() -> Self {
        Self { entries: Vec::new(), index: FxHashMap::default() }
    }
}

impl<K: Copy + Eq + Hash, V> OrderedMap<K, V> {
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            entries: Vec::with_capacity(capacity),
            index: FxHashMap::with_capacity_and_hasher(capacity, Default::default()),
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.index.clear();
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.index.contains_key(key)
    }

    /// Position of `key` in insertion order, if present.
    pub fn get_index_of(&self, key: &K) -> Option<usize> {
        self.index.get(key).copied()
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        self.index.get(key).map(|&i| &self.entries[i].1)
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        match self.index.get(key) {
            Some(&i) => Some(&mut self.entries[i].1),
            None => None,
        }
    }

    /// Insert `value` for `key`. If the key already exists its position is kept
    /// and the previous value is returned; otherwise the entry is appended.
    /// Matches `IndexMap::insert`.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        if let Some(&i) = self.index.get(&key) {
            Some(std::mem::replace(&mut self.entries[i].1, value))
        } else {
            let i = self.entries.len();
            self.entries.push((key, value));
            self.index.insert(key, i);
            None
        }
    }

    /// Remove `key`, shifting later entries down to preserve order (O(n)).
    /// Matches `IndexMap::shift_remove`.
    pub fn shift_remove(&mut self, key: &K) -> Option<V> {
        let i = self.index.remove(key)?;
        let (_, value) = self.entries.remove(i);
        // Entries after `i` moved down by one; fix their recorded positions.
        for j in i..self.entries.len() {
            let k = self.entries[j].0;
            self.index.insert(k, j);
        }
        Some(value)
    }

    /// Keep only entries for which `keep` returns true, preserving order.
    /// Matches `IndexMap::retain`.
    pub fn retain(&mut self, mut keep: impl FnMut(&K, &mut V) -> bool) {
        self.entries.retain_mut(|(k, v)| keep(k, v));
        self.index.clear();
        for (i, (k, _)) in self.entries.iter().enumerate() {
            self.index.insert(*k, i);
        }
    }

    /// Remove `key` in O(1) by swapping with the last entry (does not preserve order).
    pub fn swap_remove(&mut self, key: &K) -> Option<V> {
        let i = self.index.remove(key)?;
        let (_, value) = self.entries.swap_remove(i);
        if let Some((moved_k, _)) = self.entries.get(i) {
            self.index.insert(*moved_k, i);
        }
        Some(value)
    }

    /// Consume the map and yield its values in insertion order.
    pub fn into_values(self) -> impl Iterator<Item = V> {
        self.entries.into_iter().map(|(_, v)| v)
    }

    /// Remove and yield all entries (the only range used is `..`).
    pub fn drain(&mut self, range: std::ops::RangeFull) -> std::vec::Drain<'_, (K, V)> {
        self.index.clear();
        self.entries.drain(range)
    }

    pub fn keys(&self) -> impl DoubleEndedIterator<Item = &K> {
        self.entries.iter().map(|(k, _)| k)
    }

    pub fn values(&self) -> impl DoubleEndedIterator<Item = &V> {
        self.entries.iter().map(|(_, v)| v)
    }

    pub fn values_mut(&mut self) -> impl DoubleEndedIterator<Item = &mut V> {
        self.entries.iter_mut().map(|(_, v)| v)
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (&K, &V)> {
        self.entries.iter().map(|(k, v)| (k, v))
    }

    pub fn iter_mut(&mut self) -> impl DoubleEndedIterator<Item = (&K, &mut V)> {
        self.entries.iter_mut().map(|(k, v)| (&*k, v))
    }
}

impl<K: fmt::Debug, V: fmt::Debug> fmt::Debug for OrderedMap<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.entries.iter().map(|(k, v)| (k, v))).finish()
    }
}

/// Insertion-ordered set with O(1) membership. Mirrors the subset of the
/// `IndexSet` API used by the HIR.
#[derive(Clone)]
pub struct OrderedSet<K> {
    entries: Vec<K>,
    index: FxHashMap<K, usize>,
}

impl<K> Default for OrderedSet<K> {
    fn default() -> Self {
        Self { entries: Vec::new(), index: FxHashMap::default() }
    }
}

impl<K: Copy + Eq + Hash> OrderedSet<K> {
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.index.clear();
    }

    pub fn contains(&self, key: &K) -> bool {
        self.index.contains_key(key)
    }

    /// Insert `key`; returns true if it was newly added. Matches `IndexSet::insert`.
    pub fn insert(&mut self, key: K) -> bool {
        if self.index.contains_key(&key) {
            return false;
        }
        let i = self.entries.len();
        self.entries.push(key);
        self.index.insert(key, i);
        true
    }

    /// Remove `key`, shifting later entries down to preserve order (O(n)).
    /// Matches `IndexSet::shift_remove`.
    pub fn shift_remove(&mut self, key: &K) -> bool {
        let Some(i) = self.index.remove(key) else {
            return false;
        };
        self.entries.remove(i);
        for j in i..self.entries.len() {
            let k = self.entries[j];
            self.index.insert(k, j);
        }
        true
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &K> {
        self.entries.iter()
    }
}

impl<K: fmt::Debug> fmt::Debug for OrderedSet<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.entries.iter()).finish()
    }
}

/// Borrowing iterator over an [`OrderedMap`], yielding `(&K, &V)` in insertion order.
pub struct Iter<'a, K, V>(std::slice::Iter<'a, (K, V)>);

impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(|(k, v)| (k, v))
    }
}

/// Mutable-borrowing iterator over an [`OrderedMap`], yielding `(&K, &mut V)`.
pub struct IterMut<'a, K, V>(std::slice::IterMut<'a, (K, V)>);

impl<'a, K, V> Iterator for IterMut<'a, K, V> {
    type Item = (&'a K, &'a mut V);
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(|(k, v)| (&*k, v))
    }
}

impl<K, V> IntoIterator for OrderedMap<K, V> {
    type Item = (K, V);
    type IntoIter = std::vec::IntoIter<(K, V)>;
    fn into_iter(self) -> Self::IntoIter {
        self.entries.into_iter()
    }
}

impl<'a, K, V> IntoIterator for &'a OrderedMap<K, V> {
    type Item = (&'a K, &'a V);
    type IntoIter = Iter<'a, K, V>;
    fn into_iter(self) -> Self::IntoIter {
        Iter(self.entries.iter())
    }
}

impl<'a, K, V> IntoIterator for &'a mut OrderedMap<K, V> {
    type Item = (&'a K, &'a mut V);
    type IntoIter = IterMut<'a, K, V>;
    fn into_iter(self) -> Self::IntoIter {
        IterMut(self.entries.iter_mut())
    }
}

impl<K: Copy + Eq + Hash, V> std::ops::Index<&K> for OrderedMap<K, V> {
    type Output = V;
    fn index(&self, key: &K) -> &V {
        self.get(key).expect("OrderedMap: no entry found for key")
    }
}

impl<K> IntoIterator for OrderedSet<K> {
    type Item = K;
    type IntoIter = std::vec::IntoIter<K>;
    fn into_iter(self) -> Self::IntoIter {
        self.entries.into_iter()
    }
}

impl<'a, K> IntoIterator for &'a OrderedSet<K> {
    type Item = &'a K;
    type IntoIter = std::slice::Iter<'a, K>;
    fn into_iter(self) -> Self::IntoIter {
        self.entries.iter()
    }
}

// =============================================================================
// Arena-backed variants
// =============================================================================
//
// These mirror the [`OrderedMap`] / [`OrderedSet`] container semantics
// (insertion order + O(1) keyed lookup) but store their entries and index in an
// arena allocator via [`oxc_allocator::Vec`] / [`oxc_allocator::HashMap`]. They
// intentionally do **not** implement `Default` or `Clone`: arena containers must
// be constructed with an allocator (`new_in`) and cloned same-arena via
// [`CloneIn`]. Used by the HIR (`BasicBlock.preds`, `Phi.operands`) as it moves
// into the arena.

/// Insertion-ordered map with O(1) keyed lookup, backed by an arena allocator.
/// Mirrors the subset of the [`OrderedMap`] API used by the HIR.
pub struct ArenaOrderedMap<'a, K, V> {
    /// Entries in insertion order.
    entries: ArenaVec<'a, (K, V)>,
    /// Maps a key to its position in `entries`.
    index: ArenaHashMap<'a, K, usize>,
}

impl<'a, K: Copy + Eq + Hash, V> ArenaOrderedMap<'a, K, V> {
    pub fn new_in(allocator: &'a Allocator) -> Self {
        Self { entries: ArenaVec::new_in(&allocator), index: ArenaHashMap::new_in(allocator) }
    }

    pub fn with_capacity_in(capacity: usize, allocator: &'a Allocator) -> Self {
        Self {
            entries: ArenaVec::with_capacity_in(capacity, &allocator),
            index: ArenaHashMap::with_capacity_in(capacity, allocator),
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.index.clear();
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.index.contains_key(key)
    }

    /// Position of `key` in insertion order, if present.
    pub fn get_index_of(&self, key: &K) -> Option<usize> {
        self.index.get(key).copied()
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        self.index.get(key).map(|&i| &self.entries[i].1)
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        match self.index.get(key) {
            Some(&i) => Some(&mut self.entries[i].1),
            None => None,
        }
    }

    /// Insert `value` for `key`. If the key already exists its position is kept
    /// and the previous value is returned; otherwise the entry is appended.
    /// Matches `IndexMap::insert`.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        if let Some(&i) = self.index.get(&key) {
            Some(std::mem::replace(&mut self.entries[i].1, value))
        } else {
            let i = self.entries.len();
            self.entries.push((key, value));
            self.index.insert(key, i);
            None
        }
    }

    /// Remove `key`, shifting later entries down to preserve order (O(n)).
    /// Matches `IndexMap::shift_remove`.
    pub fn shift_remove(&mut self, key: &K) -> Option<V> {
        let i = self.index.remove(key)?;
        let (_, value) = self.entries.remove(i);
        // Entries after `i` moved down by one; fix their recorded positions.
        for j in i..self.entries.len() {
            let k = self.entries[j].0;
            self.index.insert(k, j);
        }
        Some(value)
    }

    /// Keep only entries for which `keep` returns true, preserving order.
    /// Matches `IndexMap::retain`.
    pub fn retain(&mut self, mut keep: impl FnMut(&K, &mut V) -> bool) {
        self.entries.retain_mut(|(k, v)| keep(k, v));
        self.index.clear();
        for (i, (k, _)) in self.entries.iter().enumerate() {
            self.index.insert(*k, i);
        }
    }

    pub fn keys(&self) -> impl DoubleEndedIterator<Item = &K> {
        self.entries.iter().map(|(k, _)| k)
    }

    pub fn values(&self) -> impl DoubleEndedIterator<Item = &V> {
        self.entries.iter().map(|(_, v)| v)
    }

    pub fn values_mut(&mut self) -> impl DoubleEndedIterator<Item = &mut V> {
        self.entries.iter_mut().map(|(_, v)| v)
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (&K, &V)> {
        self.entries.iter().map(|(k, v)| (k, v))
    }

    pub fn iter_mut(&mut self) -> impl DoubleEndedIterator<Item = (&K, &mut V)> {
        self.entries.iter_mut().map(|(k, v)| (&*k, v))
    }
}

impl<K: fmt::Debug, V: fmt::Debug> fmt::Debug for ArenaOrderedMap<'_, K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.entries.iter().map(|(k, v)| (k, v))).finish()
    }
}

impl<'a, 'i, K, V> IntoIterator for &'i ArenaOrderedMap<'a, K, V> {
    type Item = (&'i K, &'i V);
    type IntoIter = Iter<'i, K, V>;
    fn into_iter(self) -> Self::IntoIter {
        Iter(self.entries.iter())
    }
}

impl<'a, 'i, K, V> IntoIterator for &'i mut ArenaOrderedMap<'a, K, V> {
    type Item = (&'i K, &'i mut V);
    type IntoIter = IterMut<'i, K, V>;
    fn into_iter(self) -> Self::IntoIter {
        IterMut(self.entries.iter_mut())
    }
}

impl<K: Copy + Eq + Hash, V> std::ops::Index<&K> for ArenaOrderedMap<'_, K, V> {
    type Output = V;
    fn index(&self, key: &K) -> &V {
        self.get(key).expect("ArenaOrderedMap: no entry found for key")
    }
}

impl<'a, K, V> CloneIn<'a> for ArenaOrderedMap<'a, K, V>
where
    K: Copy + Eq + Hash + CloneIn<'a, Cloned = K> + 'a,
    V: CloneIn<'a, Cloned = V>,
{
    type Cloned = ArenaOrderedMap<'a, K, V>;

    fn clone_in_impl(&self, options: &CloneInOptions<'a, '_>, alloc: &'a Allocator) -> Self {
        let entries = self.entries.clone_in_impl(options, alloc);

        // Build the index from `entries`, rather than cloning `self.index`.
        // Iterating a `Vec` is cheaper than iterating a hash table, and `entries` was just cloned.
        let mut index = ArenaHashMap::with_capacity_in(entries.len(), alloc);
        for (i, (k, _)) in entries.iter().enumerate() {
            // `entries` holds the cloned keys, so copy them, rather than cloning them again
            index.insert(*k, i);
        }

        ArenaOrderedMap { entries, index }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        // The clone of an empty map allocates nothing.
        // `clone_in_alloc_size` of an empty `entries` isn't 0 if has higher alignment than `usize`,
        // so it would be incorrect.
        if self.is_empty() {
            return 0;
        }

        // `clone_in_impl` clones the keys into `entries`, and copies them into the new index.
        // `self.index.clone_in_size` counts the new index and the keys, so count only
        // the allocation and the values for `entries`.
        clone_in_alloc_size(Layout::for_value(self.entries.as_slice()))
            + self.entries.iter().map(|(_, v)| v.clone_in_size(options)).sum::<usize>()
            + self.index.clone_in_size(options)
    }
}

/// Insertion-ordered set with O(1) membership, backed by an arena allocator.
/// Mirrors the subset of the [`OrderedSet`] API used by the HIR.
pub struct ArenaOrderedSet<'a, K> {
    entries: ArenaVec<'a, K>,
    index: ArenaHashMap<'a, K, usize>,
}

impl<'a, K: Copy + Eq + Hash> ArenaOrderedSet<'a, K> {
    pub fn new_in(allocator: &'a Allocator) -> Self {
        Self { entries: ArenaVec::new_in(&allocator), index: ArenaHashMap::new_in(allocator) }
    }

    pub fn with_capacity_in(capacity: usize, allocator: &'a Allocator) -> Self {
        Self {
            entries: ArenaVec::with_capacity_in(capacity, &allocator),
            index: ArenaHashMap::with_capacity_in(capacity, allocator),
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.index.clear();
    }

    pub fn contains(&self, key: &K) -> bool {
        self.index.contains_key(key)
    }

    /// Insert `key`; returns true if it was newly added. Matches `IndexSet::insert`.
    pub fn insert(&mut self, key: K) -> bool {
        if self.index.contains_key(&key) {
            return false;
        }
        let i = self.entries.len();
        self.entries.push(key);
        self.index.insert(key, i);
        true
    }

    /// Remove `key`, shifting later entries down to preserve order (O(n)).
    /// Matches `IndexSet::shift_remove`.
    pub fn shift_remove(&mut self, key: &K) -> bool {
        let Some(i) = self.index.remove(key) else {
            return false;
        };
        self.entries.remove(i);
        for j in i..self.entries.len() {
            let k = self.entries[j];
            self.index.insert(k, j);
        }
        true
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &K> {
        self.entries.iter()
    }
}

impl<K: fmt::Debug> fmt::Debug for ArenaOrderedSet<'_, K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.entries.iter()).finish()
    }
}

impl<'a, 'i, K> IntoIterator for &'i ArenaOrderedSet<'a, K> {
    type Item = &'i K;
    type IntoIter = std::slice::Iter<'i, K>;
    fn into_iter(self) -> Self::IntoIter {
        self.entries.iter()
    }
}

impl<'a, K> CloneIn<'a> for ArenaOrderedSet<'a, K>
where
    K: Copy + Eq + Hash + CloneIn<'a, Cloned = K> + 'a,
{
    type Cloned = ArenaOrderedSet<'a, K>;

    fn clone_in_impl(&self, options: &CloneInOptions<'a, '_>, alloc: &'a Allocator) -> Self {
        let entries = self.entries.clone_in_impl(options, alloc);

        // Build the index from `entries`, rather than cloning `self.index`.
        // Iterating a `Vec` is cheaper than iterating a hash table, and `entries` was just cloned.
        let mut index = ArenaHashMap::with_capacity_in(entries.len(), alloc);
        for (i, k) in entries.iter().enumerate() {
            // `entries` holds the cloned keys, so copy them, rather than cloning them again
            index.insert(*k, i);
        }

        ArenaOrderedSet { entries, index }
    }

    fn clone_in_size(&self, options: &CloneInOptions<'_, '_>) -> usize {
        // The clone of an empty set allocates nothing.
        // `clone_in_alloc_size` of an empty `entries` isn't 0 if has higher alignment than `usize`,
        // so it would be incorrect.
        if self.is_empty() {
            return 0;
        }

        // `clone_in_impl` clones the keys into `entries`, and copies them into the new index.
        // `self.index.clone_in_size` counts the new index and the keys, so count only
        // the allocation for `entries`.
        clone_in_alloc_size(Layout::for_value(self.entries.as_slice()))
            + self.index.clone_in_size(options)
    }
}

#[cfg(test)]
mod tests {
    use super::{ArenaOrderedMap, ArenaOrderedSet, OrderedMap, OrderedSet};

    #[test]
    fn map_insert_order_and_lookup() {
        let mut m: OrderedMap<u32, &str> = OrderedMap::default();
        assert_eq!(m.insert(3, "a"), None);
        assert_eq!(m.insert(1, "b"), None);
        assert_eq!(m.insert(2, "c"), None);
        // Re-insert keeps position, returns old value.
        assert_eq!(m.insert(1, "B"), Some("b"));
        assert_eq!(m.keys().copied().collect::<Vec<_>>(), vec![3, 1, 2]);
        assert_eq!(m.get(&1), Some(&"B"));
        assert_eq!(m.get_index_of(&2), Some(2));
        assert_eq!(m.get_index_of(&9), None);
        assert_eq!(m.len(), 3);
    }

    #[test]
    fn map_shift_remove_preserves_order_and_reindexes() {
        let mut m: OrderedMap<u32, u32> = OrderedMap::default();
        for k in [10, 20, 30, 40] {
            m.insert(k, k * 10);
        }
        assert_eq!(m.shift_remove(&20), Some(200));
        assert_eq!(m.shift_remove(&99), None);
        assert_eq!(m.keys().copied().collect::<Vec<_>>(), vec![10, 30, 40]);
        // Every surviving key still resolves to the right value after reindexing.
        assert_eq!(m.get(&10), Some(&100));
        assert_eq!(m.get(&30), Some(&300));
        assert_eq!(m.get(&40), Some(&400));
        assert_eq!(m.get_index_of(&40), Some(2));
    }

    #[test]
    fn map_retain_and_drain() {
        let mut m: OrderedMap<u32, u32> = OrderedMap::default();
        for k in [1, 2, 3, 4, 5] {
            m.insert(k, k);
        }
        m.retain(|k, _| k % 2 == 1);
        assert_eq!(
            m.iter().map(|(k, v)| (*k, *v)).collect::<Vec<_>>(),
            vec![(1, 1), (3, 3), (5, 5)]
        );
        assert_eq!(m.get_index_of(&5), Some(2));
        let drained: Vec<_> = m.drain(..).collect();
        assert_eq!(drained, vec![(1, 1), (3, 3), (5, 5)]);
        assert!(m.is_empty());
        assert_eq!(m.get(&1), None);
    }

    #[test]
    fn set_insert_contains_shift_remove() {
        let mut s: OrderedSet<u32> = OrderedSet::default();
        assert!(s.insert(5));
        assert!(s.insert(1));
        assert!(!s.insert(5)); // duplicate
        assert!(s.contains(&1));
        assert_eq!(s.iter().copied().collect::<Vec<_>>(), vec![5, 1]);
        assert!(s.shift_remove(&5));
        assert!(!s.shift_remove(&5));
        assert_eq!(s.iter().copied().collect::<Vec<_>>(), vec![1]);
        assert!(!s.contains(&5));
    }

    #[test]
    fn arena_map_insert_order_and_lookup() {
        let allocator = oxc_allocator::Allocator::default();
        let mut m: ArenaOrderedMap<u32, &str> = ArenaOrderedMap::new_in(&allocator);
        assert!(m.is_empty());
        assert_eq!(m.insert(3, "a"), None);
        assert_eq!(m.insert(1, "b"), None);
        assert_eq!(m.insert(2, "c"), None);
        // Re-insert keeps position, returns old value.
        assert_eq!(m.insert(1, "B"), Some("b"));
        assert_eq!(m.keys().copied().collect::<Vec<_>>(), vec![3, 1, 2]);
        assert_eq!(m.get(&1), Some(&"B"));
        assert_eq!(m[&1], "B");
        assert!(m.contains_key(&2));
        assert_eq!(m.get_index_of(&2), Some(2));
        assert_eq!(m.get_index_of(&9), None);
        assert_eq!(m.len(), 3);
    }

    #[test]
    fn arena_map_shift_remove_preserves_order_and_reindexes() {
        let allocator = oxc_allocator::Allocator::default();
        let mut m: ArenaOrderedMap<u32, u32> = ArenaOrderedMap::new_in(&allocator);
        for k in [10, 20, 30, 40] {
            m.insert(k, k * 10);
        }
        assert_eq!(m.shift_remove(&20), Some(200));
        assert_eq!(m.shift_remove(&99), None);
        assert_eq!(m.keys().copied().collect::<Vec<_>>(), vec![10, 30, 40]);
        assert_eq!(m.get(&10), Some(&100));
        assert_eq!(m.get(&30), Some(&300));
        assert_eq!(m.get(&40), Some(&400));
        assert_eq!(m.get_index_of(&40), Some(2));
    }

    #[test]
    fn arena_map_retain_iter_and_clear() {
        let allocator = oxc_allocator::Allocator::default();
        let mut m: ArenaOrderedMap<u32, u32> = ArenaOrderedMap::with_capacity_in(8, &allocator);
        for k in [1, 2, 3, 4, 5] {
            m.insert(k, k);
        }
        m.retain(|k, _| k % 2 == 1);
        assert_eq!(
            m.iter().map(|(k, v)| (*k, *v)).collect::<Vec<_>>(),
            vec![(1, 1), (3, 3), (5, 5)]
        );
        assert_eq!(m.get_index_of(&5), Some(2));
        // `&Self` IntoIterator + `values_mut`.
        for v in m.values_mut() {
            *v += 100;
        }
        assert_eq!(
            (&m).into_iter().map(|(k, v)| (*k, *v)).collect::<Vec<_>>(),
            vec![(1, 101), (3, 103), (5, 105)]
        );
        m.clear();
        assert!(m.is_empty());
        assert_eq!(m.get(&1), None);
    }

    #[test]
    fn arena_set_insert_contains_shift_remove() {
        let allocator = oxc_allocator::Allocator::default();
        let mut s: ArenaOrderedSet<u32> = ArenaOrderedSet::new_in(&allocator);
        assert!(s.insert(5));
        assert!(s.insert(1));
        assert!(!s.insert(5)); // duplicate
        assert!(s.contains(&1));
        assert_eq!(s.iter().copied().collect::<Vec<_>>(), vec![5, 1]);
        assert_eq!((&s).into_iter().copied().collect::<Vec<_>>(), vec![5, 1]);
        assert!(s.shift_remove(&5));
        assert!(!s.shift_remove(&5));
        assert_eq!(s.iter().copied().collect::<Vec<_>>(), vec![1]);
        assert!(!s.contains(&5));
        assert_eq!(s.len(), 1);
    }
}
