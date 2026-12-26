// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/generators/assert_layouts.rs`.

#![allow(unused_imports)]

use std::mem::{align_of, offset_of, size_of};

use crate::raw_transfer_types::*;

#[cfg(target_pointer_width = "64")]
const _: () = {
    // Padding: 0 bytes
    assert!(size_of::<RawTransferData>() == 328);
    assert!(align_of::<RawTransferData>() == 8);
    assert!(offset_of!(RawTransferData, program) == 0);
    assert!(offset_of!(RawTransferData, comments) == 152);
    assert!(offset_of!(RawTransferData, module) == 176);
    assert!(offset_of!(RawTransferData, errors) == 280);
    assert!(offset_of!(RawTransferData, comment_index) == 304);

    // Padding: 7 bytes
    assert!(size_of::<Error>() == 88);
    assert!(align_of::<Error>() == 8);
    assert!(offset_of!(Error, message) == 0);
    assert!(offset_of!(Error, labels) == 16);
    assert!(offset_of!(Error, help_message) == 40);
    assert!(offset_of!(Error, codeframe) == 56);
    assert!(offset_of!(Error, code) == 72);
    assert!(offset_of!(Error, severity) == 80);

    // Padding: 0 bytes
    assert!(size_of::<ErrorCode>() == 32);
    assert!(align_of::<ErrorCode>() == 8);
    assert!(offset_of!(ErrorCode, scope) == 0);
    assert!(offset_of!(ErrorCode, name) == 16);

    assert!(size_of::<ErrorSeverity>() == 1);
    assert!(align_of::<ErrorSeverity>() == 1);

    // Padding: 0 bytes
    assert!(size_of::<ErrorLabel>() == 24);
    assert!(align_of::<ErrorLabel>() == 8);
    assert!(offset_of!(ErrorLabel, span) == 0);
    assert!(offset_of!(ErrorLabel, message) == 8);

    // Padding: 7 bytes
    assert!(size_of::<EcmaScriptModule>() == 104);
    assert!(align_of::<EcmaScriptModule>() == 8);
    assert!(offset_of!(EcmaScriptModule, static_imports) == 0);
    assert!(offset_of!(EcmaScriptModule, static_exports) == 24);
    assert!(offset_of!(EcmaScriptModule, dynamic_imports) == 48);
    assert!(offset_of!(EcmaScriptModule, import_metas) == 72);
    assert!(offset_of!(EcmaScriptModule, has_module_syntax) == 96);

    // Padding: 0 bytes
    assert!(size_of::<StaticImport>() == 56);
    assert!(align_of::<StaticImport>() == 8);
    assert!(offset_of!(StaticImport, span) == 0);
    assert!(offset_of!(StaticImport, module_request) == 8);
    assert!(offset_of!(StaticImport, entries) == 32);

    // Padding: 0 bytes
    assert!(size_of::<StaticExport>() == 32);
    assert!(align_of::<StaticExport>() == 8);
    assert!(offset_of!(StaticExport, span) == 0);
    assert!(offset_of!(StaticExport, entries) == 8);
};

#[cfg(target_pointer_width = "32")]
const _: () = if cfg!(target_family = "wasm") || align_of::<u64>() == 8 {
    // Padding: 0 bytes
    assert!(size_of::<RawTransferData>() == 216);
    assert!(align_of::<RawTransferData>() == 4);
    assert!(offset_of!(RawTransferData, program) == 0);
    assert!(offset_of!(RawTransferData, comments) == 100);
    assert!(offset_of!(RawTransferData, module) == 116);
    assert!(offset_of!(RawTransferData, errors) == 184);
    assert!(offset_of!(RawTransferData, comment_index) == 200);

    // Padding: 3 bytes
    assert!(size_of::<Error>() == 48);
    assert!(align_of::<Error>() == 4);
    assert!(offset_of!(Error, message) == 0);
    assert!(offset_of!(Error, labels) == 8);
    assert!(offset_of!(Error, help_message) == 24);
    assert!(offset_of!(Error, codeframe) == 32);
    assert!(offset_of!(Error, code) == 40);
    assert!(offset_of!(Error, severity) == 44);

    // Padding: 0 bytes
    assert!(size_of::<ErrorCode>() == 16);
    assert!(align_of::<ErrorCode>() == 4);
    assert!(offset_of!(ErrorCode, scope) == 0);
    assert!(offset_of!(ErrorCode, name) == 8);

    assert!(size_of::<ErrorSeverity>() == 1);
    assert!(align_of::<ErrorSeverity>() == 1);

    // Padding: 0 bytes
    assert!(size_of::<ErrorLabel>() == 16);
    assert!(align_of::<ErrorLabel>() == 4);
    assert!(offset_of!(ErrorLabel, span) == 0);
    assert!(offset_of!(ErrorLabel, message) == 8);

    // Padding: 3 bytes
    assert!(size_of::<EcmaScriptModule>() == 68);
    assert!(align_of::<EcmaScriptModule>() == 4);
    assert!(offset_of!(EcmaScriptModule, static_imports) == 0);
    assert!(offset_of!(EcmaScriptModule, static_exports) == 16);
    assert!(offset_of!(EcmaScriptModule, dynamic_imports) == 32);
    assert!(offset_of!(EcmaScriptModule, import_metas) == 48);
    assert!(offset_of!(EcmaScriptModule, has_module_syntax) == 64);

    // Padding: 0 bytes
    assert!(size_of::<StaticImport>() == 40);
    assert!(align_of::<StaticImport>() == 4);
    assert!(offset_of!(StaticImport, span) == 0);
    assert!(offset_of!(StaticImport, module_request) == 8);
    assert!(offset_of!(StaticImport, entries) == 24);

    // Padding: 0 bytes
    assert!(size_of::<StaticExport>() == 24);
    assert!(align_of::<StaticExport>() == 4);
    assert!(offset_of!(StaticExport, span) == 0);
    assert!(offset_of!(StaticExport, entries) == 8);
};

#[cfg(not(any(target_pointer_width = "64", target_pointer_width = "32")))]
const _: () = panic!("Platforms with pointer width other than 64 or 32 bit are not supported");
