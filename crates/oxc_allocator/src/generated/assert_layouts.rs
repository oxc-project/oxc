// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/generators/assert_layouts.rs`.

#![allow(unused_imports)]

use std::mem::{align_of, offset_of, size_of};

use crate::{fixed_size::*, *};

#[cfg(target_pointer_width = "64")]
const _: () = {
    // Padding: 0 bytes
    assert!(size_of::<RawTransferMetadata>() == 48);
    assert!(align_of::<RawTransferMetadata>() == 4);
    assert!(offset_of!(RawTransferMetadata, data_offset) == 0);
    assert!(offset_of!(RawTransferMetadata, tokens_offset) == 4);
    assert!(offset_of!(RawTransferMetadata, tokens_len) == 8);
    assert!(offset_of!(RawTransferMetadata, first_non_ascii_offset) == 12);
    assert!(offset_of!(RawTransferMetadata, last_non_ascii_char_end_offset) == 16);
    assert!(offset_of!(RawTransferMetadata, node_mask_0) == 20);
    assert!(offset_of!(RawTransferMetadata, node_mask_1) == 24);
    assert!(offset_of!(RawTransferMetadata, node_mask_2) == 28);
    assert!(offset_of!(RawTransferMetadata, node_mask_3) == 32);
    assert!(offset_of!(RawTransferMetadata, node_mask_4) == 36);
    assert!(offset_of!(RawTransferMetadata, node_mask_5) == 40);
    assert!(offset_of!(RawTransferMetadata, is_ts) == 44);
    assert!(offset_of!(RawTransferMetadata, is_jsx) == 45);
    assert!(offset_of!(RawTransferMetadata, has_bom) == 46);
    assert!(offset_of!(RawTransferMetadata, has_node_mask) == 47);
};

#[cfg(target_pointer_width = "32")]
const _: () = if cfg!(target_family = "wasm") || align_of::<u64>() == 8 {
    // Padding: 0 bytes
    assert!(size_of::<RawTransferMetadata>() == 48);
    assert!(align_of::<RawTransferMetadata>() == 4);
    assert!(offset_of!(RawTransferMetadata, data_offset) == 0);
    assert!(offset_of!(RawTransferMetadata, tokens_offset) == 4);
    assert!(offset_of!(RawTransferMetadata, tokens_len) == 8);
    assert!(offset_of!(RawTransferMetadata, first_non_ascii_offset) == 12);
    assert!(offset_of!(RawTransferMetadata, last_non_ascii_char_end_offset) == 16);
    assert!(offset_of!(RawTransferMetadata, node_mask_0) == 20);
    assert!(offset_of!(RawTransferMetadata, node_mask_1) == 24);
    assert!(offset_of!(RawTransferMetadata, node_mask_2) == 28);
    assert!(offset_of!(RawTransferMetadata, node_mask_3) == 32);
    assert!(offset_of!(RawTransferMetadata, node_mask_4) == 36);
    assert!(offset_of!(RawTransferMetadata, node_mask_5) == 40);
    assert!(offset_of!(RawTransferMetadata, is_ts) == 44);
    assert!(offset_of!(RawTransferMetadata, is_jsx) == 45);
    assert!(offset_of!(RawTransferMetadata, has_bom) == 46);
    assert!(offset_of!(RawTransferMetadata, has_node_mask) == 47);
};

#[cfg(not(any(target_pointer_width = "64", target_pointer_width = "32")))]
const _: () = panic!("Platforms with pointer width other than 64 or 32 bit are not supported");
