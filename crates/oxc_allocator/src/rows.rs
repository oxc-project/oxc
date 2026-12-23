//! Fixed-stride pages for indexed arena children.
//!
//! Pages never move. After a page fills only the allocator's append cursor
//! changes. Existing handles still resolve against the original page, even
//! when a transform grows the arena or moves a handle to another parent.

use std::{alloc::Layout, cell::Cell, ptr::NonNull};

use crate::Allocator;

const CLASSES: usize = 32;

#[derive(Clone, Copy)]
struct Page {
    base: NonNull<u8>,
    next: u32,
    end: u32,
}

// Only the allocator can append. A page cursor gives no access to initialized
// elements. Moving the allocator transfers ownership of the backing chunks.
// SAFETY: the pointer only addresses the allocator's own uninitialized storage.
unsafe impl Send for Page {}

#[derive(Default)]
pub(crate) struct Rows {
    pages: [Cell<Option<Page>>; CLASSES],
}

impl Rows {
    pub(crate) fn clear(&self) {
        for page in &self.pages {
            page.set(None);
        }
    }

    #[inline]
    pub(crate) fn insert<T>(&self, allocator: &Allocator, value: T) -> (NonNull<T>, u32) {
        let stride = size_of::<T>();
        // Eight-byte classes cover the common AST layouts. Values whose
        // alignment cannot be served by this class get a single-row page.
        if stride == 0 || stride > CLASSES * 8 || !stride.is_multiple_of(8) || align_of::<T>() > 8 {
            return (NonNull::from(allocator.alloc(value)), 0);
        }
        let cursor = &self.pages[stride / 8 - 1];
        let mut page = match cursor.get() {
            Some(page) if page.next < page.end => page,
            previous => Self::grow(allocator, stride, previous),
        };
        let offset = page.next;
        page.next += u32::try_from(stride).unwrap();
        cursor.set(Some(page));
        // SAFETY: the page is aligned to 8, every stride is a multiple of
        // 8, and next advances by exactly one stride within this allocation.
        // No earlier handle can reach this uninitialized slot.
        unsafe { page.base.add(offset as usize).cast::<T>().write(value) };
        (page.base.cast(), offset)
    }

    #[cold]
    fn grow(allocator: &Allocator, stride: usize, previous: Option<Page>) -> Page {
        // Avoid reserving a full page for a rarely encountered layout.
        let count = previous.map_or(2, |page| (page.end as usize / stride * 2).min(64));
        let bytes = count * stride;
        let base = allocator.alloc_layout(Layout::from_size_align(bytes, 8).unwrap());
        Page { base, next: 0, end: u32::try_from(bytes).unwrap() }
    }
}
