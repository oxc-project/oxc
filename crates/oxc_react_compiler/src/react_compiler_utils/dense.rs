//! Compact dense data structures for HIR/RF analyses:
//! - [`DenseBitSet`]: inline-stack word-parallel bitset (`SmallVec<[u64; 4]>`, 256 bits inline).
//! - [`CowRadixTree`]: 16-way persistent copy-on-write radix trie (`O(1)` clone, `Rc::ptr_eq` merge skip).

use std::rc::Rc;

use rustc_hash::FxHashSet;
use smallvec::SmallVec;

// =============================================================================
// DenseBitSet
// =============================================================================

/// Word-parallel dense bitset storing up to 256 bits inline on the stack.
#[derive(Debug, Clone, Default)]
pub struct DenseBitSet {
    words: SmallVec<[u64; 4]>,
}

impl PartialEq for DenseBitSet {
    fn eq(&self, other: &Self) -> bool {
        let common = self.words.len().min(other.words.len());
        if self.words[..common] != other.words[..common] {
            return false;
        }
        self.words[common..].iter().all(|&w| w == 0)
            && other.words[common..].iter().all(|&w| w == 0)
    }
}

impl Eq for DenseBitSet {}

impl DenseBitSet {
    #[inline]
    pub fn new() -> Self {
        Self { words: SmallVec::new() }
    }

    #[inline]
    pub fn with_capacity(bits: usize) -> Self {
        let num_words = bits.div_ceil(64);
        Self { words: SmallVec::with_capacity(num_words) }
    }

    #[inline]
    pub fn clear(&mut self) {
        self.words.clear();
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.words.iter().all(|&w| w == 0)
    }

    #[inline]
    pub fn contains(&self, bit: usize) -> bool {
        let word = bit >> 6;
        self.words.get(word).is_some_and(|&w| (w & (1u64 << (bit & 63))) != 0)
    }

    /// Inserts `bit` and returns `true` if it was not previously present.
    #[inline]
    pub fn insert(&mut self, bit: usize) -> bool {
        let word = bit >> 6;
        if word >= self.words.len() {
            self.words.resize(word + 1, 0);
        }
        let mask = 1u64 << (bit & 63);
        let prev = self.words[word];
        self.words[word] = prev | mask;
        (prev & mask) == 0
    }

    /// Removes `bit` and returns `true` if it was previously present.
    #[inline]
    pub fn remove(&mut self, bit: usize) -> bool {
        let word = bit >> 6;
        if let Some(slot) = self.words.get_mut(word) {
            let mask = 1u64 << (bit & 63);
            let prev = *slot;
            *slot = prev & !mask;
            (prev & mask) != 0
        } else {
            false
        }
    }

    /// Word-parallel union (`self |= other`). Returns `true` if `self` changed.
    #[inline]
    pub fn union_with(&mut self, other: &Self) -> bool {
        let mut changed = false;
        let common = self.words.len().min(other.words.len());
        for i in 0..common {
            let prev = self.words[i];
            let next = prev | other.words[i];
            if next != prev {
                self.words[i] = next;
                changed = true;
            }
        }
        if other.words.len() > common {
            let mut last_nonzero = common;
            for i in common..other.words.len() {
                if other.words[i] != 0 {
                    last_nonzero = i + 1;
                }
            }
            if last_nonzero > common {
                self.words.extend_from_slice(&other.words[common..last_nonzero]);
                changed = true;
            }
        }
        changed
    }

    /// Word-parallel intersection (`self &= other`).
    #[inline]
    pub fn intersect_with(&mut self, other: &Self) {
        let common = self.words.len().min(other.words.len());
        for i in 0..common {
            self.words[i] &= other.words[i];
        }
        self.words.truncate(common);
    }

    /// Returns `true` if `self` and `other` share at least one set bit.
    #[inline]
    pub fn any_in(&self, other: &Self) -> bool {
        let common = self.words.len().min(other.words.len());
        for i in 0..common {
            if (self.words[i] & other.words[i]) != 0 {
                return true;
            }
        }
        false
    }

    #[inline]
    pub fn iter(&self) -> DenseBitSetIter<'_> {
        DenseBitSetIter { words: &self.words, word_idx: 0, current_word: 0 }
    }
}

pub struct DenseBitSetIter<'a> {
    words: &'a [u64],
    word_idx: usize,
    current_word: u64,
}

impl Iterator for DenseBitSetIter<'_> {
    type Item = usize;

    #[inline]
    fn next(&mut self) -> Option<usize> {
        while self.current_word == 0 {
            if self.word_idx >= self.words.len() {
                return None;
            }
            self.current_word = self.words[self.word_idx];
            self.word_idx += 1;
        }
        let tz = self.current_word.trailing_zeros() as usize;
        self.current_word &= self.current_word - 1;
        Some(((self.word_idx - 1) << 6) | tz)
    }
}

// =============================================================================
// CowRadixTree: 16-way persistent copy-on-write radix trie keyed by u32
// =============================================================================

const RADIX_BITS: u32 = 4;
const RADIX_SIZE: usize = 16;
const RADIX_MASK: u32 = 0xF;
const MAX_SHIFT: u32 = 28;

#[derive(Debug, Clone)]
enum RadixNode<T> {
    Leaf([Option<T>; RADIX_SIZE]),
    Branch([Option<Rc<RadixNode<T>>>; RADIX_SIZE]),
}

impl<T> RadixNode<T> {
    fn empty_leaf() -> Self {
        Self::Leaf(std::array::from_fn(|_| None))
    }

    fn is_empty(&self) -> bool {
        match self {
            Self::Leaf(slots) => slots.iter().all(Option::is_none),
            Self::Branch(children) => children.iter().all(Option::is_none),
        }
    }
}

/// 16-way persistent copy-on-write radix trie keyed by `u32`.
///
/// Canonical invariants:
/// - Empty tree always has `root == None` and `shift == 0`.
/// - Every `Leaf` / `Branch` reachable from `root` has at least one `Some` slot.
/// - If `root` is a `Branch` (`shift > 0`), at least one slot in `1..16` is `Some`.
///
/// Under these invariants:
/// - `clone()` is `O(1)` (a single `Rc::clone`).
/// - `PartialEq` skips structurally shared subtrees via `Rc::ptr_eq` in `O(1)`.
/// - `merge_with` skips shared subtrees via `Rc::ptr_eq`, steals empty subtrees via `Rc::clone`,
///   and allocates zero nodes when nothing changes.
#[derive(Debug)]
pub struct CowRadixTree<T> {
    root: Option<Rc<RadixNode<T>>>,
    shift: u32,
}

impl<T> Default for CowRadixTree<T> {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Clone for CowRadixTree<T> {
    #[inline]
    fn clone(&self) -> Self {
        Self { root: self.root.clone(), shift: self.shift }
    }
}

impl<T: PartialEq> PartialEq for CowRadixTree<T> {
    fn eq(&self, other: &Self) -> bool {
        if self.shift != other.shift {
            return false;
        }
        match (&self.root, &other.root) {
            (None, None) => true,
            (Some(a), Some(b)) => nodes_eq(a, b),
            _ => false,
        }
    }
}

impl<T: Eq> Eq for CowRadixTree<T> {}

fn nodes_eq<T: PartialEq>(a: &Rc<RadixNode<T>>, b: &Rc<RadixNode<T>>) -> bool {
    if Rc::ptr_eq(a, b) {
        return true;
    }
    match (a.as_ref(), b.as_ref()) {
        (RadixNode::Leaf(sa), RadixNode::Leaf(sb)) => sa == sb,
        (RadixNode::Branch(ca), RadixNode::Branch(cb)) => {
            for i in 0..RADIX_SIZE {
                match (&ca[i], &cb[i]) {
                    (None, None) => {}
                    (Some(xa), Some(xb)) => {
                        if !nodes_eq(xa, xb) {
                            return false;
                        }
                    }
                    _ => return false,
                }
            }
            true
        }
        _ => false,
    }
}

#[inline]
fn min_shift_for_key(key: u32) -> u32 {
    let mut shift = 0u32;
    while shift < MAX_SHIFT && (key >> (shift + RADIX_BITS)) != 0 {
        shift += RADIX_BITS;
    }
    shift
}

impl<T> CowRadixTree<T> {
    #[inline]
    pub const fn new() -> Self {
        Self { root: None, shift: 0 }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }

    /// Returns `true` iff the tree contains strictly one entry, in `O(height)` time.
    pub fn has_single_entry(&self) -> bool {
        let Some(mut node) = self.root.as_deref() else {
            return false;
        };
        loop {
            match node {
                RadixNode::Leaf(slots) => {
                    let mut count = 0usize;
                    for slot in slots {
                        if slot.is_some() {
                            count += 1;
                            if count > 1 {
                                return false;
                            }
                        }
                    }
                    return count == 1;
                }
                RadixNode::Branch(children) => {
                    let mut single: Option<&RadixNode<T>> = None;
                    for c in children.iter().flatten() {
                        if single.is_some() {
                            return false;
                        }
                        single = Some(c.as_ref());
                    }
                    match single {
                        Some(next) => node = next,
                        None => return false,
                    }
                }
            }
        }
    }

    #[inline]
    pub fn contains_key(&self, key: u32) -> bool {
        self.get(key).is_some()
    }

    #[inline]
    pub fn get(&self, key: u32) -> Option<&T> {
        let mut node = self.root.as_deref()?;
        if self.shift < MAX_SHIFT && (key >> (self.shift + RADIX_BITS)) != 0 {
            return None;
        }
        let mut shift = self.shift;
        loop {
            let idx = ((key >> shift) & RADIX_MASK) as usize;
            match node {
                RadixNode::Leaf(slots) => return slots[idx].as_ref(),
                RadixNode::Branch(children) => {
                    node = children[idx].as_deref()?;
                    shift -= RADIX_BITS;
                }
            }
        }
    }

    pub fn for_each(&self, mut f: impl FnMut(u32, &T)) {
        if let Some(root) = &self.root {
            for_each_node(root, 0, self.shift, &mut f);
        }
    }

    /// Visits entries outside subtrees shared with any already visited snapshot.
    /// Entries in an unshared leaf are all visited, even if some values are unchanged.
    pub fn for_each_unshared<'a>(
        &'a self,
        visited: impl IntoIterator<Item = &'a Self>,
        mut f: impl FnMut(u32, &T),
    ) {
        let Some(root) = &self.root else { return };
        let previous = visited.into_iter().filter_map(|tree| {
            let (mut node, mut shift) = (tree.root.as_ref()?, tree.shift);
            // Only slot zero of each extra level overlaps this tree's key range.
            while shift > self.shift {
                let RadixNode::Branch(children) = node.as_ref() else { unreachable!() };
                node = children[0].as_ref()?;
                shift -= RADIX_BITS;
            }
            Some((node, shift))
        });
        with_previous_nodes(previous, |nodes| {
            for_each_unshared_node(root, 0, self.shift, nodes, &mut f);
        });
    }

    fn canonicalize_root(&mut self) {
        while let Some(root) = &self.root {
            match root.as_ref() {
                RadixNode::Leaf(slots) => {
                    if slots.iter().all(Option::is_none) {
                        self.root = None;
                        self.shift = 0;
                    }
                    break;
                }
                RadixNode::Branch(children) => {
                    if children[1..].iter().all(Option::is_none) {
                        let child0 = children[0].clone();
                        self.root = child0;
                        if self.root.is_some() {
                            self.shift -= RADIX_BITS;
                        } else {
                            self.shift = 0;
                        }
                    } else {
                        break;
                    }
                }
            }
        }
    }

    fn promote_to_shift(&mut self, target_shift: u32) {
        debug_assert!(self.root.is_some());
        while self.shift < target_shift {
            let old = self.root.take();
            let mut children: [Option<Rc<RadixNode<T>>>; RADIX_SIZE] =
                std::array::from_fn(|_| None);
            children[0] = old;
            self.root = Some(Rc::new(RadixNode::Branch(children)));
            self.shift += RADIX_BITS;
        }
    }
}

impl<T: Clone> CowRadixTree<T> {
    pub fn insert(&mut self, key: u32, value: T) -> Option<T> {
        let needed_shift = min_shift_for_key(key);
        if self.root.is_none() {
            self.shift = needed_shift;
            let mut node = RadixNode::empty_leaf();
            if let RadixNode::Leaf(slots) = &mut node {
                slots[(key & RADIX_MASK) as usize] = Some(value);
            }
            let mut rc = Rc::new(node);
            let mut s = 0u32;
            while s < needed_shift {
                s += RADIX_BITS;
                let mut children: [Option<Rc<RadixNode<T>>>; RADIX_SIZE] =
                    std::array::from_fn(|_| None);
                children[((key >> s) & RADIX_MASK) as usize] = Some(rc);
                rc = Rc::new(RadixNode::Branch(children));
            }
            self.root = Some(rc);
            return None;
        }
        if needed_shift > self.shift {
            self.promote_to_shift(needed_shift);
        }
        let root = self.root.as_mut().unwrap();
        insert_node(root, key, self.shift, value)
    }

    /// Returns `&mut T` if `key` is present without cloning any node on miss.
    pub fn get_mut(&mut self, key: u32) -> Option<&mut T> {
        self.get(key)?;
        let mut node = Rc::make_mut(self.root.as_mut().unwrap());
        let mut shift = self.shift;
        loop {
            let idx = ((key >> shift) & RADIX_MASK) as usize;
            match node {
                RadixNode::Leaf(slots) => return slots[idx].as_mut(),
                RadixNode::Branch(children) => {
                    node = Rc::make_mut(children[idx].as_mut().unwrap());
                    shift -= RADIX_BITS;
                }
            }
        }
    }

    /// Removes `key` if present without cloning any node on miss.
    pub fn remove(&mut self, key: u32) -> Option<T> {
        self.get(key)?;
        let shift = self.shift;
        let removed = {
            let root = self.root.as_mut().unwrap();
            remove_node(root, key, shift)
        };
        self.canonicalize_root();
        removed
    }

    /// Merges `other` into `self` lazily.
    ///
    /// - `needs_merge(dst, src)` must return `true` iff merging `src` into `dst` changes `dst`.
    /// - `merge_in_place(dst, src)` applies the merge to `dst`.
    ///
    /// Returns `true` iff `self` changed. Allocates zero nodes when nothing changes.
    pub fn merge_with<N, M>(&mut self, other: &Self, needs_merge: N, mut merge_in_place: M) -> bool
    where
        N: Fn(&T, &T) -> bool,
        M: FnMut(&mut T, &T),
    {
        let Some(other_root) = &other.root else {
            return false;
        };
        let Some(self_root) = &self.root else {
            self.root = Some(Rc::clone(other_root));
            self.shift = other.shift;
            return true;
        };
        if self.shift == other.shift && Rc::ptr_eq(self_root, other_root) {
            return false;
        }

        if self.shift < other.shift {
            // `other` has at least one key strictly outside `self`'s current range
            // (canonical invariant guarantees `other` has a non-zero slot in `1..16`),
            // so `self` is guaranteed to grow.
            self.promote_to_shift(other.shift);
            let self_root = self.root.as_mut().unwrap();
            merge_node_in_place(self_root, other_root, &needs_merge, &mut merge_in_place)
        } else if self.shift == other.shift {
            let self_root = self.root.as_mut().unwrap();
            merge_node_in_place(self_root, other_root, &needs_merge, &mut merge_in_place)
        } else {
            // `self.shift > other.shift`: `other` maps entirely into slot-0 chain at `other.shift`.
            let self_shift = self.shift;
            let self_root = self.root.as_mut().unwrap();
            merge_shallower_in_place(
                self_root,
                self_shift,
                other_root,
                other.shift,
                &needs_merge,
                &mut merge_in_place,
            )
        }
    }

    /// Merges `other` into `self` lazily where `merge_fn(dst, src) -> bool` both
    /// mutates `dst` and reports whether `dst` changed. Best when `T::clone` is
    /// `O(1)` (such as `Rc<...>` or nested `CowRadixTree`s).
    pub fn merge_with_fn<F>(&mut self, other: &Self, mut merge_fn: F) -> bool
    where
        F: FnMut(&mut T, &T) -> bool,
    {
        let Some(other_root) = &other.root else {
            return false;
        };
        let Some(self_root) = &self.root else {
            self.root = Some(Rc::clone(other_root));
            self.shift = other.shift;
            return true;
        };
        if self.shift == other.shift && Rc::ptr_eq(self_root, other_root) {
            return false;
        }
        if self.shift < other.shift {
            self.promote_to_shift(other.shift);
            let self_root = self.root.as_mut().unwrap();
            merge_fn_node_in_place(self_root, other_root, &mut merge_fn)
        } else if self.shift == other.shift {
            let self_root = self.root.as_mut().unwrap();
            merge_fn_node_in_place(self_root, other_root, &mut merge_fn)
        } else {
            let self_shift = self.shift;
            let self_root = self.root.as_mut().unwrap();
            merge_fn_shallower_in_place(
                self_root,
                self_shift,
                other_root,
                other.shift,
                &mut merge_fn,
            )
        }
    }

    /// Retains only entries `(k, v)` where `other.get(k) == Some(v)`.
    /// Returns `true` if `self` changed.
    pub fn intersect_eq(&mut self, other: &Self) -> bool
    where
        T: PartialEq,
    {
        if self.root.is_none() {
            return false;
        }
        let Some(mut other_node) = other.root.as_ref() else {
            self.root = None;
            self.shift = 0;
            return true;
        };
        if self.shift == other.shift && Rc::ptr_eq(self.root.as_ref().unwrap(), other_node) {
            return false;
        }

        // If `other` is deeper than `self`, descend `other`'s slot-0 chain to match `self.shift`.
        let mut other_shift = other.shift;
        while other_shift > self.shift {
            match other_node.as_ref() {
                RadixNode::Branch(children) => match &children[0] {
                    Some(c0) => {
                        other_node = c0;
                        other_shift -= RADIX_BITS;
                    }
                    None => {
                        self.root = None;
                        self.shift = 0;
                        return true;
                    }
                },
                RadixNode::Leaf(_) => unreachable!(),
            }
        }

        // If `self` is deeper than `other`, everything outside slot-0 chain up to `other.shift`
        // cannot exist in `other`, so drop directly to `self`'s slot-0 child at `other.shift`.
        let mut changed = false;
        while self.shift > other_shift {
            changed = true;
            let next = match self.root.as_ref().unwrap().as_ref() {
                RadixNode::Branch(children) => children[0].clone(),
                RadixNode::Leaf(_) => unreachable!(),
            };
            self.root = next;
            if self.root.is_none() {
                self.shift = 0;
                return true;
            }
            self.shift -= RADIX_BITS;
        }

        let root = self.root.as_mut().unwrap();
        let (sub_changed, empty) = intersect_eq_node(root, other_node);
        changed |= sub_changed;
        if empty {
            self.root = None;
            self.shift = 0;
        } else if changed {
            self.canonicalize_root();
        }
        changed
    }
}

fn insert_node<T: Clone>(
    node_rc: &mut Rc<RadixNode<T>>,
    key: u32,
    shift: u32,
    value: T,
) -> Option<T> {
    let idx = ((key >> shift) & RADIX_MASK) as usize;
    match Rc::make_mut(node_rc) {
        RadixNode::Leaf(slots) => slots[idx].replace(value),
        RadixNode::Branch(children) => {
            if let Some(child) = &mut children[idx] {
                insert_node(child, key, shift - RADIX_BITS, value)
            } else {
                let mut leaf = RadixNode::empty_leaf();
                if let RadixNode::Leaf(slots) = &mut leaf {
                    slots[(key & RADIX_MASK) as usize] = Some(value);
                }
                let mut rc = Rc::new(leaf);
                let mut s = 0u32;
                let child_shift = shift - RADIX_BITS;
                while s < child_shift {
                    s += RADIX_BITS;
                    let mut branch_children: [Option<Rc<RadixNode<T>>>; RADIX_SIZE] =
                        std::array::from_fn(|_| None);
                    branch_children[((key >> s) & RADIX_MASK) as usize] = Some(rc);
                    rc = Rc::new(RadixNode::Branch(branch_children));
                }
                children[idx] = Some(rc);
                None
            }
        }
    }
}

fn remove_node<T: Clone>(node_rc: &mut Rc<RadixNode<T>>, key: u32, shift: u32) -> Option<T> {
    let idx = ((key >> shift) & RADIX_MASK) as usize;
    match Rc::make_mut(node_rc) {
        RadixNode::Leaf(slots) => slots[idx].take(),
        RadixNode::Branch(children) => {
            let child = children[idx].as_mut()?;
            let removed = remove_node(child, key, shift - RADIX_BITS);
            if child.is_empty() {
                children[idx] = None;
            }
            removed
        }
    }
}

fn merge_shallower_in_place<T: Clone, N, M>(
    a: &mut Rc<RadixNode<T>>,
    a_shift: u32,
    b: &Rc<RadixNode<T>>,
    b_shift: u32,
    needs_merge: &N,
    merge_in_place: &mut M,
) -> bool
where
    N: Fn(&T, &T) -> bool,
    M: FnMut(&mut T, &T),
{
    if a_shift == b_shift {
        return merge_node_in_place(a, b, needs_merge, merge_in_place);
    }
    if let Some(a_mut) = Rc::get_mut(a) {
        let RadixNode::Branch(children) = a_mut else {
            unreachable!();
        };
        if let Some(c0) = &mut children[0] {
            merge_shallower_in_place(
                c0,
                a_shift - RADIX_BITS,
                b,
                b_shift,
                needs_merge,
                merge_in_place,
            )
        } else {
            let mut rc = Rc::clone(b);
            let mut s = b_shift;
            let target = a_shift - RADIX_BITS;
            while s < target {
                let mut branch_children: [Option<Rc<RadixNode<T>>>; RADIX_SIZE] =
                    std::array::from_fn(|_| None);
                branch_children[0] = Some(rc);
                rc = Rc::new(RadixNode::Branch(branch_children));
                s += RADIX_BITS;
            }
            children[0] = Some(rc);
            true
        }
    } else if let Some(new_rc) =
        merge_shallower_cow(a, a_shift, b, b_shift, needs_merge, merge_in_place)
    {
        *a = new_rc;
        true
    } else {
        false
    }
}

fn merge_shallower_cow<T: Clone, N, M>(
    a: &Rc<RadixNode<T>>,
    a_shift: u32,
    b: &Rc<RadixNode<T>>,
    b_shift: u32,
    needs_merge: &N,
    merge_in_place: &mut M,
) -> Option<Rc<RadixNode<T>>>
where
    N: Fn(&T, &T) -> bool,
    M: FnMut(&mut T, &T),
{
    if a_shift == b_shift {
        return merge_node_cow(a, b, needs_merge, merge_in_place);
    }
    let RadixNode::Branch(children) = a.as_ref() else {
        unreachable!();
    };
    let new_c0 = if let Some(c0) = &children[0] {
        merge_shallower_cow(c0, a_shift - RADIX_BITS, b, b_shift, needs_merge, merge_in_place)?
    } else {
        let mut rc = Rc::clone(b);
        let mut s = b_shift;
        let target = a_shift - RADIX_BITS;
        while s < target {
            let mut branch_children: [Option<Rc<RadixNode<T>>>; RADIX_SIZE] =
                std::array::from_fn(|_| None);
            branch_children[0] = Some(rc);
            rc = Rc::new(RadixNode::Branch(branch_children));
            s += RADIX_BITS;
        }
        rc
    };
    let mut cloned = children.clone();
    cloned[0] = Some(new_c0);
    Some(Rc::new(RadixNode::Branch(cloned)))
}

fn merge_node_in_place<T: Clone, N, M>(
    a: &mut Rc<RadixNode<T>>,
    b: &Rc<RadixNode<T>>,
    needs_merge: &N,
    merge_in_place: &mut M,
) -> bool
where
    N: Fn(&T, &T) -> bool,
    M: FnMut(&mut T, &T),
{
    if Rc::ptr_eq(a, b) {
        return false;
    }
    if let Some(a_mut) = Rc::get_mut(a) {
        match (a_mut, b.as_ref()) {
            (RadixNode::Leaf(sa), RadixNode::Leaf(sb)) => {
                let mut changed = false;
                for i in 0..RADIX_SIZE {
                    if let Some(bv) = &sb[i] {
                        match &mut sa[i] {
                            Some(av) => {
                                if needs_merge(av, bv) {
                                    merge_in_place(av, bv);
                                    changed = true;
                                }
                            }
                            None => {
                                sa[i] = Some(bv.clone());
                                changed = true;
                            }
                        }
                    }
                }
                changed
            }
            (RadixNode::Branch(ca), RadixNode::Branch(cb)) => {
                let mut changed = false;
                for i in 0..RADIX_SIZE {
                    if let Some(bc) = &cb[i] {
                        match &mut ca[i] {
                            Some(ac) => {
                                if merge_node_in_place(ac, bc, needs_merge, merge_in_place) {
                                    changed = true;
                                }
                            }
                            None => {
                                ca[i] = Some(Rc::clone(bc));
                                changed = true;
                            }
                        }
                    }
                }
                changed
            }
            _ => unreachable!("mismatched CowRadixTree node depths"),
        }
    } else if let Some(new_rc) = merge_node_cow(a, b, needs_merge, merge_in_place) {
        *a = new_rc;
        true
    } else {
        false
    }
}

fn merge_node_cow<T: Clone, N, M>(
    a: &Rc<RadixNode<T>>,
    b: &Rc<RadixNode<T>>,
    needs_merge: &N,
    merge_in_place: &mut M,
) -> Option<Rc<RadixNode<T>>>
where
    N: Fn(&T, &T) -> bool,
    M: FnMut(&mut T, &T),
{
    if Rc::ptr_eq(a, b) {
        return None;
    }
    match (a.as_ref(), b.as_ref()) {
        (RadixNode::Leaf(sa), RadixNode::Leaf(sb)) => {
            let mut cloned: Option<[Option<T>; RADIX_SIZE]> = None;
            for i in 0..RADIX_SIZE {
                let Some(bv) = &sb[i] else { continue };
                match &sa[i] {
                    Some(av) => {
                        if needs_merge(av, bv) {
                            let slots = cloned.get_or_insert_with(|| sa.clone());
                            merge_in_place(slots[i].as_mut().unwrap(), bv);
                        }
                    }
                    None => {
                        let slots = cloned.get_or_insert_with(|| sa.clone());
                        slots[i] = Some(bv.clone());
                    }
                }
            }
            cloned.map(|slots| Rc::new(RadixNode::Leaf(slots)))
        }
        (RadixNode::Branch(ca), RadixNode::Branch(cb)) => {
            let mut cloned: Option<[Option<Rc<RadixNode<T>>>; RADIX_SIZE]> = None;
            for i in 0..RADIX_SIZE {
                let Some(bc) = &cb[i] else { continue };
                match &ca[i] {
                    Some(ac) => {
                        if let Some(merged) = merge_node_cow(ac, bc, needs_merge, merge_in_place) {
                            let children = cloned.get_or_insert_with(|| ca.clone());
                            children[i] = Some(merged);
                        }
                    }
                    None => {
                        let children = cloned.get_or_insert_with(|| ca.clone());
                        children[i] = Some(Rc::clone(bc));
                    }
                }
            }
            cloned.map(|children| Rc::new(RadixNode::Branch(children)))
        }
        _ => unreachable!("mismatched CowRadixTree node depths"),
    }
}

fn merge_fn_shallower_in_place<T: Clone, F: FnMut(&mut T, &T) -> bool>(
    a: &mut Rc<RadixNode<T>>,
    a_shift: u32,
    b: &Rc<RadixNode<T>>,
    b_shift: u32,
    merge_fn: &mut F,
) -> bool {
    if a_shift == b_shift {
        return merge_fn_node_in_place(a, b, merge_fn);
    }
    if let Some(a_mut) = Rc::get_mut(a) {
        let RadixNode::Branch(children) = a_mut else {
            unreachable!();
        };
        if let Some(c0) = &mut children[0] {
            merge_fn_shallower_in_place(c0, a_shift - RADIX_BITS, b, b_shift, merge_fn)
        } else {
            let mut rc = Rc::clone(b);
            let mut s = b_shift;
            let target = a_shift - RADIX_BITS;
            while s < target {
                let mut branch_children: [Option<Rc<RadixNode<T>>>; RADIX_SIZE] =
                    std::array::from_fn(|_| None);
                branch_children[0] = Some(rc);
                rc = Rc::new(RadixNode::Branch(branch_children));
                s += RADIX_BITS;
            }
            children[0] = Some(rc);
            true
        }
    } else if let Some(new_rc) = merge_fn_shallower_cow(a, a_shift, b, b_shift, merge_fn) {
        *a = new_rc;
        true
    } else {
        false
    }
}

fn merge_fn_shallower_cow<T: Clone, F: FnMut(&mut T, &T) -> bool>(
    a: &Rc<RadixNode<T>>,
    a_shift: u32,
    b: &Rc<RadixNode<T>>,
    b_shift: u32,
    merge_fn: &mut F,
) -> Option<Rc<RadixNode<T>>> {
    if a_shift == b_shift {
        return merge_fn_node_cow(a, b, merge_fn);
    }
    let RadixNode::Branch(children) = a.as_ref() else {
        unreachable!();
    };
    let new_c0 = if let Some(c0) = &children[0] {
        merge_fn_shallower_cow(c0, a_shift - RADIX_BITS, b, b_shift, merge_fn)?
    } else {
        let mut rc = Rc::clone(b);
        let mut s = b_shift;
        let target = a_shift - RADIX_BITS;
        while s < target {
            let mut branch_children: [Option<Rc<RadixNode<T>>>; RADIX_SIZE] =
                std::array::from_fn(|_| None);
            branch_children[0] = Some(rc);
            rc = Rc::new(RadixNode::Branch(branch_children));
            s += RADIX_BITS;
        }
        rc
    };
    let mut cloned = children.clone();
    cloned[0] = Some(new_c0);
    Some(Rc::new(RadixNode::Branch(cloned)))
}

fn merge_fn_node_in_place<T: Clone, F: FnMut(&mut T, &T) -> bool>(
    a: &mut Rc<RadixNode<T>>,
    b: &Rc<RadixNode<T>>,
    merge_fn: &mut F,
) -> bool {
    if Rc::ptr_eq(a, b) {
        return false;
    }
    if let Some(a_mut) = Rc::get_mut(a) {
        match (a_mut, b.as_ref()) {
            (RadixNode::Leaf(sa), RadixNode::Leaf(sb)) => {
                let mut changed = false;
                for i in 0..RADIX_SIZE {
                    if let Some(bv) = &sb[i] {
                        match &mut sa[i] {
                            Some(av) => {
                                if merge_fn(av, bv) {
                                    changed = true;
                                }
                            }
                            None => {
                                sa[i] = Some(bv.clone());
                                changed = true;
                            }
                        }
                    }
                }
                changed
            }
            (RadixNode::Branch(ca), RadixNode::Branch(cb)) => {
                let mut changed = false;
                for i in 0..RADIX_SIZE {
                    if let Some(bc) = &cb[i] {
                        match &mut ca[i] {
                            Some(ac) => {
                                if merge_fn_node_in_place(ac, bc, merge_fn) {
                                    changed = true;
                                }
                            }
                            None => {
                                ca[i] = Some(Rc::clone(bc));
                                changed = true;
                            }
                        }
                    }
                }
                changed
            }
            _ => unreachable!("mismatched CowRadixTree node depths"),
        }
    } else if let Some(new_rc) = merge_fn_node_cow(a, b, merge_fn) {
        *a = new_rc;
        true
    } else {
        false
    }
}

fn merge_fn_node_cow<T: Clone, F: FnMut(&mut T, &T) -> bool>(
    a: &Rc<RadixNode<T>>,
    b: &Rc<RadixNode<T>>,
    merge_fn: &mut F,
) -> Option<Rc<RadixNode<T>>> {
    if Rc::ptr_eq(a, b) {
        return None;
    }
    match (a.as_ref(), b.as_ref()) {
        (RadixNode::Leaf(sa), RadixNode::Leaf(sb)) => {
            let mut cloned: Option<[Option<T>; RADIX_SIZE]> = None;
            for i in 0..RADIX_SIZE {
                let Some(bv) = &sb[i] else { continue };
                match &sa[i] {
                    Some(av) => {
                        let mut candidate = av.clone();
                        if merge_fn(&mut candidate, bv) {
                            let slots = cloned.get_or_insert_with(|| sa.clone());
                            slots[i] = Some(candidate);
                        }
                    }
                    None => {
                        let slots = cloned.get_or_insert_with(|| sa.clone());
                        slots[i] = Some(bv.clone());
                    }
                }
            }
            cloned.map(|slots| Rc::new(RadixNode::Leaf(slots)))
        }
        (RadixNode::Branch(ca), RadixNode::Branch(cb)) => {
            let mut cloned: Option<[Option<Rc<RadixNode<T>>>; RADIX_SIZE]> = None;
            for i in 0..RADIX_SIZE {
                let Some(bc) = &cb[i] else { continue };
                match &ca[i] {
                    Some(ac) => {
                        if let Some(merged) = merge_fn_node_cow(ac, bc, merge_fn) {
                            let children = cloned.get_or_insert_with(|| ca.clone());
                            children[i] = Some(merged);
                        }
                    }
                    None => {
                        let children = cloned.get_or_insert_with(|| ca.clone());
                        children[i] = Some(Rc::clone(bc));
                    }
                }
            }
            cloned.map(|children| Rc::new(RadixNode::Branch(children)))
        }
        _ => unreachable!("mismatched CowRadixTree node depths"),
    }
}

fn intersect_eq_node<T: Clone + PartialEq>(
    a: &mut Rc<RadixNode<T>>,
    b: &Rc<RadixNode<T>>,
) -> (bool, bool) {
    if Rc::ptr_eq(a, b) {
        return (false, false);
    }
    if let Some(a_mut) = Rc::get_mut(a) {
        match (a_mut, b.as_ref()) {
            (RadixNode::Leaf(sa), RadixNode::Leaf(sb)) => {
                let mut changed = false;
                let mut any = false;
                for i in 0..RADIX_SIZE {
                    if let Some(av) = &sa[i] {
                        if sb[i].as_ref() == Some(av) {
                            any = true;
                        } else {
                            sa[i] = None;
                            changed = true;
                        }
                    }
                }
                (changed, !any)
            }
            (RadixNode::Branch(ca), RadixNode::Branch(cb)) => {
                let mut changed = false;
                let mut any = false;
                for i in 0..RADIX_SIZE {
                    if let Some(ac) = &mut ca[i] {
                        if let Some(bc) = &cb[i] {
                            let (sub_changed, sub_empty) = intersect_eq_node(ac, bc);
                            changed |= sub_changed;
                            if sub_empty {
                                ca[i] = None;
                                changed = true;
                            } else {
                                any = true;
                            }
                        } else {
                            ca[i] = None;
                            changed = true;
                        }
                    }
                }
                (changed, !any)
            }
            _ => unreachable!("mismatched CowRadixTree node depths"),
        }
    } else {
        match intersect_eq_node_cow(a, b) {
            IntersectCow::Unchanged => (false, false),
            IntersectCow::Empty => (true, true),
            IntersectCow::Replaced(new_rc) => {
                *a = new_rc;
                (true, false)
            }
        }
    }
}

enum IntersectCow<T> {
    Unchanged,
    Empty,
    Replaced(Rc<RadixNode<T>>),
}

fn intersect_eq_node_cow<T: Clone + PartialEq>(
    a: &Rc<RadixNode<T>>,
    b: &Rc<RadixNode<T>>,
) -> IntersectCow<T> {
    if Rc::ptr_eq(a, b) {
        return IntersectCow::Unchanged;
    }
    match (a.as_ref(), b.as_ref()) {
        (RadixNode::Leaf(sa), RadixNode::Leaf(sb)) => {
            let mut changed = false;
            let mut any = false;
            for i in 0..RADIX_SIZE {
                if let Some(av) = &sa[i] {
                    if sb[i].as_ref() == Some(av) {
                        any = true;
                    } else {
                        changed = true;
                    }
                }
            }
            if !changed {
                return IntersectCow::Unchanged;
            }
            if !any {
                return IntersectCow::Empty;
            }
            let slots = std::array::from_fn(|i| match (&sa[i], &sb[i]) {
                (Some(av), Some(bv)) if av == bv => Some(av.clone()),
                _ => None,
            });
            IntersectCow::Replaced(Rc::new(RadixNode::Leaf(slots)))
        }
        (RadixNode::Branch(ca), RadixNode::Branch(cb)) => {
            let mut cloned: Option<[Option<Rc<RadixNode<T>>>; RADIX_SIZE]> = None;
            let mut any = false;
            for i in 0..RADIX_SIZE {
                let Some(ac) = &ca[i] else { continue };
                let Some(bc) = &cb[i] else {
                    let children = cloned.get_or_insert_with(|| ca.clone());
                    children[i] = None;
                    continue;
                };
                match intersect_eq_node_cow(ac, bc) {
                    IntersectCow::Unchanged => {
                        any = true;
                    }
                    IntersectCow::Empty => {
                        let children = cloned.get_or_insert_with(|| ca.clone());
                        children[i] = None;
                    }
                    IntersectCow::Replaced(new_child) => {
                        any = true;
                        let children = cloned.get_or_insert_with(|| ca.clone());
                        children[i] = Some(new_child);
                    }
                }
            }
            match cloned {
                None => IntersectCow::Unchanged,
                Some(_) if !any => IntersectCow::Empty,
                Some(children) => IntersectCow::Replaced(Rc::new(RadixNode::Branch(children))),
            }
        }
        _ => unreachable!("mismatched CowRadixTree node depths"),
    }
}

fn for_each_node<T>(node: &RadixNode<T>, prefix: u32, shift: u32, f: &mut impl FnMut(u32, &T)) {
    match node {
        RadixNode::Leaf(slots) => {
            for (i, slot) in slots.iter().enumerate() {
                if let Some(v) = slot {
                    f(prefix | (i as u32), v);
                }
            }
        }
        RadixNode::Branch(children) => {
            let next_shift = shift - RADIX_BITS;
            for (i, child) in children.iter().enumerate() {
                if let Some(c) = child {
                    for_each_node(c, prefix | ((i as u32) << shift), next_shift, f);
                }
            }
        }
    }
}

type PreviousNode<'a, T> = (&'a Rc<RadixNode<T>>, u32);

// Straight-line blocks need only a borrowed slice of zero or one node.
// Keep both arms of a binary join inline as well.
fn with_previous_nodes<'a, T: 'a>(
    mut nodes: impl Iterator<Item = PreviousNode<'a, T>>,
    visit: impl FnOnce(&[PreviousNode<'a, T>]),
) {
    let Some(first) = nodes.next() else { return visit(&[]) };
    let mut nodes = nodes.filter(|(node, _)| !Rc::ptr_eq(node, first.0));
    let Some(second) = nodes.next() else { return visit(&[first]) };
    let mut nodes = nodes.filter(|(node, _)| !Rc::ptr_eq(node, second.0));
    let Some(third) = nodes.next() else { return visit(&[first, second]) };

    // At a wide join, many parents can share the same child. Carry it down
    // only once. These addresses are local to this prefix and all nodes are live.
    let mut previous = SmallVec::from_buf([first, second, third]);
    let mut seen = FxHashSet::default();
    seen.insert(Rc::as_ptr(third.0));
    previous.extend(nodes.filter(|(node, _)| seen.insert(Rc::as_ptr(node))));
    visit(&previous);
}

fn for_each_unshared_node<T>(
    node: &Rc<RadixNode<T>>,
    prefix: u32,
    shift: u32,
    previous: &[PreviousNode<'_, T>],
    f: &mut impl FnMut(u32, &T),
) {
    if previous.is_empty() {
        return for_each_node(node, prefix, shift, f);
    }
    if previous.iter().any(|(prev, _)| Rc::ptr_eq(node, prev)) {
        return;
    }
    let RadixNode::Branch(children) = node.as_ref() else {
        return for_each_node(node, prefix, shift, f);
    };
    let child_shift = shift - RADIX_BITS;
    for (i, child) in children.iter().enumerate() {
        let Some(child) = child else { continue };
        let candidates = previous.iter().filter_map(|&(prev, prev_shift)| {
            if prev_shift < shift {
                // A shorter root overlaps only the child at slot zero.
                (i == 0).then_some((prev, prev_shift))
            } else {
                let RadixNode::Branch(children) = prev.as_ref() else { unreachable!() };
                children[i].as_ref().map(|node| (node, child_shift))
            }
        });
        with_previous_nodes(candidates, |nodes| {
            for_each_unshared_node(child, prefix | ((i as u32) << shift), child_shift, nodes, f);
        });
    }
}

#[cfg(test)]
mod tests;
