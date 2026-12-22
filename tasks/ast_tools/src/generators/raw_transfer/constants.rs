//! Constants describing layout of the raw transfer buffer, and generation of the files
//! which export them to JS and Rust code.

use proc_macro2::TokenStream;
use quote::quote;

use crate::{
    schema::{
        Schema,
        extensions::layout::{GetLayout, GetOffset},
    },
    utils::number_lit,
};

use super::{
    strings::STR_LEN_OFFSET,
    vecs::{VEC_LEN_FIELD_OFFSET, VEC_PTR_FIELD_OFFSET},
};

/// Bytes reserved for `malloc`'s metadata
const MALLOC_RESERVED_SIZE: u32 = 16;

/// Minimum alignment of arena (`Arena::MIN_ALIGN`).
/// Code in `oxc_allocator` crate checks that this is correct.
const ARENA_CURSOR_MIN_ALIGN: u32 = 1;

/// Size of `ChunkFooter` struct.
/// Code in `oxc_allocator` crate checks that this is correct.
const CHUNK_FOOTER_SIZE: u32 = 48;

/// Offset of `cursor_ptr` field in `ChunkFooter` struct.
/// For a fixed-size allocator, this field holds pointer to start of the committed region of the buffer.
/// Code in `oxc_allocator` crate checks that this is correct.
const CHUNK_FOOTER_CURSOR_PTR_OFFSET: u32 = 32;

/// Number of bytes which must be free after the source text in the buffer.
/// Must equal `oxc_parser::Source::PADDING`.
/// Code in `napi/parser` and `apps/oxlint` checks that this is correct.
const SOURCE_PADDING: u32 = 64;

/// Alignment which start of the source text in the buffer must be aligned on.
/// Must equal `oxc_parser::Source::ALIGNMENT`.
/// Code in `oxc_napi` checks that this is correct.
const SOURCE_ALIGNMENT: u32 = 64;

/// Minimum alignment requirement for end of `Allocator`'s chunk
const ALLOCATOR_CHUNK_END_ALIGN: u32 = 16;

/// Size of block of memory used for raw transfer.
/// This size includes metadata stored after the `Allocator` chunk which contains AST data.
///
/// Must be a multiple of [`ALLOCATOR_CHUNK_END_ALIGN`].
/// 16 bytes less than 2 GiB, to allow 16 bytes for `malloc` metadata.
const BLOCK_SIZE: u32 = (1 << 31) - MALLOC_RESERVED_SIZE; // 2 GiB - 16 bytes
const _: () = assert!(BLOCK_SIZE.is_multiple_of(ALLOCATOR_CHUNK_END_ALIGN));

/// Alignment of block of memory used for raw transfer.
const BLOCK_ALIGN: u64 = 1 << 32; // 4 GiB

/// Constants for position of fields in buffer which deserialization starts from.
#[derive(Clone, Copy)]
pub(super) struct Constants {
    /// Size of buffer in bytes
    buffer_size: u32,
    /// Size of active data section of buffer in bytes (excluding `ChunkFooter`)
    active_size: u32,
    /// Offset within buffer of `u32` containing position of `RawTransferData`
    pub data_pointer_pos: u32,
    /// Offset within buffer of `bool` indicating if AST is TS or JS
    is_ts_pos: u32,
    /// Offset within buffer of `bool` indicating if AST is JSX
    is_jsx_pos: u32,
    /// Offset within buffer of `bool` indicating if source text has BOM
    has_bom_pos: u32,
    /// Offset within buffer of `bool` indicating if source text is all ASCII
    source_is_ascii_pos: u32,
    /// Offset within buffer of `u32` containing position of lexer `Token`s
    tokens_offset_pos: u32,
    /// Offset within buffer of `u32` containing number of lexer `Token`s
    tokens_len_pos: u32,
    /// Offset within buffer of `u32` containing offset of end of region containing copies of
    /// strings from source text which contain non-ASCII characters
    pub non_ascii_strs_end_offset_pos: u32,
    /// Offset of `Program` in buffer, relative to position of `RawTransferData`
    program_offset: u32,
    /// Offset of `u32` source text start pos, relative to position of `Program`
    source_start_offset: u32,
    /// Offset of `u32` source text length, relative to position of `Program`
    source_len_offset: u32,
    /// Offset of comments `Vec` pointer, relative to position of `Program`
    comments_offset: u32,
    /// Offset of comments `Vec` length, relative to position of `Program`
    comments_len_offset: u32,
    /// Size of `Comment` struct in bytes
    comment_size: u32,
    /// Offset of `kind` field within `Comment` struct
    comment_kind_offset: u32,
    /// Offset of `content` field within `Comment` struct.
    /// JS side uses this byte as a "deserialized" flag for lazy deserialization of comments.
    comment_deserialized_flag_offset: u32,
    /// Discriminant value for `CommentKind::Line`
    comment_line_kind: u8,
    /// Offset of `source_type.module_kind` field, relative to position of `Program`
    module_kind_offset: u32,
    /// Discriminant value for `ModuleKind::Script`
    module_kind_script: u8,
    /// Discriminant value for `ModuleKind::Module`
    module_kind_module: u8,
    /// Discriminant value for `ModuleKind::CommonJS`
    module_kind_commonjs: u8,
    /// Size of `RawTransferMetadata` in bytes
    raw_metadata_size: u32,
    /// Alignment of `RawTransferMetadata`
    raw_metadata_align: u32,
}

/// Calculate constants.
pub(super) fn get_constants(schema: &Schema) -> Constants {
    let raw_metadata_struct = schema.type_by_name("RawTransferMetadata").as_struct().unwrap();
    let raw_metadata_size = raw_metadata_struct.layout_64().size;
    let raw_metadata_align = raw_metadata_struct.layout_64().align;

    // Buffer on JS side excludes `ChunkFooter`, but includes `RawTransferMetadata`.
    let buffer_size = BLOCK_SIZE - CHUNK_FOOTER_SIZE;
    let active_size = buffer_size - raw_metadata_size;

    // Get offsets of data within buffer.
    // `RawTransferMetadata` sits immediately before `ChunkFooter`
    // (which lives in the last `CHUNK_FOOTER_SIZE` bytes of the block).
    let raw_metadata_pos = active_size;
    let data_pointer_pos =
        raw_metadata_pos + raw_metadata_struct.field_by_name("data_offset").offset_64();
    let is_ts_pos = raw_metadata_pos + raw_metadata_struct.field_by_name("is_ts").offset_64();
    let is_jsx_pos = raw_metadata_pos + raw_metadata_struct.field_by_name("is_jsx").offset_64();
    let has_bom_pos = raw_metadata_pos + raw_metadata_struct.field_by_name("has_bom").offset_64();
    let source_is_ascii_pos =
        raw_metadata_pos + raw_metadata_struct.field_by_name("source_is_ascii").offset_64();
    let tokens_offset_pos =
        raw_metadata_pos + raw_metadata_struct.field_by_name("tokens_offset").offset_64();
    let tokens_len_pos =
        raw_metadata_pos + raw_metadata_struct.field_by_name("tokens_len").offset_64();
    let non_ascii_strs_end_offset_pos = raw_metadata_pos
        + raw_metadata_struct.field_by_name("non_ascii_strs_end_offset").offset_64();

    let program_offset = schema
        .type_by_name("RawTransferData")
        .as_struct()
        .unwrap()
        .field_by_name("program")
        .offset_64();

    let program_struct = schema.type_by_name("Program").as_struct().unwrap();

    let source_start_offset = program_struct.field_by_name("source_text").offset_64();
    let source_len_offset = source_start_offset + STR_LEN_OFFSET;

    let comments_field_offset = program_struct.field_by_name("comments").offset_64();
    let comments_offset = comments_field_offset + VEC_PTR_FIELD_OFFSET;
    let comments_len_offset = comments_field_offset + VEC_LEN_FIELD_OFFSET;

    let comment_struct = schema.type_by_name("Comment").as_struct().unwrap();
    let comment_size = comment_struct.layout_64().size;
    let comment_kind_offset = comment_struct.field_by_name("kind").offset_64();
    let comment_deserialized_flag_offset = comment_struct.field_by_name("content").offset_64();

    let comment_kind_enum = schema.type_by_name("CommentKind").as_enum().unwrap();
    let comment_line_kind =
        comment_kind_enum.variants.iter().find(|v| v.name() == "Line").unwrap().discriminant;

    let source_type_offset = program_struct.field_by_name("source_type").offset_64();
    let source_type_struct = schema.type_by_name("SourceType").as_struct().unwrap();
    let module_kind_offset =
        source_type_offset + source_type_struct.field_by_name("module_kind").offset_64();

    let module_kind_enum = schema.type_by_name("ModuleKind").as_enum().unwrap();
    let module_kind_script =
        module_kind_enum.variants.iter().find(|v| v.name() == "Script").unwrap().discriminant;
    let module_kind_module =
        module_kind_enum.variants.iter().find(|v| v.name() == "Module").unwrap().discriminant;
    let module_kind_commonjs =
        module_kind_enum.variants.iter().find(|v| v.name() == "CommonJS").unwrap().discriminant;

    Constants {
        buffer_size,
        active_size,
        data_pointer_pos,
        is_ts_pos,
        is_jsx_pos,
        has_bom_pos,
        source_is_ascii_pos,
        tokens_offset_pos,
        tokens_len_pos,
        non_ascii_strs_end_offset_pos,
        program_offset,
        source_start_offset,
        source_len_offset,
        comments_offset,
        comments_len_offset,
        comment_size,
        comment_kind_offset,
        comment_deserialized_flag_offset,
        comment_line_kind,
        module_kind_offset,
        module_kind_script,
        module_kind_module,
        module_kind_commonjs,
        raw_metadata_size,
        raw_metadata_align,
    }
}

/// Generate constants file.
pub(super) fn generate_constants(consts: Constants) -> (String, TokenStream) {
    let Constants {
        buffer_size,
        active_size,
        data_pointer_pos,
        is_ts_pos,
        is_jsx_pos,
        has_bom_pos,
        source_is_ascii_pos,
        tokens_offset_pos,
        tokens_len_pos,
        program_offset,
        source_start_offset,
        source_len_offset,
        comments_offset,
        comments_len_offset,
        comment_size,
        comment_kind_offset,
        comment_deserialized_flag_offset,
        comment_line_kind,
        module_kind_offset,
        module_kind_script,
        module_kind_module,
        module_kind_commonjs,
        raw_metadata_size,
        raw_metadata_align,
        ..
    } = consts;

    let data_pointer_pos_32 = data_pointer_pos / 4;
    let tokens_offset_pos_32 = tokens_offset_pos / 4;
    let tokens_len_pos_32 = tokens_len_pos / 4;

    // `ChunkFooter` is in the last `CHUNK_FOOTER_SIZE` bytes of the block
    let committed_start_pointer_pos =
        BLOCK_SIZE - CHUNK_FOOTER_SIZE + CHUNK_FOOTER_CURSOR_PTR_OFFSET;

    #[rustfmt::skip]
    let js_output = format!("
        // See `crates/oxc_allocator/src/pool/fixed_size.rs` for a diagram showing
        // how the constituent parts of the arena fit together.

        /**
         * Total size of the transfer buffer used on JS side, in bytes
         * (`BLOCK_SIZE` minus `ChunkFooter`).
         */
        export const BUFFER_SIZE = {buffer_size};

        /**
         * Size of the active data region in bytes - the region where source text and AST live
         * (`BUFFER_SIZE` minus `RawTransferMetadata`).
         */
        export const ACTIVE_SIZE = {active_size};

        /**
         * Number of bytes which must be free after the source text in the buffer.
         * Must equal `oxc_parser::Source::PADDING`.
         */
        export const SOURCE_PADDING = {SOURCE_PADDING};

        /**
         * Alignment which start of the source text in the buffer must be aligned on.
         * Must equal `oxc_parser::Source::ALIGNMENT`.
         */
        export const SOURCE_ALIGNMENT = {SOURCE_ALIGNMENT};

        /**
         * Byte offset within the buffer of the pointer to start of the buffer's committed region
         * (`cursor_ptr` field of `ChunkFooter`).
         *
         * Read the bottom 32 bits of the pointer as an `int32`. That's the offset within the buffer
         * of the start of the committed region. Memory before that offset must not be read or written.
         *
         * On Linux and Windows, memory is committed lazily, and the committed region grows downwards
         * from end of the buffer.
         * On other platforms, the OS commits memory on demand, so the offset is fixed,
         * close to start of the buffer.
         */
        export const COMMITTED_START_POINTER_POS = {committed_start_pointer_pos};

        /**
         * Byte offset of the data pointer within the buffer, divided by 4 (for `Int32Array` indexing).
         */
        export const DATA_POINTER_POS_32 = {data_pointer_pos_32};

        /**
         * Byte offset of the `is_ts` flag within the buffer.
         */
        export const IS_TS_FLAG_POS = {is_ts_pos};

        /**
         * Byte offset of the `is_jsx` flag within the buffer.
         */
        export const IS_JSX_FLAG_POS = {is_jsx_pos};

        /**
         * Byte offset of the `has_bom` flag within the buffer.
         */
        export const HAS_BOM_FLAG_POS = {has_bom_pos};

        /**
         * Byte offset of the `source_is_ascii` flag within the buffer.
         */
        export const SOURCE_IS_ASCII_FLAG_POS = {source_is_ascii_pos};

        /**
         * Byte offset of the tokens offset within the buffer, divided by 4 (for `Int32Array` indexing).
         */
        export const TOKENS_OFFSET_POS_32 = {tokens_offset_pos_32};

        /**
         * Byte offset of the tokens length within the buffer, divided by 4 (for `Int32Array` indexing).
         */
        export const TOKENS_LEN_POS_32 = {tokens_len_pos_32};

        /**
         * Byte offset of the `program` field, relative to start of `RawTransferData`.
         */
        export const PROGRAM_OFFSET = {program_offset};

        /**
         * Byte offset of pointer to start of source text, relative to start of `Program`.
         */
        export const SOURCE_START_OFFSET = {source_start_offset};

        /**
         * Byte offset of length of source text, relative to start of `Program`.
         */
        export const SOURCE_LEN_OFFSET = {source_len_offset};

        /**
         * Byte offset of comments `Vec` pointer, relative to start of `Program`.
         */
        export const COMMENTS_OFFSET = {comments_offset};

        /**
         * Byte offset of comments `Vec` length, relative to start of `Program`.
         */
        export const COMMENTS_LEN_OFFSET = {comments_len_offset};

        /**
         * Size of `Comment` struct in bytes.
         */
        export const COMMENT_SIZE = {comment_size};

        /**
         * Byte offset of `kind` field, relative to start of `Comment` struct.
         */
        export const COMMENT_KIND_OFFSET = {comment_kind_offset};

        /**
         * Byte offset of the deserialized flag within each comment entry.
         *
         * Corresponds to the `content` field of `Comment` struct.
         * Initialized to 0 by Rust. JS side sets to 1 after deserialization.
         */
        export const COMMENT_DESERIALIZED_FLAG_OFFSET = {comment_deserialized_flag_offset};

        /**
         * Discriminant value for `CommentKind::Line`.
         */
        export const COMMENT_LINE_KIND = {comment_line_kind};

        /**
         * Byte offset of `source_type.module_kind` field, relative to start of `Program`.
         */
        export const MODULE_KIND_OFFSET = {module_kind_offset};

        /**
         * Discriminant value for `ModuleKind::Script`.
         */
        export const MODULE_KIND_SCRIPT = {module_kind_script};

        /**
         * Discriminant value for `ModuleKind::Module`.
         */
        export const MODULE_KIND_MODULE = {module_kind_module};

        /**
         * Discriminant value for `ModuleKind::CommonJS`.
         */
        export const MODULE_KIND_COMMONJS = {module_kind_commonjs};
    ");

    let block_size = number_lit(BLOCK_SIZE);
    let block_align = number_lit(BLOCK_ALIGN);
    let buffer_size = number_lit(buffer_size);
    let active_size = number_lit(active_size);
    let source_padding = number_lit(SOURCE_PADDING);
    let source_alignment = number_lit(SOURCE_ALIGNMENT);
    let raw_metadata_size = number_lit(raw_metadata_size);
    let raw_metadata_align = number_lit(raw_metadata_align);
    let chunk_footer_size = number_lit(CHUNK_FOOTER_SIZE);
    let chunk_footer_cursor_ptr_offset = number_lit(CHUNK_FOOTER_CURSOR_PTR_OFFSET);
    let arena_cursor_min_align = number_lit(ARENA_CURSOR_MIN_ALIGN);

    let rust_output = quote! {
        //! Constants for raw transfer / fixed-sized allocators.
        //!
        //! See `crates/oxc_allocator/src/pool/fixed_size.rs` for a diagram showing
        //! how the constituent parts of the arena fit together.
        //!
        //! This file must be feature-gated so it is not loaded on 32-bit platforms.
        //! It will cause a compilation error on 32-bit platforms, as some values are too large for 32-bit `usize`.

        //!@@line_break
        #![expect(clippy::unreadable_literal)]
        #![allow(dead_code)]

        ///@@line_break
        /// Total size of the allocator block (including metadata and allocator `ChunkFooter`).
        pub const BLOCK_SIZE: usize = #block_size;

        ///@@line_break
        /// Required alignment of the allocator block (4 GiB).
        pub const BLOCK_ALIGN: usize = #block_align;

        ///@@line_break
        /// Total size of the transfer buffer used on JS side, in bytes
        /// (`BLOCK_SIZE` minus `ChunkFooter`).
        pub const BUFFER_SIZE: usize = #buffer_size;

        ///@@line_break
        /// Size of the active data region in bytes - the region where source text and AST live
        /// (`BUFFER_SIZE` minus `RawTransferMetadata`).
        pub const ACTIVE_SIZE: usize = #active_size;

        ///@@line_break
        /// Number of bytes which must be free after the source text in the buffer.
        /// Must equal `oxc_parser::Source::PADDING`.
        pub const SOURCE_PADDING: usize = #source_padding;

        ///@@line_break
        /// Alignment which start of the source text in the buffer must be aligned on.
        /// Must equal `oxc_parser::Source::ALIGNMENT`.
        pub const SOURCE_ALIGNMENT: usize = #source_alignment;

        ///@@line_break
        /// Size of `RawTransferMetadata` in bytes.
        pub const RAW_METADATA_SIZE: usize = #raw_metadata_size;

        ///@@line_break
        /// Alignment of `RawTransferMetadata`.
        pub const RAW_METADATA_ALIGN: usize = #raw_metadata_align;

        ///@@line_break
        /// Size of `ChunkFooter` struct in bytes.
        pub const CHUNK_FOOTER_SIZE: usize = #chunk_footer_size;

        ///@@line_break
        /// Offset of `cursor_ptr` field in `ChunkFooter` struct.
        pub const CHUNK_FOOTER_CURSOR_PTR_OFFSET: usize = #chunk_footer_cursor_ptr_offset;

        ///@@line_break
        /// Minimum alignment requirement for `Arena`'s cursor pointer (`ARENA::MIN_ALIGN`).
        pub const CURSOR_MIN_ALIGN: usize = #arena_cursor_min_align;
    };

    (js_output, rust_output)
}
