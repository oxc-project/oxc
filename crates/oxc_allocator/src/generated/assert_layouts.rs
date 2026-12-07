// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/generators/assert_layouts.rs`.

#![allow(unused_imports)]

use std::mem::{align_of, offset_of, size_of};

use crate::{fixed_size::*, *};

#[cfg(target_pointer_width = "64")]
const _: () = {
    // Padding: 1 bytes
    assert!(size_of::<RawTransferMetadata>() == 16);
    assert!(align_of::<RawTransferMetadata>() == 4);
    assert!(offset_of!(RawTransferMetadata, data_offset) == 0);
    assert!(offset_of!(RawTransferMetadata, tokens_offset) == 4);
    assert!(offset_of!(RawTransferMetadata, tokens_len) == 8);
    assert!(offset_of!(RawTransferMetadata, is_ts) == 12);
    assert!(offset_of!(RawTransferMetadata, is_jsx) == 13);
    assert!(offset_of!(RawTransferMetadata, has_bom) == 14);

    // Padding: 3 bytes
    assert!(size_of::<FixedSizeAllocatorMetadata>() == 8);
    assert!(align_of::<FixedSizeAllocatorMetadata>() == 4);
    assert!(offset_of!(FixedSizeAllocatorMetadata, id) == 0);
    assert!(offset_of!(FixedSizeAllocatorMetadata, is_double_owned) == 4);
};

#[cfg(target_pointer_width = "32")]
const _: () = if cfg!(target_family = "wasm") || align_of::<u64>() == 8 {
    // Padding: 1 bytes
    assert!(size_of::<RawTransferMetadata>() == 16);
    assert!(align_of::<RawTransferMetadata>() == 4);
    assert!(offset_of!(RawTransferMetadata, data_offset) == 0);
    assert!(offset_of!(RawTransferMetadata, tokens_offset) == 4);
    assert!(offset_of!(RawTransferMetadata, tokens_len) == 8);
    assert!(offset_of!(RawTransferMetadata, is_ts) == 12);
    assert!(offset_of!(RawTransferMetadata, is_jsx) == 13);
    assert!(offset_of!(RawTransferMetadata, has_bom) == 14);

    // Padding: 3 bytes
    assert!(size_of::<FixedSizeAllocatorMetadata>() == 8);
    assert!(align_of::<FixedSizeAllocatorMetadata>() == 4);
    assert!(offset_of!(FixedSizeAllocatorMetadata, id) == 0);
    assert!(offset_of!(FixedSizeAllocatorMetadata, is_double_owned) == 4);
};

#[cfg(not(any(target_pointer_width = "64", target_pointer_width = "32")))]
const _: () = panic!("Platforms with pointer width other than 64 or 32 bit are not supported");
