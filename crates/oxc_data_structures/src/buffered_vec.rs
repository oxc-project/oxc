//! Vectors that defer allocation by buffering their first elements inline.

use std::{
    fmt,
    iter::FusedIterator,
    mem::{ManuallyDrop, MaybeUninit},
    ops::{Deref, DerefMut},
    ptr, slice,
};

/// Sentinel value for `BufferedVec::inline_len` indicating that elements have spilled into `vec`.
const SPILLED: usize = usize::MAX;

/// Backing storage for a [`BufferedVec`].
///
/// Implementations must preserve insertion order and follow [`Vec`] semantics for
/// reserving capacity, pushing, extending, truncating, popping, and slice access.
/// A backing that also implements [`IntoIterator`] with the same [`Self::Item`]
/// must yield its elements in insertion order.
pub trait BufferedVecBacking {
    /// Element type stored in the backing vector.
    type Item;

    /// Number of elements in the backing vector.
    fn len(&self) -> usize;

    /// Whether the backing vector contains no elements.
    #[inline]
    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Number of elements the backing vector can hold without growing.
    fn capacity(&self) -> usize;

    /// View the backing vector's elements as a slice.
    fn as_slice(&self) -> &[Self::Item];

    /// View the backing vector's elements as a mutable slice.
    fn as_mut_slice(&mut self) -> &mut [Self::Item];

    /// Reserve capacity for at least `additional` more elements.
    fn reserve(&mut self, additional: usize);

    /// Reserve capacity without deliberately overallocating.
    fn reserve_exact(&mut self, additional: usize);

    /// Append an element.
    fn push(&mut self, value: Self::Item);

    /// Append all elements from an iterator.
    fn extend(&mut self, iter: impl IntoIterator<Item = Self::Item>);

    /// Keep the first `len` elements, dropping the rest.
    fn truncate(&mut self, len: usize);

    /// Remove and return the last element.
    fn pop(&mut self) -> Option<Self::Item>;
}

/// Buffer the first `N` elements inline before using a backing vector.
///
/// Lists that fit inline need no backing allocation until they are converted
/// with [`Self::into_vec`], unless capacity is explicitly reserved. Longer lists
/// spill into the backing vector with capacity for at least `2 * N` elements.
///
/// Consuming iteration is available when `V` implements [`IntoIterator`] with the
/// same item type as [`BufferedVecBacking::Item`]. It avoids allocation for inline
/// lists. With a borrowed backing such as `&mut Vec<T>`, use `iter()` to borrow
/// the elements or [`Self::into_vec`] to return the backing reference with the
/// elements in it.
///
/// Dropping the buffer drops its elements. For borrowed backings, this clears
/// the backing vector and preserves its capacity for reuse. References held by
/// the buffer must remain valid through destruction. The destructor also makes
/// `BufferedVec` ineligible for Oxc arena allocation, even with an arena vector
/// as its backing.
pub struct BufferedVec<V: BufferedVecBacking, const N: usize = 4> {
    buffer: [MaybeUninit<V::Item>; N],
    /// Number of initialized elements in `buffer`, or [`SPILLED`] once spilled into `vec`.
    inline_len: usize,
    vec: V,
}

impl<V: BufferedVecBacking, const N: usize> BufferedVec<V, N> {
    /// Create a buffer with an empty backing vector.
    ///
    /// # Panics
    /// Panics if `vec` is not empty.
    #[inline]
    pub fn new(vec: V) -> Self {
        const { assert!(N < SPILLED, "BufferedVec inline capacity must be less than usize::MAX") };
        assert!(vec.is_empty(), "BufferedVec requires an empty backing vector");
        Self { buffer: [const { MaybeUninit::uninit() }; N], inline_len: 0, vec }
    }

    #[inline]
    fn is_spilled(&self) -> bool {
        self.inline_len > N
    }

    /// Number of elements.
    #[inline]
    pub fn len(&self) -> usize {
        if self.is_spilled() { self.vec.len() } else { self.inline_len }
    }

    /// Whether there are no elements.
    #[inline]
    pub fn is_empty(&self) -> bool {
        if self.is_spilled() { self.vec.is_empty() } else { self.inline_len == 0 }
    }

    /// View the buffered elements as a slice.
    #[inline]
    pub fn as_slice(&self) -> &[V::Item] {
        if self.is_spilled() {
            self.vec.as_slice()
        } else {
            // SAFETY: `!self.is_spilled()` guarantees `self.inline_len <= N` and
            // `self.buffer[..self.inline_len]` are initialized.
            unsafe {
                slice::from_raw_parts(self.buffer.as_ptr().cast::<V::Item>(), self.inline_len)
            }
        }
    }

    /// View the buffered elements as a mutable slice.
    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [V::Item] {
        if self.is_spilled() {
            self.vec.as_mut_slice()
        } else {
            // SAFETY: `!self.is_spilled()` guarantees `self.inline_len <= N` and
            // `self.buffer[..self.inline_len]` are initialized.
            unsafe {
                slice::from_raw_parts_mut(
                    self.buffer.as_mut_ptr().cast::<V::Item>(),
                    self.inline_len,
                )
            }
        }
    }

    /// Reserve space for a batch of additional elements, keeping batches that
    /// fit in the inline buffer allocation-free.
    ///
    /// Larger batches round the required length up to a power of two and reserve
    /// at least the first spill's capacity, so appending the batch does not
    /// repeatedly grow the vector.
    ///
    /// # Panics
    /// Panics if the required capacity overflows `usize` or exceeds the backing
    /// vector's allocation limit.
    #[inline]
    pub fn reserve(&mut self, additional: usize) {
        let len = self.len();
        let required = len.checked_add(additional).expect("capacity overflow");
        if required > N {
            let capacity = self.vec.capacity();
            let spill_capacity = N.checked_mul(2).expect("capacity overflow");
            // A preallocated vector may fit the batch but not the first spill.
            if required > capacity || (!self.is_spilled() && spill_capacity > capacity) {
                let target_capacity = required
                    .checked_next_power_of_two()
                    .expect("capacity overflow")
                    .max(spill_capacity);
                let vec_len = if self.is_spilled() { len } else { 0 };
                self.vec.reserve(target_capacity - vec_len);
            }
        }
    }

    /// Append an element, spilling into the backing vector when the buffer fills.
    #[inline]
    pub fn push(&mut self, value: V::Item) {
        if self.inline_len < N {
            self.buffer[self.inline_len].write(value);
            self.inline_len += 1;
        } else {
            if self.inline_len == N {
                self.spill();
            }
            self.vec.push(value);
        }
    }

    #[cold]
    #[inline(never)]
    fn spill(&mut self) {
        let spill_capacity = N.checked_mul(2).expect("capacity overflow");
        self.vec.reserve(spill_capacity);
        self.move_inline_to_vec();
    }

    /// Move all initialized inline elements into `self.vec` and mark as spilled.
    #[inline]
    fn move_inline_to_vec(&mut self) {
        debug_assert!(!self.is_spilled());
        let len = self.inline_len;
        self.inline_len = SPILLED;
        self.vec.extend(DrainInline { remaining: &mut self.buffer[..len] });
    }

    /// Remove and return the last element, or `None` if empty.
    #[inline]
    pub fn pop(&mut self) -> Option<V::Item> {
        if self.is_spilled() {
            self.vec.pop()
        } else if self.inline_len > 0 {
            self.inline_len -= 1;
            // SAFETY: `self.buffer[self.inline_len]` was initialized before `self.inline_len` was
            // incremented, and decrementing `self.inline_len` transfers ownership to the caller.
            Some(unsafe { self.buffer[self.inline_len].assume_init_read() })
        } else {
            None
        }
    }

    /// Keep the first `len` elements, dropping the rest.
    ///
    /// Does nothing if there are at most `len` elements.
    #[inline]
    pub fn truncate(&mut self, len: usize) {
        if self.is_spilled() {
            self.vec.truncate(len);
        } else if len < self.inline_len {
            let old_len = self.inline_len;
            self.inline_len = len;
            // SAFETY: `self.buffer[len..old_len]` are initialized and no longer tracked by
            // `self.inline_len`, so dropping them cannot double-drop even on unwind.
            unsafe {
                ptr::drop_in_place(ptr::slice_from_raw_parts_mut(
                    self.buffer.as_mut_ptr().add(len).cast::<V::Item>(),
                    old_len - len,
                ));
            }
        }
    }

    /// Remove all elements.
    #[inline]
    pub fn clear(&mut self) {
        self.truncate(0);
    }

    /// Move all elements into the backing vector, reserving only the final length
    /// if the list still fits in the inline buffer.
    #[inline]
    pub fn into_vec(mut self) -> V {
        if !self.is_spilled() && self.inline_len > 0 {
            self.vec.reserve_exact(self.inline_len);
            self.move_inline_to_vec();
        }
        let this = ManuallyDrop::new(self);
        // SAFETY: `this.buffer` has no initialized elements left (either spilled or
        // `inline_len == 0`), and `this` is wrapped in `ManuallyDrop` so `this.vec` is moved out
        // once without running `BufferedVec::drop`.
        unsafe { ptr::read(&raw const this.vec) }
    }
}

impl<V: BufferedVecBacking, const N: usize> Deref for BufferedVec<V, N> {
    type Target = [V::Item];

    #[inline]
    fn deref(&self) -> &[V::Item] {
        self.as_slice()
    }
}

impl<V: BufferedVecBacking, const N: usize> DerefMut for BufferedVec<V, N> {
    #[inline]
    fn deref_mut(&mut self) -> &mut [V::Item] {
        self.as_mut_slice()
    }
}

impl<V: BufferedVecBacking, const N: usize> Drop for BufferedVec<V, N> {
    #[inline]
    fn drop(&mut self) {
        if self.is_spilled() {
            self.vec.truncate(0);
        } else if self.inline_len > 0 {
            let len = self.inline_len;
            self.inline_len = 0;
            // SAFETY: `self.buffer[..len]` are initialized and will not be accessed again.
            unsafe {
                ptr::drop_in_place(ptr::slice_from_raw_parts_mut(
                    self.buffer.as_mut_ptr().cast::<V::Item>(),
                    len,
                ));
            }
        }
    }
}

/// Drains initialized elements from an inline buffer, dropping any unconsumed remainder on drop.
struct DrainInline<'a, T> {
    remaining: &'a mut [MaybeUninit<T>],
}

impl<T> Iterator for DrainInline<'_, T> {
    type Item = T;

    #[inline]
    fn next(&mut self) -> Option<T> {
        let slot = self.remaining.split_off_first_mut()?;
        // SAFETY: The slice contains only initialized elements, and this slot was removed from it.
        Some(unsafe { slot.assume_init_read() })
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.remaining.len();
        (remaining, Some(remaining))
    }
}

impl<T> ExactSizeIterator for DrainInline<'_, T> {}

impl<T> Drop for DrainInline<'_, T> {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: `remaining` contains exactly the initialized elements that were not yielded.
        unsafe { ptr::drop_in_place(self.remaining.assume_init_mut()) };
    }
}

/// Owning iterator over the elements of a [`BufferedVec`].
pub struct IntoIter<
    V: BufferedVecBacking + IntoIterator<Item = <V as BufferedVecBacking>::Item>,
    const N: usize,
> {
    state: IntoIterState<V, N>,
}

enum IntoIterState<
    V: BufferedVecBacking + IntoIterator<Item = <V as BufferedVecBacking>::Item>,
    const N: usize,
> {
    Inline { buffer: [MaybeUninit<<V as BufferedVecBacking>::Item>; N], index: usize, len: usize },
    Spilled(V::IntoIter),
}

impl<V, const N: usize> Clone for IntoIter<V, N>
where
    V: BufferedVecBacking<Item: Clone> + IntoIterator<Item = <V as BufferedVecBacking>::Item>,
    V::IntoIter: Clone,
{
    fn clone(&self) -> Self {
        let state = match &self.state {
            IntoIterState::Inline { buffer, index, len } => {
                // SAFETY: `index..len` holds the initialized elements still owned by the iterator.
                let remaining = unsafe { buffer[*index..*len].assume_init_ref() };
                let mut buffer = [const { MaybeUninit::uninit() }; N];
                buffer[..remaining.len()].write_clone_of_slice(remaining);
                IntoIterState::Inline { buffer, index: 0, len: remaining.len() }
            }
            IntoIterState::Spilled(iter) => IntoIterState::Spilled(iter.clone()),
        };
        Self { state }
    }
}

impl<V, const N: usize> fmt::Debug for IntoIter<V, N>
where
    V: BufferedVecBacking<Item: fmt::Debug> + IntoIterator<Item = <V as BufferedVecBacking>::Item>,
    V::IntoIter: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.state {
            IntoIterState::Inline { buffer, index, len } => {
                // SAFETY: `index..len` holds the initialized elements still owned by the iterator.
                let remaining = unsafe { buffer[*index..*len].assume_init_ref() };
                f.debug_tuple("IntoIter").field(&remaining).finish()
            }
            IntoIterState::Spilled(iter) => iter.fmt(f),
        }
    }
}

impl<V, const N: usize> Iterator for IntoIter<V, N>
where
    V: BufferedVecBacking + IntoIterator<Item = <V as BufferedVecBacking>::Item>,
{
    type Item = <V as BufferedVecBacking>::Item;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        match &mut self.state {
            IntoIterState::Inline { buffer, index, len } => {
                if *index < *len {
                    let current = *index;
                    *index += 1;
                    // SAFETY: `current` was in the initialized range before `index` advanced.
                    Some(unsafe { buffer[current].assume_init_read() })
                } else {
                    None
                }
            }
            IntoIterState::Spilled(iter) => iter.next(),
        }
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        match &self.state {
            IntoIterState::Inline { index, len, .. } => {
                let remaining = len - index;
                (remaining, Some(remaining))
            }
            IntoIterState::Spilled(iter) => iter.size_hint(),
        }
    }
}

impl<V, const N: usize> DoubleEndedIterator for IntoIter<V, N>
where
    V: BufferedVecBacking + IntoIterator<Item = <V as BufferedVecBacking>::Item>,
    V::IntoIter: DoubleEndedIterator,
{
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        match &mut self.state {
            IntoIterState::Inline { buffer, index, len } => {
                if *index < *len {
                    *len -= 1;
                    // SAFETY: `buffer[*len]` was within the initialized `index..old_len` range.
                    Some(unsafe { buffer[*len].assume_init_read() })
                } else {
                    None
                }
            }
            IntoIterState::Spilled(iter) => iter.next_back(),
        }
    }
}

impl<V, const N: usize> ExactSizeIterator for IntoIter<V, N>
where
    V: BufferedVecBacking + IntoIterator<Item = <V as BufferedVecBacking>::Item>,
    V::IntoIter: ExactSizeIterator,
{
}

impl<V, const N: usize> FusedIterator for IntoIter<V, N>
where
    V: BufferedVecBacking + IntoIterator<Item = <V as BufferedVecBacking>::Item>,
    V::IntoIter: FusedIterator,
{
}

impl<V, const N: usize> Drop for IntoIter<V, N>
where
    V: BufferedVecBacking + IntoIterator<Item = <V as BufferedVecBacking>::Item>,
{
    #[inline]
    fn drop(&mut self) {
        if let IntoIterState::Inline { buffer, index, len } = &mut self.state
            && *index < *len
        {
            let start = *index;
            let remaining = *len - start;
            *index = *len;
            // SAFETY: `buffer[start..start + remaining]` are initialized and unconsumed.
            unsafe {
                ptr::drop_in_place(ptr::slice_from_raw_parts_mut(
                    buffer.as_mut_ptr().add(start).cast::<<V as BufferedVecBacking>::Item>(),
                    remaining,
                ));
            }
        }
    }
}

impl<V, const N: usize> IntoIterator for BufferedVec<V, N>
where
    V: BufferedVecBacking + IntoIterator<Item = <V as BufferedVecBacking>::Item>,
{
    type Item = <V as BufferedVecBacking>::Item;
    type IntoIter = IntoIter<V, N>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        let this = ManuallyDrop::new(self);
        if this.is_spilled() {
            // SAFETY: `this` is spilled, so `this.buffer` has no initialized elements, and `this`
            // is wrapped in `ManuallyDrop` so `this.vec` is moved out once.
            let vec = unsafe { ptr::read(&raw const this.vec) };
            IntoIter { state: IntoIterState::Spilled(vec.into_iter()) }
        } else {
            let len = this.inline_len;
            // SAFETY: `this` is wrapped in `ManuallyDrop`, so `this.buffer` is moved out once.
            let buffer = unsafe { ptr::read(&raw const this.buffer) };
            // SAFETY: `this` is wrapped in `ManuallyDrop`, so `this.vec` is moved out once.
            let vec = unsafe { ptr::read(&raw const this.vec) };
            let iter = IntoIter { state: IntoIterState::Inline { buffer, index: 0, len } };
            drop(vec);
            iter
        }
    }
}

impl<T> BufferedVecBacking for Vec<T> {
    type Item = T;

    #[inline]
    fn len(&self) -> usize {
        self.len()
    }

    #[inline]
    fn is_empty(&self) -> bool {
        self.is_empty()
    }

    #[inline]
    fn capacity(&self) -> usize {
        self.capacity()
    }

    #[inline]
    fn as_slice(&self) -> &[T] {
        self.as_slice()
    }

    #[inline]
    fn as_mut_slice(&mut self) -> &mut [T] {
        self.as_mut_slice()
    }

    #[inline]
    fn reserve(&mut self, additional: usize) {
        self.reserve(additional);
    }

    #[inline]
    fn reserve_exact(&mut self, additional: usize) {
        self.reserve_exact(additional);
    }

    #[inline]
    fn push(&mut self, value: T) {
        self.push(value);
    }

    #[inline]
    fn extend(&mut self, iter: impl IntoIterator<Item = T>) {
        Extend::extend(self, iter);
    }

    #[inline]
    fn truncate(&mut self, len: usize) {
        self.truncate(len);
    }

    #[inline]
    fn pop(&mut self) -> Option<T> {
        self.pop()
    }
}

impl<V: BufferedVecBacking> BufferedVecBacking for &mut V {
    type Item = V::Item;

    #[inline]
    fn len(&self) -> usize {
        (**self).len()
    }

    #[inline]
    fn is_empty(&self) -> bool {
        (**self).is_empty()
    }

    #[inline]
    fn capacity(&self) -> usize {
        (**self).capacity()
    }

    #[inline]
    fn as_slice(&self) -> &[V::Item] {
        (**self).as_slice()
    }

    #[inline]
    fn as_mut_slice(&mut self) -> &mut [V::Item] {
        (**self).as_mut_slice()
    }

    #[inline]
    fn reserve(&mut self, additional: usize) {
        (**self).reserve(additional);
    }

    #[inline]
    fn reserve_exact(&mut self, additional: usize) {
        (**self).reserve_exact(additional);
    }

    #[inline]
    fn push(&mut self, value: V::Item) {
        (**self).push(value);
    }

    #[inline]
    fn extend(&mut self, iter: impl IntoIterator<Item = V::Item>) {
        (**self).extend(iter);
    }

    #[inline]
    fn truncate(&mut self, len: usize) {
        (**self).truncate(len);
    }

    #[inline]
    fn pop(&mut self) -> Option<V::Item> {
        (**self).pop()
    }
}

#[cfg(test)]
mod test {
    use std::{cell::Cell, rc::Rc};

    use super::BufferedVec;

    fn push_all(vec: &mut BufferedVec<Vec<u32>, 4>, values: impl IntoIterator<Item = u32>) {
        for value in values {
            vec.push(value);
        }
    }

    struct DropCounter(Rc<Cell<usize>>);

    impl Drop for DropCounter {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }

    #[test]
    fn truncate_inline() {
        let mut vec = BufferedVec::<Vec<u32>, 4>::new(Vec::new());
        push_all(&mut vec, 0..3);
        vec.truncate(3);
        assert_eq!(vec.len(), 3);
        vec.truncate(1);
        assert_eq!(vec.len(), 1);
        assert_eq!(vec.as_slice(), &[0]);
        vec.push(9);
        assert_eq!(vec.into_vec(), [0, 9]);
    }

    #[test]
    fn truncate_spilled() {
        let mut vec = BufferedVec::<Vec<u32>, 4>::new(Vec::new());
        push_all(&mut vec, 0..6);
        vec.truncate(5);
        assert_eq!(vec.len(), 5);
        vec.truncate(3);
        assert_eq!(vec.len(), 3);
        assert_eq!(vec.as_slice(), &[0, 1, 2]);
        push_all(&mut vec, 6..9);
        assert_eq!(vec.into_vec(), [0, 1, 2, 6, 7, 8]);
    }

    #[test]
    fn pop_and_slice_inline_and_spilled() {
        let mut vec = BufferedVec::<Vec<u32>, 4>::new(Vec::new());
        assert_eq!(vec.pop(), None);
        assert_eq!(vec.as_slice(), &[]);

        push_all(&mut vec, 1..=3);
        vec[1] = 20;
        assert_eq!(vec.as_slice(), &[1, 20, 3]);
        assert_eq!(vec.pop(), Some(3));
        assert_eq!(vec.pop(), Some(20));
        assert_eq!(vec.as_slice(), &[1]);

        push_all(&mut vec, 2..=6);
        assert_eq!(vec.as_slice(), &[1, 2, 3, 4, 5, 6]);
        assert_eq!(vec.pop(), Some(6));
        assert_eq!(vec.pop(), Some(5));
        assert_eq!(vec.pop(), Some(4));
        assert_eq!(vec.as_slice(), &[1, 2, 3]);
        vec.clear();
        assert!(vec.is_empty());
        assert_eq!(vec.pop(), None);
    }

    #[test]
    fn borrowed_backing_reuses_capacity_and_clears_on_drop() {
        let mut backing = Vec::new();

        {
            let mut buf = BufferedVec::<&mut Vec<u32>, 4>::new(&mut backing);
            buf.push(1);
            buf.push(2);
            assert_eq!(buf.as_slice(), &[1, 2]);
        }
        assert_eq!(backing, []);
        assert_eq!(backing.capacity(), 0);

        {
            let mut buf = BufferedVec::<&mut Vec<u32>, 4>::new(&mut backing);
            for i in 0..6 {
                buf.push(i);
            }
            assert_eq!(buf.as_slice(), &[0, 1, 2, 3, 4, 5]);
        }
        assert_eq!(backing, []);
        let cap = backing.capacity();
        assert!(cap >= 8);

        {
            let mut buf = BufferedVec::<&mut Vec<u32>, 4>::new(&mut backing);
            for i in 10..16 {
                buf.push(i);
            }
            assert_eq!(buf.into_vec(), &[10, 11, 12, 13, 14, 15]);
        }
        assert_eq!(backing, [10, 11, 12, 13, 14, 15]);
        assert_eq!(backing.capacity(), cap);
    }

    #[test]
    fn drops_elements_once_across_operations() {
        let drops = Rc::new(Cell::new(0));

        // Drop while inline.
        {
            let mut buf = BufferedVec::<Vec<DropCounter>, 4>::new(Vec::new());
            for _ in 0..3 {
                buf.push(DropCounter(Rc::clone(&drops)));
            }
            buf.truncate(2);
            assert_eq!(drops.get(), 1);
            let popped = buf.pop().unwrap();
            assert_eq!(drops.get(), 1);
            drop(popped);
            assert_eq!(drops.get(), 2);
        }
        assert_eq!(drops.get(), 3);

        // Spill and drop via borrowed backing.
        let mut backing = Vec::new();
        {
            let mut buf = BufferedVec::<&mut Vec<DropCounter>, 2>::new(&mut backing);
            for _ in 0..5 {
                buf.push(DropCounter(Rc::clone(&drops)));
            }
        }
        assert_eq!(drops.get(), 8);
        assert!(backing.is_empty());

        // Partial consumption of IntoIter while inline.
        {
            let mut buf = BufferedVec::<Vec<DropCounter>, 4>::new(Vec::new());
            for _ in 0..4 {
                buf.push(DropCounter(Rc::clone(&drops)));
            }
            let mut iter = buf.into_iter();
            assert_eq!(iter.len(), 4);
            let _ = iter.next();
            let _ = iter.next_back();
            assert_eq!(iter.len(), 2);
            assert_eq!(drops.get(), 10);
        }
        assert_eq!(drops.get(), 12);
    }

    #[test]
    fn into_iter_inline_and_spilled() {
        let mut inline = BufferedVec::<Vec<u32>, 4>::new(Vec::new());
        push_all(&mut inline, 1..=3);
        assert_eq!(inline.into_iter().rev().collect::<Vec<_>>(), [3, 2, 1]);

        let mut spilled = BufferedVec::<Vec<u32>, 4>::new(Vec::new());
        push_all(&mut spilled, 1..=6);
        assert_eq!(spilled.into_iter().collect::<Vec<_>>(), [1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn into_iter_clone_and_debug_show_remaining_elements() {
        let items = ["first", "second", "third", "fourth", "fifth", "last"].map(String::from);
        for len in [3, items.len()] {
            let mut buf = BufferedVec::<Vec<String>, 4>::new(Vec::new());
            for item in &items[..len] {
                buf.push(item.clone());
            }

            let mut iter = buf.into_iter();
            assert_eq!(iter.next().as_ref(), Some(&items[0]));
            assert_eq!(iter.next_back().as_ref(), Some(&items[len - 1]));

            let expected = &items[1..len - 1];
            assert_eq!(format!("{iter:?}"), format!("IntoIter({expected:?})"));
            assert_eq!(iter.clone().collect::<Vec<_>>(), expected);
            assert_eq!(iter.collect::<Vec<_>>(), expected);
        }
    }

    #[test]
    fn zero_capacity_and_zst() {
        let mut zero = BufferedVec::<Vec<u32>, 0>::new(Vec::new());
        assert!(zero.is_empty());
        assert_eq!(zero.as_slice(), &[]);
        zero.push(1);
        zero.push(2);
        assert_eq!(zero.as_slice(), &[1, 2]);
        assert_eq!(zero.pop(), Some(2));
        assert_eq!(zero.into_vec(), [1]);

        let mut zst = BufferedVec::<Vec<()>, 2>::new(Vec::new());
        zst.push(());
        zst.push(());
        assert_eq!(zst.as_slice().len(), 2);
        zst.push(());
        assert_eq!(zst.len(), 3);
        assert_eq!(zst.into_vec().len(), 3);
    }
}
