//! Generator for raw transfer deserializer.

use std::{borrow::Cow, cmp::max, fmt::Debug, mem};

use cow_utils::CowUtils;
use lazy_regex::{Captures, Lazy, Regex, lazy_regex, regex::Replacer};
use proc_macro2::TokenStream;
use quote::quote;
use rustc_hash::{FxHashMap, FxHashSet};

use oxc_allocator::{Allocator, ArenaBox, ArenaVec, GetAllocator, ReplaceWith};
use oxc_ast::{ast::*, builder::DummyAstBuilder};
use oxc_ast_visit::{VisitMut, walk_mut};
use oxc_span::SPAN;
use oxc_str::{Ident, IdentHashSet, format_ident, static_ident};
use oxc_syntax::scope::ScopeFlags;

use crate::{
    ALLOCATOR_CRATE_PATH, Generator, NAPI_PARSER_PACKAGE_PATH, OXLINT_APP_PATH,
    codegen::{Codegen, DeriveId},
    derives::estree::{
        get_fieldless_variant_value, get_struct_field_name, is_ts_field, should_flatten_field,
        should_skip_enum_variant, should_skip_field,
    },
    output::{Output, javascript::VariantGenerator},
    schema::{
        BoxDef, CellDef, Def, EnumDef, FieldDef, MetaType, OptionDef, PointerDef, PrimitiveDef,
        Schema, StructDef, TypeDef, TypeId, VecDef,
        extensions::layout::{GetLayout, GetOffset},
    },
    utils::{FxIndexMap, format_cow, number_lit, upper_case_first, write_it},
};

use super::define_generator;

/// Offset of length field in `&str`
const STR_LEN_OFFSET: u32 = 8;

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

/// Strings of up to this many bytes are decoded with `fromCharCode`, and longer strings
/// with `utf8Slice`. See `STR_SLOW_DESERIALIZER_BODY` for how this value was chosen.
const STRING_DECODE_CROSSOVER: u32 = 30;

// Offsets of `Vec`'s fields.
// `Vec` is `#[repr(transparent)]` and `RawVec` is `#[repr(C)]`, so these offsets are fixed.
pub(super) const VEC_PTR_FIELD_OFFSET: u32 = 0;
pub(super) const VEC_LEN_FIELD_OFFSET: u32 = 8;

/// Generator for raw transfer deserializer.
pub struct RawTransferGenerator;

define_generator!(RawTransferGenerator);

impl Generator for RawTransferGenerator {
    fn generate_many(&self, schema: &Schema, codegen: &Codegen) -> Vec<Output> {
        let consts = get_constants(schema);

        let deserializers = generate_deserializers(consts, schema, codegen);

        let (constants_js, constants_rust) = generate_constants(consts);

        let mut outputs = deserializers
            .into_iter()
            .map(|(path, code)| Output::Javascript { path, code })
            .collect::<Vec<_>>();

        outputs.extend([
            Output::Javascript {
                path: format!("{NAPI_PARSER_PACKAGE_PATH}/src-js/generated/constants.js"),
                code: constants_js.clone(),
            },
            Output::Javascript {
                // This file is also valid as TS
                path: format!("{OXLINT_APP_PATH}/src-js/generated/constants.ts"),
                code: constants_js,
            },
            Output::Rust {
                path: format!("{ALLOCATOR_CRATE_PATH}/src/generated/fixed_size_constants.rs"),
                tokens: constants_rust,
            },
        ]);

        outputs
    }
}

/// Generate deserializer functions for all types.
///
/// Generates a single file which is the base of both the JS and TS deserializers.
/// Code which is specific to JS or TS deserializer is gated by the `IS_TS` const,
/// code which adds `range` fields is gated by `RANGE` const.
/// e.g.:
/// * `if (IS_TS) node.typeAnnotation = null;`
/// * `return { type: 'Function', id, params, ...(IS_TS && { typeAnnotation: null }) };`
/// * `return { type: 'ThisExpression', start, end, ...(RANGE && { range: [start, end] }) };`
///
/// When printing the JS and TS deserializers, the value of `IS_TS` is set to `true` or `false`,
/// and minifier then shakes out the dead code for each.
///
/// Variables in functions are declared with `var`, not `let` or `const`, for 2 reasons:
/// 1. V8 explicitly initializes a `let` declared without an initializer to `undefined`.
///    That results in 2 extra bytes of bytecode, which are executed on every call until
///    the function is optimized. `var` doesn't have that cost.
///    Bytecode size is what V8 uses to make decisions on whether to inline functions.
/// 2. With `var`, the minifier can remove blocks which only exist to scope variables.
///
/// Note that V8 doesn't generate TDZ (temporal dead zone) checks for a function's own `let`
/// bindings where their declaration precedes every use, not even in bytecode.
/// Avoiding TDZ checks is *not* what motivates using `var` over `let`.
///
/// `var`s are function-scoped, so `var`s declared in blocks must not clash with others in the same
/// function. That includes `var`s in custom deserializers (`raw_deser`) for struct fields,
/// which are inserted into the struct's deserializer function.
///
/// Top-level variables are `const`, so V8 knows they're never reassigned. TurboFan and Maglev
/// both fold them to constants (e.g. `STATE`, and deserializer functions which are called),
/// so reading them requires no load or type check, and calls to them can be inlined.
/// Reading a top-level `const` from within a function incurs a TDZ check in bytecode,
/// but TurboFan and Maglev remove it.
#[expect(clippy::items_after_statements)]
fn generate_deserializers(
    consts: Constants,
    schema: &Schema,
    codegen: &Codegen,
) -> Vec<(/* path */ String, /* code */ String)> {
    let estree_derive_id = codegen.get_derive_id_by_name("ESTree");
    let span_type_id = schema.type_names["Span"];

    // Prelude to generated deserializer.
    // Defines the main `deserialize` function.
    let data_pointer_pos_32 = consts.data_pointer_pos / 4;
    let non_ascii_strs_end_offset_pos_32 = consts.non_ascii_strs_end_offset_pos / 4;

    #[rustfmt::skip]
    let mut code = format!("
        /* IF LINTER */
        import {{ tokens, initTokens }} from '../plugins/tokens.js';
        import {{ comments, initComments }} from '../plugins/comments.js';
        import {{ computeLoc }} from '../plugins/location.js';
        /* END_IF */

        // Tables shared by all deserializers. Assigned to module-level `const`s, rather than read
        // from `tables` each time, because functions which read a module-level `const` are
        // optimized as if its value is a constant. That may not be the case for imports,
        // as an import can be read before it's initialized.
        import * as tables from './tables.js';
        const {{ ENUM_PAYLOADS, REGEXP_FLAGS, STRING_DECODE_ARRAYS }} = tables;

        // State for the file being deserialized.
        //
        // These values are properties of a `const` object, not top-level `var`s or `let`s,
        // because that's faster.
        //
        // The values change for each file, so top-level variables holding them would be reassigned.
        // V8 knows nothing about the value of a top-level `var` or `let` which is reassigned,
        // so even in optimized code, a function which reads it has to load it and check its type.
        // Reading or writing a top-level `let` from within a function also requires a check that
        // it's initialized (TDZ check), which TurboFan-optimized code keeps if the `let`
        // is reassigned.
        //
        // `STATE` is `const`, so Maglev and TurboFan embed it in optimized code as a constant,
        // and know its shape. Reading a top-level `const` from within a function requires
        // a TDZ check in bytecode, but Maglev and TurboFan remove it.
        //
        // V8 also tracks what kind of value each property holds:
        // - Number properties only ever contain SMIs, so reading them requires no checks.
        // - Other properties never contain SMIs, so reading them skips the SMI check
        //   (but V8 still checks e.g. that `int32` is an `Int32Array`).
        const STATE = {{
            uint8: null,
            int32: null,
            float64: null,
            sourceText: null,
            sourceTextLatin: null,
            sourceStartPos: 0,
            nonAsciiStrsEndPos: 0,
        }};

        var parent = null;

        const {{ fromCharCode }} = String,
            {{ utf8Slice, latin1Slice }} = Buffer.prototype;

        // Strings of up to this many bytes are decoded with `fromCharCode`, and longer strings
        // with `utf8Slice`. See `deserializeStrSlow` for how this value was chosen.
        const STRING_DECODE_CROSSOVER = {STRING_DECODE_CROSSOVER};

        /* IF LINTER */
        const AstNode = class {{
            #loc = null;
            constructor(type) {{
                this.type = type;
            }}
            static {{
                delete this.prototype.constructor;
                Object.defineProperty(this.prototype, 'loc', {{
                    // Note: Not configurable
                    get() {{
                        var loc = this.#loc;
                        if (loc === null) this.#loc = loc = computeLoc(this.start, this.end);
                        return loc;
                    }},
                    enumerable: true,
                }});
            }}
        }};

        // V8 initially gives `AstNode` objects space for 10 properties in-object (including `#loc`).
        // When the 7th `AstNode` is created, V8 shrinks that to the most properties any `AstNode`
        // has had so far, for all `AstNode`s created afterwards (V8's in-object slack tracking).
        //
        // If the first nodes deserialized on a thread were all small, all nodes for the rest of
        // the thread's life would get less in-object space, and larger nodes would need an extra
        // allocation for the properties which don't fit. In unlikely event that GC had freed
        // all the earlier nodes by then, V8 would shrink `AstNode`s to no in-object space at all.
        //
        // Prevent this by creating 7 nodes with 10 properties here, so V8 fixes the size at 10
        // before any real nodes are created. Property names don't matter, only the count.
        // Keep the nodes alive in an array until all 7 are created, so GC can't free them
        // before V8 fixes the size.
        {{
            const nodes = [];
            for (let i = 0; i < 7; i++) {{
                const node = new AstNode('Dummy');
                node.a = node.b = node.c = node.d = node.e = node.f = node.g = node.h = null;
                nodes.push(node);
            }}
        }}
        /* END_IF */

        /* IF !LINTER */
        export const deserialize = (buffer, sourceText, sourceStartPos, sourceByteLen) => {{
            return deserializeWith(buffer, sourceText, sourceStartPos, sourceByteLen, deserializeRawTransferData);
        }};
        /* END_IF */

        /* IF LINTER */
        export const deserializeProgramOnly = (buffer, sourceText, sourceStartPos, sourceByteLen) => {{
            return deserializeWith(buffer, sourceText, sourceStartPos, sourceByteLen, deserializeProgram);
        }};
        /* END_IF */

        export const resetBuffer = () => {{
            // Clear buffer and source text strings to allow them to be garbage collected
            STATE.uint8 = STATE.int32 = STATE.float64 = STATE.sourceText = STATE.sourceTextLatin = null;
        }};

        const deserializeWith = (buffer, sourceText, sourceStartPos, sourceByteLen, deserialize) => {{
            var {{ int32 }} = buffer;
            STATE.uint8 = buffer;
            STATE.int32 = int32;
            STATE.float64 = buffer.float64;

            STATE.sourceText = sourceText;
            STATE.sourceStartPos = sourceStartPos;

            // Decode source text as Latin-1 (or reuse `sourceText` if it's all ASCII).
            // Source text is after all other strings in the buffer, so strings which start at or after
            // `sourceStartPos` are within source text. Rust side moves strings in source text
            // which contain non-ASCII characters to earlier in the arena, so all strings pointing
            // within source text are ASCII. So they can be sliced from `sourceTextLatin`.
            var sourceIsAscii = sourceText.length === sourceByteLen;
            STATE.sourceTextLatin = sourceIsAscii
                ? sourceText
                : latin1Slice.call(buffer, sourceStartPos, sourceStartPos + sourceByteLen);

            // Rust side copies strings in source text which contain non-ASCII characters
            // into a region of the arena which ends at `nonAsciiStrsEndPos`.
            // Strings which start before it are those copies, so contain non-ASCII characters.
            // If source text is all ASCII, no strings start before it.
            STATE.nonAsciiStrsEndPos = int32[{non_ascii_strs_end_offset_pos_32}];

            var data = deserialize(int32[{data_pointer_pos_32}]);
            resetBuffer();
            return data;
        }};
    ");

    // Type definition for deserialize.js (linter variant)
    #[rustfmt::skip]
    let code_type_definition_linter = "
        import type { Program } from './types.d.ts';

        type BufferWithArrays = Uint8Array & {
            int32: Int32Array;
            float64: Float64Array;
        };

        export declare function deserializeProgramOnly(
            buffer: BufferWithArrays,
            sourceText: string,
            sourceStartPosInput: number,
            sourceByteLen: number,
        ): Program;

        export declare function resetBuffer(): void;
    ".to_string();

    // Type definition for deserialize variants (parser)
    #[rustfmt::skip]
    let code_type_definition_parser = "
        import type * as ESTree from '@oxc-project/types';

        type BufferWithArrays = Uint8Array & {
            int32: Int32Array;
            float64: Float64Array;
        };

        export declare function deserialize(
            buffer: BufferWithArrays,
            sourceText: string,
            sourceByteLen: number
        ): ESTree.Program;

        export declare function resetBuffer(): void;
    ".to_string();

    let mut concat_target_vec_ids = FxHashSet::default();
    for type_def in &schema.types {
        if let TypeDef::Struct(struct_def) = type_def {
            for field in &struct_def.fields {
                if field.estree.prepend_field_index.is_some() && field.type_def(schema).is_vec() {
                    concat_target_vec_ids.insert(field.type_id);
                }
                if let Some(append_field_index) = field.estree.append_field_index {
                    let append_field = &struct_def.fields[append_field_index];
                    if append_field.type_def(schema).is_vec() {
                        concat_target_vec_ids.insert(append_field.type_id);
                    }
                }
            }
        }
    }

    // Collect values of fieldless enums before generating any deserializers,
    // as deserializers which contain those enums need their offsets in `ENUM_PAYLOADS`
    let enum_payloads = FieldlessEnums::new(estree_derive_id, schema);
    let enum_payloads_values = enum_payloads.values.join(", ");
    let regexp_flags = regexp_flags_string();
    let string_decode_arrays_len = STRING_DECODE_CROSSOVER + 1;

    // Tables which all deserializers share
    #[rustfmt::skip]
    let tables_code = format!("
        // Tables shared by all raw transfer deserializers.

        // Values of fieldless enums' variants. Each enum has a contiguous range in the array,
        // indexed by discriminant. Lookups in the array are inlined at call sites.
        export const ENUM_PAYLOADS = [{enum_payloads_values}];

        // `RegExp` flags string for each possible value of `RegExpFlags`, indexed by its bits.
        // Deserializer for `RegExpFlags` gets the string from this table, rather than building it.
        // Created with `split`, as V8 internalizes strings of 1 or 2 characters which `split`
        // creates. That covers the flags of almost all `RegExp`s. The rest are sequential strings.
        export const REGEXP_FLAGS = {regexp_flags}.split('.');

        // Arrays used by `deserializeStrSlow` for passing to `String.fromCharCode`,
        // indexed by length. These arrays are reused over and over, avoiding allocating
        // a new temporary array for each string.
        export const STRING_DECODE_ARRAYS = new Array({string_decode_arrays_len}).fill(null);
        for (let i = 0; i <= {STRING_DECODE_CROSSOVER}; i++) {{
            STRING_DECODE_ARRAYS[i] = new Array(i).fill(0);
        }}
    ");

    for type_def in &schema.types {
        match type_def {
            TypeDef::Struct(struct_def) => {
                generate_struct(
                    struct_def,
                    &mut code,
                    &enum_payloads,
                    span_type_id,
                    estree_derive_id,
                    schema,
                );
            }
            TypeDef::Enum(enum_def) => {
                generate_enum(enum_def, &mut code, &enum_payloads, estree_derive_id, schema);
            }
            TypeDef::Primitive(primitive_def) => {
                generate_primitive(primitive_def, &mut code, schema);
            }
            TypeDef::Option(option_def) => {
                generate_option(option_def, &mut code, &enum_payloads, estree_derive_id, schema);
            }
            TypeDef::Vec(vec_def) => {
                generate_vec(
                    vec_def,
                    &mut code,
                    concat_target_vec_ids.contains(&vec_def.id),
                    &enum_payloads,
                    estree_derive_id,
                    schema,
                );
            }
            TypeDef::Box(_) | TypeDef::Pointer(_) | TypeDef::Cell(_) => {
                // No standalone deserializers: `Box` and `Pointer` are inlined at call sites,
                // and `Cell` uses its inner type's deserializer
            }
        }
    }

    // Create deserializers with various settings, by setting `IS_TS`, `RANGE`, `LOC`, `PARENT`,
    // and `PRESERVE_PARENS` consts, and running through minifier to shake out
    // irrelevant code
    struct VariantGen {
        variant_paths: Vec<String>,
    }

    impl VariantGenerator<6> for VariantGen {
        const FLAG_NAMES: [&str; 6] =
            ["IS_TS", "RANGE", "LOC", "PARENT", "PRESERVE_PARENS", "LINTER"];

        fn variants(&mut self) -> Vec<[bool; 6]> {
            let mut variants = Vec::with_capacity(9);

            // Parser deserializers
            for is_ts in [false, true] {
                for range in [false, true] {
                    for parent in [false, true] {
                        self.variant_paths.push(format!(
                            "{NAPI_PARSER_PACKAGE_PATH}/src-js/generated/deserialize/{}{}{}.js",
                            if is_ts { "ts" } else { "js" },
                            if range { "_range" } else { "" },
                            if parent { "_parent" } else { "" },
                        ));

                        variants.push([
                            is_ts, range, /* loc */ false, parent,
                            /* preserve_parens */ true, /* linter */ false,
                        ]);
                    }
                }
            }

            // Linter deserializer
            self.variant_paths.push(format!("{OXLINT_APP_PATH}/src-js/generated/deserialize.js"));
            variants.push([
                /* is_ts */ true, /* range */ true, /* loc */ true,
                /* parent */ true, /* preserve_parens */ false, /* linter */ true,
            ]);

            variants
        }

        fn pre_process_variant<'a>(
            &self,
            program: &mut Program<'a>,
            flags: [bool; 6],
            allocator: &'a Allocator,
        ) {
            if flags[2] {
                // `loc` enabled
                LocFieldAdder::new(allocator).visit_program(program);
            }
        }

        fn post_process_variant<'a>(
            &self,
            program: &mut Program<'a>,
            _flags: [bool; 6],
            allocator: &'a Allocator,
        ) {
            PostProcess::transform(program, allocator);
        }
    }

    let mut generator = VariantGen { variant_paths: vec![] };
    let codes = generator.generate(&code);

    let mut outputs: Vec<(String, String)> =
        generator.variant_paths.into_iter().zip(codes).collect();

    // Add type definition files for parser variants
    for is_ts in [false, true] {
        for range in [false, true] {
            for parent in [false, true] {
                outputs.push((
                    format!(
                        "{NAPI_PARSER_PACKAGE_PATH}/src-js/generated/deserialize/{}{}{}.d.ts",
                        if is_ts { "ts" } else { "js" },
                        if range { "_range" } else { "" },
                        if parent { "_parent" } else { "" },
                    ),
                    code_type_definition_parser.clone(),
                ));
            }
        }
    }

    // Add type definition file for linter
    outputs.push((
        format!("{OXLINT_APP_PATH}/src-js/generated/deserialize.d.ts"),
        code_type_definition_linter,
    ));

    // Add files containing tables which deserializers share
    outputs.push((
        format!("{NAPI_PARSER_PACKAGE_PATH}/src-js/generated/deserialize/tables.js"),
        tables_code.clone(),
    ));
    outputs.push((format!("{OXLINT_APP_PATH}/src-js/generated/tables.js"), tables_code));

    outputs
}

/// Type of deserializer in which some code appears.
#[derive(Clone, Copy, PartialEq, Eq)]
enum DeserializerType {
    Both,
    JsOnly,
    TsOnly,
}

/// Generate deserialize function for a struct.
fn generate_struct(
    struct_def: &StructDef,
    code: &mut String,
    enum_payloads: &FieldlessEnums,
    span_type_id: TypeId,
    estree_derive_id: DeriveId,
    schema: &Schema,
) {
    if !struct_def.generates_derive(estree_derive_id) || struct_def.estree.skip {
        return;
    }

    let fn_name = struct_def.deser_name(schema);
    let mut generator = StructDeserializerGenerator::new(enum_payloads, span_type_id, schema);

    let body = struct_def.estree.via.as_deref().and_then(|converter_name| {
        let converter = schema.meta_by_name(converter_name);
        generator.apply_converter(converter, struct_def, 0).map(|(value, preamble, _)| {
            if let Some(preamble) = preamble {
                format!(
                    "
                        {preamble}
                        return {value};
                    "
                )
            } else {
                format!("return {value};")
            }
        })
    });

    let body = body.unwrap_or_else(|| {
        // Code which goes before the object definition. Declarations, and values of fields which
        // other fields depend on. `late_inline_preamble` is added to the end of it.
        let mut inline_preamble_str = String::new();
        // Calculations of values of fields which are calculated before creating the object,
        // and preambles of fields which are calculated before or within the object definition.
        // Added to end of `inline_preamble_str`, as they may depend on declarations in it.
        let mut late_inline_preamble = vec![];
        let mut fields_str = String::new();
        let mut assignments_preamble_str = String::new();
        let mut assignments_str = String::new();

        generator.generate_struct_fields(struct_def, 0, DeserializerType::Both);

        let needs_parent_field =
            generator.fields.contains_key("type") && !struct_def.estree.no_parent;

        let mut sets_parent = false;
        let mut needs_inlining_barrier = false;

        for (field_name, field) in generator.fields {
            let StructFieldValue { value, preamble, deser_type, mut position } = field;

            // A field's preamble is not inside the `IS_TS` / `!IS_TS` condition which gates
            // the field, so it would also be included in the deserializer which doesn't have it
            assert!(
                preamble.is_none() || deser_type == DeserializerType::Both,
                "`{}::{field_name}` is only in JS or TS AST, so its converter cannot have a preamble",
                struct_def.name(),
            );

            // If node has no `parent` field, values containing nodes don't need to wait for
            // the node to be created. They contain function calls, so calculate them before.
            if position == StructFieldPosition::AfterAsParent && !needs_parent_field {
                position = StructFieldPosition::Before;
            }

            if let Some(value) = value.strip_prefix("...") {
                assert!(position == StructFieldPosition::Inline, "Spread fields must be inlined");
                assert!(preamble.is_none(), "Spread fields cannot have a preamble");
                match deser_type {
                    DeserializerType::Both => write_it!(fields_str, "...{value},"),
                    DeserializerType::JsOnly => write_it!(fields_str, "...(!IS_TS && {value}),"),
                    DeserializerType::TsOnly => write_it!(fields_str, "...(IS_TS && {value}),"),
                }
            } else if matches!(position, StructFieldPosition::Before | StructFieldPosition::Inline)
            {
                // Preamble goes before the value is calculated, before creating the object.
                // Values of fields which other fields depend on are calculated in
                // `inline_preamble_str`.
                if let Some(preamble) = preamble {
                    if generator.dependent_field_names.contains(&field_name) {
                        write_it!(inline_preamble_str, "{preamble}\n");
                    } else {
                        late_inline_preamble.push(preamble);
                    }
                }

                let value = if generator.inline_assignment_field_names.contains(&field_name) {
                    // Use inline assignment pattern: `var x; return { x: x = value };`
                    // This allows minifiers to eliminate the variable when RANGE is false.
                    write_it!(inline_preamble_str, "var {field_name};\n");
                    Cow::Owned(format!("{field_name} = {value}"))
                } else if generator.dependent_field_names.contains(&field_name) {
                    write_it!(inline_preamble_str, "var {field_name} = {value};\n");
                    Cow::Borrowed(field_name.as_str())
                } else if position == StructFieldPosition::Before {
                    // Calculate value before creating the object (see below).
                    // If field is only in JS or TS deserializer, only calculate it in that one.
                    // Add to end of `late_inline_preamble`, which goes after all other
                    // declarations, which value may depend on.
                    let init: Cow<str> = match deser_type {
                        DeserializerType::Both => Cow::Borrowed(value.as_str()),
                        DeserializerType::JsOnly => Cow::Owned(format!("!IS_TS ? {value} : null")),
                        DeserializerType::TsOnly => Cow::Owned(format!("IS_TS ? {value} : null")),
                    };
                    late_inline_preamble.push(format!("var {field_name} = {init};"));
                    needs_inlining_barrier = true;
                    Cow::Borrowed(field_name.as_str())
                } else {
                    Cow::Borrowed(value.as_str())
                };

                if deser_type == DeserializerType::Both {
                    write_it!(fields_str, "{field_name}: {value},");
                } else {
                    let condition = match deser_type {
                        DeserializerType::JsOnly => "!IS_TS",
                        DeserializerType::TsOnly => "IS_TS",
                        DeserializerType::Both => unreachable!(),
                    };
                    write_it!(fields_str, "...({condition} && {{ {field_name}: {value} }}),");
                }
            } else {
                if position == StructFieldPosition::AfterAsParent {
                    sets_parent = true;
                }

                // Fields which other fields depend on are calculated before all assignments.
                // Other fields' preambles go immediately before their assignment, so values in them
                // are calculated just before they're used.
                let value = if generator.dependent_field_names.contains(&field_name) {
                    if let Some(preamble) = &preamble {
                        write_it!(assignments_preamble_str, "{preamble}\n");
                    }
                    write_it!(assignments_preamble_str, "var {field_name} = {value};\n");
                    &field_name
                } else {
                    if let Some(preamble) = &preamble {
                        write_it!(assignments_str, "{preamble}\n");
                    }
                    &value
                };

                if deser_type == DeserializerType::Both {
                    write_it!(fields_str, "{field_name}: null,");
                    if value != "null" {
                        write_it!(assignments_str, "node.{field_name} = {value};");
                    }
                } else {
                    let condition = match deser_type {
                        DeserializerType::JsOnly => "!IS_TS",
                        DeserializerType::TsOnly => "IS_TS",
                        DeserializerType::Both => unreachable!(),
                    };
                    write_it!(fields_str, "...({condition} && {{ {field_name}: null }}),");
                    if value != "null" {
                        write_it!(assignments_str, "if ({condition}) node.{field_name} = {value};");
                    }
                }
            }
        }

        for part in late_inline_preamble {
            inline_preamble_str.push_str(part.trim());
        }

        let mut parent_assignment_str = "";
        if needs_parent_field {
            fields_str.push_str("...(PARENT && { parent }),\n");

            if sets_parent {
                inline_preamble_str.push_str("var previousParent = parent;\n");
                parent_assignment_str = "parent = ";
                assignments_str.push_str("if (PARENT) parent = previousParent;\n");
            }
        }

        // Values of fields which contain a function call or a branch are calculated before creating
        // the object. So V8 doesn't need to keep the object alive across function calls, and can write
        // all fields when it allocates the object, instead of writing placeholders and overwriting them.
        // `INLINING_BARRIER();` stops the minifier moving them back into the object literal.
        // See [`PostProcess`].
        if needs_inlining_barrier {
            write_it!(inline_preamble_str, "{INLINING_BARRIER}();\n");
        }

        if assignments_preamble_str.is_empty() && assignments_str.is_empty() {
            // Nothing to do after creating the object, so return it directly, without a `node` var
            format!(
                "
                {inline_preamble_str}
                return {{
                    {fields_str}
                }};
                "
            )
        } else {
            format!(
                "
                {inline_preamble_str}
                var node = {parent_assignment_str} {{
                    {fields_str}
                }};
                {assignments_preamble_str}
                {assignments_str}
                return node;
                "
            )
        }
    });

    #[rustfmt::skip]
    write_it!(code, "
        const {fn_name} = (pos) => {{
            {body}
        }};
    ");
}

/// Generate the string literal which deserializers split on `.` to create `REGEXP_FLAGS` table.
///
/// Contains the flags string for each possible value of `RegExpFlags`, in order of its bits,
/// wrapped in quotes. e.g. 4th string (index 3) is `gi` (`g` is bit 0, `i` is bit 1).
fn regexp_flags_string() -> String {
    // Flags in alphabetical order, with their bits in `RegExpFlags`
    // (defined in `oxc_ast/src/ast/literal.rs`)
    const FLAGS: [(u8, char); 8] =
        [(64, 'd'), (1, 'g'), (2, 'i'), (4, 'm'), (8, 's'), (16, 'u'), (128, 'v'), (32, 'y')];

    // Each flag is set in half of the 256 possible values, and there are 255 `.` separators
    // and 2 quotes
    const LEN: usize = FLAGS.len() * 128 + 257;

    let mut string = String::with_capacity(LEN);
    for bits in 0..=u8::MAX {
        string.push('.');
        for &(bit, flag) in &FLAGS {
            if bits & bit != 0 {
                string.push(flag);
            }
        }
    }

    string.replace_range(..1, "\"");
    string.push('"');

    debug_assert_eq!(string.len(), LEN);

    string
}

struct StructDeserializerGenerator<'s> {
    /// Dependencies - fields that must be computed before they're used
    dependent_field_names: FxHashSet<String>,
    /// Fields that should use inline assignment pattern: `var x; return { x: x = value };`
    /// This allows minifiers to eliminate unused variables when RANGE is false.
    inline_assignment_field_names: FxHashSet<String>,
    /// Fields, keyed by fields name (field name in ESTree AST)
    fields: FxIndexMap<String, StructFieldValue>,
    /// Values of fieldless enums
    enum_payloads: &'s FieldlessEnums,
    /// `TypeId` for `Span`
    span_type_id: TypeId,
    /// Schema
    schema: &'s Schema,
}

struct StructFieldValue {
    /// Value of the field
    value: String,
    /// Code which must run before calculating `value` (e.g. declaring variables which `value` uses).
    /// Where it goes depends on `position`. For fields calculated `Before` creating the object or
    /// `Inline` in it, it goes before the object definition. For fields assigned after creating
    /// the object, it goes immediately before the field's assignment. Fields which other fields
    /// depend on are calculated before all others, with their preamble immediately before them.
    preamble: Option<String>,
    /// Which deserializer(s) should include this field
    deser_type: DeserializerType,
    /// Where value is calculated, relative to creating the object
    position: StructFieldPosition,
}

/// Where a struct field's value is calculated, relative to creating the object for the struct.
#[derive(Clone, Copy, PartialEq, Eq)]
enum StructFieldPosition {
    /// Calculated before creating the object, and stored in a variable.
    ///
    /// For values which can't contain a node, but contain a function call or a branch.
    /// Calculating them before the object literal means V8 doesn't need to keep the object alive
    /// across function calls, and can write all fields when it allocates the object.
    Before,
    /// Calculated within the object literal.
    ///
    /// For values which contain no function calls or branches (constants, reads from the buffer).
    Inline,
    /// Assigned to the object after creating it.
    ///
    /// For strings, even though they can't contain a node. Measured to be faster than calculating
    /// them before creating the object, or within the object literal, with V8 on Apple M-series
    /// CPUs. The cause is unknown, but appears to be related to V8 copying short strings
    /// (`substr` and `slice` copy strings shorter than 13 characters).
    After,
    /// Assigned to the object after creating it, with `parent` set to the object while
    /// calculating the value.
    ///
    /// For values which can contain a node, which needs the object to exist to set its `parent`.
    /// If struct has no `parent` field, calculated `Before` creating the object instead.
    AfterAsParent,
}

impl<'s> StructDeserializerGenerator<'s> {
    fn new(enum_payloads: &'s FieldlessEnums, span_type_id: TypeId, schema: &'s Schema) -> Self {
        Self {
            dependent_field_names: FxHashSet::default(),
            inline_assignment_field_names: FxHashSet::default(),
            fields: FxIndexMap::default(),
            enum_payloads,
            span_type_id,
            schema,
        }
    }

    fn generate_struct_fields(
        &mut self,
        struct_def: &StructDef,
        struct_offset: u32,
        deser_type: DeserializerType,
    ) {
        for &field_index in &struct_def.estree.field_indices {
            let field_index = field_index as usize;
            if let Some(field) = struct_def.fields.get(field_index) {
                self.generate_struct_field_owned(field, struct_def, struct_offset, deser_type);
            } else {
                let (field_name, converter_name) =
                    &struct_def.estree.add_fields[field_index - struct_def.fields.len()];
                self.generate_struct_field_added(
                    struct_def,
                    field_name,
                    converter_name,
                    struct_offset,
                    deser_type,
                );
            }
        }

        // Add `type` field if there isn't one already, and struct isn't marked `#[estree(no_type)]`
        if !struct_def.estree.no_type && !self.fields.contains_key("type") {
            let struct_name =
                struct_def.estree.rename.as_deref().unwrap_or_else(|| struct_def.name());
            self.fields.insert_before(
                0,
                "type".to_string(),
                StructFieldValue {
                    value: format!("'{struct_name}'"),
                    preamble: None,
                    deser_type: DeserializerType::Both,
                    position: StructFieldPosition::Inline,
                },
            );
        }
    }

    fn generate_struct_field_owned(
        &mut self,
        field: &FieldDef,
        struct_def: &StructDef,
        struct_offset: u32,
        mut deser_type: DeserializerType,
    ) {
        if should_skip_field(field, self.schema) {
            return;
        }

        if field.estree.is_js {
            deser_type = DeserializerType::JsOnly;
        } else if is_ts_field(field, struct_def, self.schema) {
            deser_type = DeserializerType::TsOnly;
        }

        let field_name = get_struct_field_name(field).to_string();
        let field_type_id = field.type_id;
        let field_type = &self.schema.types[field_type_id];
        let field_offset = struct_offset + field.offset_64();

        if should_flatten_field(field, self.schema) {
            let TypeDef::Struct(field_struct_def) = field_type else {
                panic!(
                    "Cannot flatten a field which is not a struct: `{}::{}`",
                    struct_def.name(),
                    field.name(),
                );
            };

            self.generate_struct_fields(field_struct_def, field_offset, deser_type);

            if field_type_id == self.span_type_id {
                self.fields.insert(
                    "range".to_string(),
                    StructFieldValue {
                        value: "...(RANGE && { range: [start, end] })".to_string(),
                        preamble: None,
                        deser_type,
                        position: StructFieldPosition::Inline,
                    },
                );

                // Use inline assignment for `start` and `end` so minifiers can eliminate
                // them when RANGE is false. Pattern: `var start, end; { start: start = v1, end: end = v2 }`
                // But only if no other field depends on them (e.g., `Comment.value` uses `THIS.start`).
                for name in ["start", "end"] {
                    if !self.dependent_field_names.contains(name) {
                        self.inline_assignment_field_names.insert(name.to_string());
                    }
                }
            }

            return;
        }

        // Get fields to concatenate
        // (if fields marked `#[estree(prepend_to)]` or `#[estree(append_to)]` targeting this field)
        let mut concat_fields = [field; 3];
        let mut concat_field_count = 1;
        if let Some(prepend_field_index) = field.estree.prepend_field_index {
            concat_fields[0] = &struct_def.fields[prepend_field_index];
            concat_field_count = 2;
        }
        if let Some(append_field_index) = field.estree.append_field_index {
            concat_fields[concat_field_count] = &struct_def.fields[append_field_index];
            concat_field_count += 1;
        }

        let (value, preamble, position) = if concat_field_count > 1 {
            // Concatenate fields
            let mut preamble = String::new();
            if concat_field_count == 2
                && let (TypeDef::Vec(first_vec), TypeDef::Vec(second_vec)) =
                    (concat_fields[0].type_def(self.schema), concat_fields[1].type_def(self.schema))
            {
                let first_offset = struct_offset + concat_fields[0].offset_64();
                let first_pos = pos_offset(first_offset);
                let first_len_offset = first_offset + VEC_LEN_FIELD_OFFSET;
                debug_assert!(first_len_offset.is_multiple_of(4));
                let first_len_pos32 = format!("(pos >> 2) + {}", first_len_offset >> 2);
                let first_fn = first_vec.deser_name(self.schema);
                let second_pos = pos_offset(struct_offset + concat_fields[1].offset_64());
                let second_fn = second_vec.deser_name(self.schema);
                write_it!(
                    preamble,
                    "var {field_name} = STATE.int32[{first_len_pos32}] === 0 ? {second_fn}({second_pos}) : {second_fn}({second_pos}, {first_fn}({first_pos}));\n"
                );
            } else {
                for (index, &field) in concat_fields[..concat_field_count].iter().enumerate() {
                    let field_pos = pos_offset(struct_offset + field.offset_64());
                    match field.type_def(self.schema) {
                        TypeDef::Vec(vec_def) => {
                            let field_fn = vec_def.deser_name(self.schema);
                            if index == 0 {
                                write_it!(
                                    preamble,
                                    "var {field_name} = {field_fn}({field_pos});\n"
                                );
                            } else {
                                write_it!(
                                    preamble,
                                    "{field_name} = {field_fn}({field_pos}, {field_name});\n"
                                );
                            }
                        }
                        TypeDef::Option(option_def) => {
                            let option_field_name = get_struct_field_name(field).to_string();
                            let field_fn = option_def.deser_name(self.schema);
                            write_it!(
                                preamble,
                                "var {option_field_name} = {field_fn}({field_pos});\n"
                            );
                            if index == 0 {
                                write_it!(
                                    preamble,
                                    "var {field_name} = {option_field_name} === null ? [] : [{option_field_name}];\n"
                                );
                            } else {
                                write_it!(
                                    preamble,
                                    "if ({option_field_name} !== null) {field_name}.push({option_field_name});\n"
                                );
                            }
                        }
                        _ => panic!("Cannot append: `{}::{}`", struct_def.name(), field.name()),
                    }
                }
            }

            (field_name.clone(), Some(preamble), StructFieldPosition::AfterAsParent)
        } else if field.estree.from_span {
            // Derive value from `sourceText.slice(start, end)` instead of deserializing.
            // Field must be `Str`, `Ident`, `&str`, or `Option` containing one of those types.
            let (inner_type, prefix) = if let TypeDef::Option(option_def) = field_type {
                let inner_type = option_def.inner_type(self.schema);
                let (none_condition, _) =
                    get_option_none_condition_and_offset(option_def, inner_type, field_offset);
                (inner_type, format!("({none_condition}) ? null : "))
            } else {
                (field_type, String::new())
            };

            if inner_type.as_primitive().is_none_or(|primitive_def| {
                !matches!(primitive_def.name(), "Str" | "Ident" | "&str")
            }) {
                panic!(
                    "`#[estree(from_span)]` can only be on a field of type `Str`, `Ident`, `&str`, or `Option` containing one of those types: `{}::{}`",
                    struct_def.name(),
                    field.name(),
                );
            }

            // Check that struct has a `span: Span` field, and that it is flattened, so `start` and `end` are available
            assert!(
                struct_def.fields.iter().any(|field| {
                    field.type_id == self.span_type_id
                        && field.name() == "span"
                        && should_flatten_field(field, self.schema)
                }),
                "`#[estree(from_span)]` can only be used on a field of a struct with a flattened `span: Span` field: `{}::{}`",
                struct_def.name(),
                field.name(),
            );

            self.dependent_field_names.insert("start".to_string());
            self.dependent_field_names.insert("end".to_string());

            // String, so assign after creating object (see `StructFieldPosition::After`)
            let value = format!("{prefix}STATE.sourceText.slice(start, end)");
            (value, None, StructFieldPosition::After)
        } else if let Some(converter_name) = &field.estree.via {
            let converter = self.schema.meta_by_name(converter_name);
            self.apply_converter(converter, struct_def, struct_offset).unwrap()
        } else {
            generate_deser_expr(
                field_type,
                PosExpr::Offset(field_offset),
                false,
                self.enum_payloads,
                self.schema,
            )
        };

        self.fields.insert(field_name, StructFieldValue { value, preamble, deser_type, position });
    }

    fn generate_struct_field_added(
        &mut self,
        struct_def: &StructDef,
        field_name: &str,
        converter_name: &str,
        struct_offset: u32,
        mut deser_type: DeserializerType,
    ) {
        let converter = self.schema.meta_by_name(converter_name);

        if converter.estree.is_js {
            deser_type = DeserializerType::JsOnly;
        } else if converter.estree.is_ts {
            deser_type = DeserializerType::TsOnly;
        }

        let (value, preamble, position) =
            self.apply_converter(converter, struct_def, struct_offset).unwrap();
        self.fields.insert(
            field_name.to_string(),
            StructFieldValue { value, preamble, deser_type, position },
        );
    }

    /// Get `raw_deser` for converter and replace `THIS`, `POS`, `POS_OFFSET`, `DESER` and
    /// `SOURCE_TEXT` within it.
    ///
    /// Returns value, preamble (code which must run before calculating value),
    /// and position of value.
    ///
    /// Returns `None` if converter is not annotated `#[estree(raw_deser = "...")]`.
    fn apply_converter(
        &mut self,
        converter: &MetaType,
        struct_def: &StructDef,
        struct_offset: u32,
    ) -> Option<(String, Option<String>, StructFieldPosition)> {
        let raw_deser = converter.estree.raw_deser.as_deref()?;
        // If value contains a function call or a branch, converter calculates it in its preamble
        let position = if converter.estree.raw_deser_inline {
            StructFieldPosition::Inline
        } else {
            StructFieldPosition::AfterAsParent
        };

        let value =
            DISCRIMINANT_REGEX.replace_all(raw_deser, DiscriminantReplacer::new(self.schema));
        let value = THIS_REGEX.replace_all(&value, ThisReplacer::new(self));
        // Resolve `POS_OFFSET` / `POS` before `DESER`,
        // so `DESER_REGEX` sees normalized position args
        let value = POS_OFFSET_REGEX.replace_all(
            &value,
            PosOffsetReplacer::new(self.schema, Some(struct_def), struct_offset),
        );
        let value = POS_REGEX.replace_all(&value, PosReplacer::new(struct_offset));
        let mut deser_replacer = DeserReplacer::new(self.enum_payloads, self.schema);
        let value = DESER_REGEX.replace_all(&value, deser_replacer.by_ref());
        let value = value.cow_replace("SOURCE_TEXT", "STATE.sourceText");

        let value = value.trim();
        let (value, preamble) = match value.rsplit_once('\n') {
            Some((preamble, value)) => (value, Some(preamble.to_string())),
            None => (value, None),
        };
        let preamble = deser_replacer.prepend_preamble(preamble);
        Some((value.trim().to_string(), preamble, position))
    }
}

/// Returns `true` if a value of type `type_def` can never contain a node.
///
/// Such a value has no `parent` field to set, so it can be deserialized before the node which
/// contains it is created, and inlined into that node's object literal.
///
/// Primitives, fieldless enums, and structs which have no `type` field and contain only such values,
/// or are serialized by converters which are marked `raw_deser_inline`.
fn is_parent_free(type_def: &TypeDef, schema: &Schema) -> bool {
    let is_inline_converter =
        |converter_name: &str| schema.meta_by_name(converter_name).estree.raw_deser_inline;

    match type_def.innermost_type(schema) {
        TypeDef::Primitive(_) => true,
        TypeDef::Enum(enum_def) => enum_def.is_fieldless(),
        TypeDef::Struct(struct_def) => {
            if !struct_def.estree.no_type {
                return false;
            }
            if let Some(converter_name) = &struct_def.estree.via {
                return is_inline_converter(converter_name);
            }
            struct_def.fields.iter().filter(|field| !should_skip_field(field, schema)).all(
                |field| {
                    if get_struct_field_name(field) == "type" {
                        false
                    } else if let Some(converter_name) = &field.estree.via {
                        is_inline_converter(converter_name)
                    } else {
                        field.estree.from_span || is_parent_free(field.type_def(schema), schema)
                    }
                },
            ) && struct_def.estree.add_fields.iter().all(|(field_name, converter_name)| {
                field_name != "type" && is_inline_converter(converter_name)
            })
        }
        _ => false,
    }
}

/// Generate deserialize function for an enum.
fn generate_enum(
    enum_def: &EnumDef,
    code: &mut String,
    enum_payloads: &FieldlessEnums,
    estree_derive_id: DeriveId,
    schema: &Schema,
) {
    if !enum_def.generates_derive(estree_derive_id) || enum_def.estree.skip {
        return;
    }

    // Inlined at call sites as a lookup in `ENUM_PAYLOADS`
    if enum_payloads.get(enum_def).is_some() {
        return;
    }

    let fn_name = enum_def.deser_name(schema);
    let payload_offset = enum_def.layout_64().align;

    let body = if let Some(converter_name) = &enum_def.estree.via {
        apply_converter_for_enum(converter_name, 0, enum_payloads, schema).map(|body| ("pos", body))
    } else {
        None
    };

    let (param, body) = body.unwrap_or_else(|| {
        let mut variants = enum_def
            .all_variants(schema)
            .filter(|variant| !should_skip_enum_variant(variant))
            .collect::<Vec<_>>();
        variants.sort_by_key(|variant| variant.discriminant);

        // Hoist the single pointer load before the switch when every variant is a `Box` / `Pointer`,
        // avoiding repeated pointer loads across multiple switch arms.
        // The function's param is then `enumPos`, and the pointer is loaded into `pos`, so in all
        // switch arms (including `POS` in converters for the variants) `pos` is the position of
        // the boxed value.
        let all_boxed = variants.len() >= 2
            && variants.iter().all(|variant| {
                variant.field_type(schema).is_some_and(|ty| boxed_inner_type(ty, schema).is_some())
            });

        let mut switch_cases = String::new();
        for variant in variants {
            write_it!(switch_cases, "case {}: ", variant.discriminant);

            if let Some(converter_name) = &variant.estree.via {
                let offset = if all_boxed { 0 } else { payload_offset };
                let ret = apply_converter_for_enum(converter_name, offset, enum_payloads, schema)
                    .unwrap();
                switch_cases.push_str(&ret);
            } else if let Some(variant_type) = variant.field_type(schema) {
                let (deser, _, _) = if all_boxed {
                    let inner_type = boxed_inner_type(variant_type, schema).unwrap();
                    generate_deser_expr(
                        inner_type,
                        PosExpr::Offset(0),
                        false,
                        enum_payloads,
                        schema,
                    )
                } else {
                    generate_deser_expr(
                        variant_type,
                        PosExpr::Offset(payload_offset),
                        false,
                        enum_payloads,
                        schema,
                    )
                };
                write_it!(switch_cases, "return {deser};");
            } else {
                write_it!(
                    switch_cases,
                    "return '{}';",
                    get_fieldless_variant_value(enum_def, variant)
                );
            }
        }

        let (param, prelude) = if all_boxed {
            assert!(payload_offset.is_multiple_of(4));
            let ptr_offset32 = payload_offset >> 2;
            ("enumPos", format!("var pos = STATE.int32[(enumPos >> 2) + {ptr_offset32}];"))
        } else {
            ("pos", String::new())
        };

        let body = format!(
            "
            {prelude}
            switch(STATE.uint8[{param}]) {{
                {switch_cases}
                default: return null;
            }}
            "
        );
        (param, body)
    });

    #[rustfmt::skip]
    write_it!(code, "
        const {fn_name} = ({param}) => {{
            {body}
        }};
    ");
}

/// Matches JS expressions which are constant primitive values:
/// - Literals `true`, `false`, `null`, decimal numbers, and single- or double-quoted strings.
/// - Read-only globals `undefined`, `NaN`, and `Infinity`.
///
/// Values in `ENUM_PAYLOADS` are evaluated once, when the module is loaded, and shared by
/// every lookup. So they can't be objects, can't depend on `pos`, and can't refer
/// to other variables, which may not be initialized yet, or may change between lookups.
static PRIMITIVE_LITERAL_REGEX: Lazy<Regex> = lazy_regex!(
    r#"(?x)^(?:
        true | false | null | undefined | NaN | Infinity
        | -?[0-9]+(?:\.[0-9]+)?
        | '(?:[^'\\\n]|\\.)*'
        | "(?:[^"\\\n]|\\.)*"
    )$"#
);

/// Values of fieldless enums' variants, which form the `ENUM_PAYLOADS` array in generated code.
///
/// Each enum has a contiguous range in the array, indexed by discriminant.
/// Deserializing one of these enums is a lookup in the array at `offset + discriminant`,
/// where `offset` is where the enum's range starts.
/// e.g. `ENUM_PAYLOADS[STATE.uint8[pos + 12] + 22]`.
/// The lookup is inlined at call sites, so these enums have no deserializer functions.
///
/// Discriminants which have no variant (or whose variant is skipped) get `null`.
///
/// `Option`s of these enums are deserialized the same way. The enum's range includes a `null`
/// slot for `None`. See [`FieldlessEnum::option_mask`].
///
/// Fieldless enums which have a converter, or a variant with a converter whose `raw_deser`
/// is not a primitive literal (see [`PRIMITIVE_LITERAL_REGEX`]), are not included.
/// They get a deserializer function containing a `switch`, like enums with fields.
struct FieldlessEnums {
    /// Contents of `ENUM_PAYLOADS` array (JS expressions)
    values: Vec<String>,
    /// Enums in `ENUM_PAYLOADS`, keyed by the enum's `TypeId`
    enums: FxHashMap<TypeId, FieldlessEnum>,
}

impl FieldlessEnums {
    /// Collect values of fieldless enums' variants.
    fn new(estree_derive_id: DeriveId, schema: &Schema) -> Self {
        let mut values = vec![];
        let mut enums = FxHashMap::default();

        for enum_def in schema.enums() {
            if !enum_def.is_fieldless()
                || !enum_def.generates_derive(estree_derive_id)
                || enum_def.estree.skip
                || enum_def.estree.via.is_some()
            {
                continue;
            }

            let Some(enum_values) = get_fieldless_enum_values(enum_def, schema) else { continue };
            let Some(max_discriminant) =
                enum_values.iter().map(|&(discriminant, _)| discriminant).max()
            else {
                continue;
            };
            let mut len = max_discriminant + 1;

            // If `Option<Enum>` exists, add a slot for `None` to the enum's range.
            // `None` is represented by a value which no variant uses (the niche).
            // Find the smallest mask (`2^n - 1`) which covers all discriminants, and maps
            // that value to a slot no variant uses, and extend the range to include that slot.
            // If the `None` value is already within that range, the mask isn't needed
            // (e.g. discriminants 0, 1, `None` value 2).
            let mut option_mask = None;
            if enum_def.containers.option_id.is_some() {
                let niche = enum_def.layout_64().niche.as_ref().unwrap();
                let none_value = usize::try_from(niche.value()).unwrap();

                let mut mask = len.next_power_of_two() - 1;
                let mut none_value_masked;
                loop {
                    none_value_masked = none_value & mask;
                    if !enum_values
                        .iter()
                        .any(|&(discriminant, _)| discriminant == none_value_masked)
                    {
                        break;
                    }
                    mask = mask * 2 + 1;
                }

                len = max(len, none_value_masked + 1);
                if none_value > mask {
                    option_mask = Some(mask);
                }
            }

            let offset = values.len();
            values.resize(offset + len, "null".to_string());
            for (discriminant, value) in enum_values {
                values[offset + discriminant] = value;
            }
            enums.insert(enum_def.id, FieldlessEnum { offset, option_mask });
        }

        Self { values, enums }
    }

    /// Get details of a fieldless enum in `ENUM_PAYLOADS`.
    ///
    /// Returns `None` if enum is not in `ENUM_PAYLOADS`.
    fn get(&self, enum_def: &EnumDef) -> Option<FieldlessEnum> {
        self.enums.get(&enum_def.id).copied()
    }

    /// Get details of the fieldless enum in `ENUM_PAYLOADS` which an `Option` contains.
    ///
    /// Returns `None` if `Option` does not contain an enum which is in `ENUM_PAYLOADS`.
    fn get_option_inner(&self, option_def: &OptionDef, schema: &Schema) -> Option<FieldlessEnum> {
        self.get(option_def.inner_type(schema).as_enum()?)
    }
}

/// A fieldless enum in `ENUM_PAYLOADS`.
#[derive(Clone, Copy)]
struct FieldlessEnum {
    /// Offset of enum's range in `ENUM_PAYLOADS`
    offset: usize,
    /// Mask applied to discriminant when deserializing `Option<Enum>`, to map `None` to a `null`
    /// slot in enum's range. `None` if no mask is required.
    option_mask: Option<usize>,
}

impl FieldlessEnum {
    /// Generate expression which looks up the value for discriminant at `pos` in `ENUM_PAYLOADS`,
    /// applying `mask` to discriminant first, if provided.
    fn lookup_expr(self, pos: PosExpr<'_>, mask: Option<usize>) -> String {
        let mut index = format!("STATE.uint8[{}]", pos.pos());
        if let Some(mask) = mask {
            index = format!("({index} & {mask})");
        }
        if self.offset != 0 {
            write_it!(index, " + {}", self.offset);
        }
        format!("ENUM_PAYLOADS[{index}]")
    }
}

/// Get values of a fieldless enum's variants as JS expressions, paired with their discriminants.
///
/// Returns `None` if any variant has a converter whose `raw_deser` is not a primitive literal
/// (see [`PRIMITIVE_LITERAL_REGEX`]).
fn get_fieldless_enum_values(enum_def: &EnumDef, schema: &Schema) -> Option<Vec<(usize, String)>> {
    enum_def
        .all_variants(schema)
        .filter(|variant| !should_skip_enum_variant(variant))
        .map(|variant| {
            let value = if let Some(converter_name) = &variant.estree.via {
                let raw_deser = schema.meta_by_name(converter_name).estree.raw_deser.as_deref()?;
                let raw_deser = raw_deser.trim();
                if !PRIMITIVE_LITERAL_REGEX.is_match(raw_deser) {
                    return None;
                }
                raw_deser.to_string()
            } else {
                format!("'{}'", get_fieldless_variant_value(enum_def, variant))
            };
            Some((usize::from(variant.discriminant), value))
        })
        .collect()
}

/// Generate deserialize function for a primitive.
fn generate_primitive(primitive_def: &PrimitiveDef, code: &mut String, schema: &Schema) {
    // Inlined directly at call sites
    if InlinedPrimitive::from_def(primitive_def, schema).is_some() {
        return;
    }

    #[expect(clippy::match_same_arms)]
    let ret = match primitive_def.name() {
        // Reuse deserializer for `&str`
        "Str" | "Ident" => return,
        // Dummy type
        "PointerAlign" | "NodeIdCounter" => return,
        // Will be approximate if larger than `Number.MAX_SAFE_INTEGER`
        #[rustfmt::skip]
        "u64" => "
            var { int32 } = STATE,
                pos32 = pos >> 2;
            return (int32[pos32] >>> 0)
                + (int32[pos32 + 1] >>> 0) * /* 2^32 */ 4294967296;
        ",
        // Will be approximate if larger than `Number.MAX_SAFE_INTEGER`
        #[rustfmt::skip]
        "u128" => "
            var { int32 } = STATE,
                pos32 = pos >> 2;
            return (int32[pos32] >>> 0)
                + (int32[pos32 + 1] >>> 0) * /* 2^32 */ 4294967296
                + (int32[pos32 + 2] >>> 0) * /* 2^64 */ 18446744073709551616
                + (int32[pos32 + 3] >>> 0) * /* 2^96 */ 79228162514264337593543950336;
        ",
        "&str" => {
            // Slow path is in a separate function, to keep the fast path small,
            // so V8 can inline it into callers
            #[rustfmt::skip]
            write_it!(code, "
                const deserializeStrSlow = (pos) => {{
                    {STR_SLOW_DESERIALIZER_BODY}
                }};
            ");
            STR_DESERIALIZER_BODY
        }
        "JSStr" => {
            // Slow path is in a separate function, as for `&str`.
            // If string contains no lone surrogates, it's valid UTF-8, so use `&str`'s slow path.
            #[rustfmt::skip]
            write_it!(code, "
                const deserializeJSStrSlow = (pos) => {{
                    var {{ uint8 }} = STATE;
                    if (uint8[(pos + 12) | 0] === 0) return deserializeStrSlow(pos);
                    var {{ int32 }} = STATE;
                    {WTF8_DESERIALIZER_BODY}
                }};
            ");
            JS_STR_DESERIALIZER_BODY
        }
        // Reuse deserializers for zeroed and atomic types
        type_name if type_name.starts_with("NonZero") => return,
        type_name if type_name.starts_with("Atomic") => return,
        type_name => panic!("Cannot generate deserializer for primitive `{type_name}`"),
    };

    let fn_name = primitive_def.deser_name(schema);

    #[rustfmt::skip]
    write_it!(code, "
        const {fn_name} = (pos) => {{
            {ret}
        }};
    ");
}

/// Body of `deserializeStr` (fast path).
///
/// Source text is towards the end of the buffer, and all other strings are before it.
/// Rust side moves strings in source text which contain non-ASCII characters to earlier
/// in the arena, so all strings that point to within the source text are ASCII.
///
/// Subtracting `sourceStartPos` cannot overflow `int32`, and `| 0` removes TurboFan's
/// overflow check (see `generate_deser_expr`).
static STR_DESERIALIZER_BODY: &str = "
    var { int32 } = STATE,
        pos32 = pos >> 2,
        offset = (int32[pos32] - STATE.sourceStartPos) | 0;

    // String which starts at or after start of source text is within source text, and all ASCII.
    // So slice it from `sourceTextLatin`.
    if (offset >= 0) return STATE.sourceTextLatin.substr(offset, int32[pos32 + 2]);

    return deserializeStrSlow(pos);
";

/// Body of `deserializeJSStr` (fast path). Same fast path as `deserializeStr`.
static JS_STR_DESERIALIZER_BODY: &str = "
    var { int32 } = STATE,
        pos32 = pos >> 2,
        offset = (int32[pos32] - STATE.sourceStartPos) | 0;

    // String which starts at or after start of source text is within source text, and all ASCII.
    // So slice it from `sourceTextLatin`.
    if (offset >= 0) return STATE.sourceTextLatin.substr(offset, int32[pos32 + 2]);

    return deserializeJSStrSlow(pos);
";

/// Body of `deserializeStrSlow`, for strings which are not in source text.
/// `pos` is position of the string (`&str`, `Str`, `Ident` or `JSStr`). It reads the string's
/// pointer and length from there.
static STR_SLOW_DESERIALIZER_BODY: &str = "
    var { int32, uint8 } = STATE,
        pos32 = pos >> 2,
        len = int32[pos32 + 2];

    pos = int32[pos32];

    // `STRING_DECODE_CROSSOVER` is the length above which `utf8Slice` is faster than the loop below
    // plus `fromCharCode`. `utf8Slice` has a high fixed cost (it calls into C++), but is cheap
    // per byte. The loop is the opposite.
    //
    // The value was chosen with a microbenchmark which replays every string which takes this
    // slow path when parsing the T3 Code repo (8,662 files), on Apple Silicon with Node.js 26:
    // - For all-ASCII strings, the loop and `utf8Slice` cost the same at about 31 bytes.
    // - About 5% of strings which the loop scans contain non-ASCII bytes. They fall through
    //   to `utf8Slice`, so pay for both. That moves the optimum down to about 30.
    // - All values from 24 to 48 performed the same, within noise. 16 and 64 were slower.
    //
    // Strings which start before `nonAsciiStrsEndPos` are copies of strings from source text
    // which contain non-ASCII characters. Don't check their bytes, as they'd fail the check.
    // Use `utf8Slice` for them instead (below).
    if (len <= STRING_DECODE_CROSSOVER && pos >= STATE.nonAsciiStrsEndPos) {
        // Use `fromCharCode.apply` with a temp array of correct length.
        // Copy bytes into temp array, and combine them with `|` to check for non-ASCII bytes
        // once at the end. If any byte is non-ASCII, use `utf8Slice`.
        //
        // This loop is byte-by-byte, because strings outside source text contain arbitrary AST data
        // or uninitialized bytes before/after them, so checking several bytes at a time would often
        // produce false positives.
        //
        // Empty strings in the AST are in source text, so they take the fast path, and don't get here.
        // An empty string created after parsing (e.g. in an error) can. For it, the loop doesn't run,
        // and `fromCharCode.apply` is called with an empty array, which returns an empty string.
        // So this can't read bytes outside of the committed region of the buffer.
        //
        // `len = arr.length` is a no-op - always `STRING_DECODE_ARRAYS[len].length === len`.
        // But bounding the loop with `arr.length` gives that to V8 as a static fact,
        // and allows it to remove the bounds checks on assignments to `arr[i]` in the loop.
        var arr = STRING_DECODE_ARRAYS[len],
            bits = 0,
            i = 0;
        len = arr.length;
        for (; i < len; i++) {
            bits |= arr[i] = uint8[(pos + i) | 0];
        }

        // If all ASCII, call `fromCharCode` with temp array
        if (bits < 128) return fromCharCode.apply(null, arr);
    }

    // Fall back to `utf8Slice` for strings longer than 30 bytes, or containing non-ASCII bytes
    // (including copies of strings from source text)
    return utf8Slice.call(uint8, pos, (pos + len) | 0);
";

/// Decode canonical WTF-8 into a JavaScript string, including lone surrogates.
/// The caller provides `uint8`, `int32`, and the address of a `JSStr` in `pos`.
/// UTF-8 values use the existing string decoder before reaching this slow path.
pub(super) static WTF8_DESERIALIZER_BODY: &str = "
    var pos32 = pos >> 2,
        len = int32[pos32 + 2];
    pos = int32[pos32];
    var end = (pos + len) | 0,
        out = '';
    while (pos < end) {
        var first = uint8[pos++],
            codePoint;
        if (first < 0x80) {
            codePoint = first;
        } else if (first < 0xE0) {
            codePoint = ((first & 0x1F) << 6) | (uint8[pos++] & 0x3F);
        } else if (first < 0xF0) {
            codePoint = ((first & 0x0F) << 12)
                | ((uint8[pos++] & 0x3F) << 6) | (uint8[pos++] & 0x3F);
        } else {
            codePoint = ((first & 7) << 18) | ((uint8[pos++] & 0x3F) << 12)
                | ((uint8[pos++] & 0x3F) << 6) | (uint8[pos++] & 0x3F);
        }
        // Unlike UTF-8 decoders, `fromCodePoint` preserves surrogate code points
        out += String.fromCodePoint(codePoint);
    }
    return out;
";

/// Generate deserialize function for an `Option`.
fn generate_option(
    option_def: &OptionDef,
    code: &mut String,
    enum_payloads: &FieldlessEnums,
    estree_derive_id: DeriveId,
    schema: &Schema,
) {
    let inner_type = option_def.inner_type(schema);
    if should_skip_innermost_type(inner_type, estree_derive_id, schema) {
        return;
    }

    // Inlined at call sites as a lookup in `ENUM_PAYLOADS`
    if enum_payloads.get_option_inner(option_def, schema).is_some() {
        return;
    }

    let fn_name = option_def.deser_name(schema);

    // `Option`s of strings have a hand-written deserializer.
    //
    // `None` is a null pointer. Check for it first, and then use the same fast path as
    // `deserializeStr`, reading the string's pointer only once.
    //
    // Subtracting `sourceStartPos` cannot overflow `int32`, and `| 0` removes TurboFan's
    // overflow check (see `generate_deser_expr`).
    if let TypeDef::Primitive(primitive_def) = inner_type
        && matches!(primitive_def.name(), "&str" | "Str" | "Ident" | "JSStr")
    {
        assert_option_none_is_null_pointer(option_def, inner_type, &fn_name);

        let slow_deser_fn = if primitive_def.name() == "JSStr" {
            "deserializeJSStrSlow"
        } else {
            "deserializeStrSlow"
        };

        #[rustfmt::skip]
        write_it!(code, "
            const {fn_name} = (pos) => {{
                var {{ int32 }} = STATE,
                    pos32 = pos >> 2,
                    offset = int32[pos32];

                if (offset === 0) return null;

                // String which starts at or after start of source text is within source text,
                // and all ASCII. So slice it from `sourceTextLatin`.
                offset = (offset - STATE.sourceStartPos) | 0;
                return offset >= 0
                    ? STATE.sourceTextLatin.substr(offset, int32[pos32 + 2])
                    : {slow_deser_fn}(pos);
            }};
        ");

        return;
    }

    // `Option`s of `Box`es and `Pointer`s. `None` is a null pointer.
    // Read the pointer only once, and deserialize the boxed value from it.
    if let Some(boxed_type) = boxed_inner_type(inner_type, schema) {
        assert_option_none_is_null_pointer(option_def, inner_type, &fn_name);

        let (inner_deser, preamble, _) =
            generate_deser_expr(boxed_type, PosExpr::Offset(0), false, enum_payloads, schema);
        assert!(preamble.is_none(), "`{fn_name}` cannot have a preamble");

        #[rustfmt::skip]
        write_it!(code, "
            const {fn_name} = (pos) => {{
                pos = STATE.int32[pos >> 2];
                return pos === 0 ? null : {inner_deser};
            }};
        ");

        return;
    }

    let (none_condition, payload_offset) =
        get_option_none_condition_and_offset(option_def, inner_type, 0);
    let (inner_deser, _, _) = generate_deser_expr(
        inner_type,
        PosExpr::Offset(payload_offset),
        false,
        enum_payloads,
        schema,
    );

    #[rustfmt::skip]
    write_it!(code, "
        const {fn_name} = (pos) => {{
            return ({none_condition}) ? null : {inner_deser};
        }};
    ");
}

/// Assert that `None` of an `Option` is a null pointer at start of the `Option`.
///
/// Hand-written `Option` deserializers rely on this.
fn assert_option_none_is_null_pointer(option_def: &OptionDef, inner_type: &TypeDef, fn_name: &str) {
    let inner_layout = inner_type.layout_64();
    let niche = inner_layout.niche.as_ref().unwrap();
    assert!(
        option_def.layout_64().size == inner_layout.size && niche.is_pointer && niche.offset == 0,
        "`{fn_name}` assumes `None` is a null pointer at start of `Option`",
    );
}

/// Get condition for `Option`'s `None` value and offset of `Option`'s payload.
fn get_option_none_condition_and_offset(
    option_def: &OptionDef,
    inner_type: &TypeDef,
    offset: u32,
) -> (String, u32) {
    let inner_layout = inner_type.layout_64();

    if option_def.layout_64().size == inner_layout.size {
        let niche = inner_layout.niche.clone().unwrap();
        let niche_offset = offset + niche.offset;
        let none_condition = match niche.size {
            1 => format!("STATE.uint8[{}] === {}", pos_offset(niche_offset), niche.value()),
            // 2 => format!("uint16[{}] === {}", pos_offset_shift(offset, 1), niche.value()),
            4 => {
                format!("STATE.int32[{}] === {}", pos_offset_shift(niche_offset, 2), niche.value())
            }
            8 if niche.is_pointer => {
                // `None` is a null pointer. Checking the bottom 32 bits of the pointer are 0
                // is sufficient, because a non-null pointer never has its bottom 32 bits all 0:
                //
                // - Raw transfer buffer is aligned on 4 GiB, so the bottom 32 bits of a pointer
                //   into the buffer are its offset within the buffer. Fixed-size allocators
                //   never allocate in the first `MIN_CHUNK_START_OFFSET` bytes of the buffer,
                //   and source text never starts there either. So the offset is never 0.
                //
                // - Pointers outside the buffer can only be dangling pointers in empty `Vec`s.
                //   Dangling pointers are small non-zero values e.g. `align_of::<T>()` for an empty
                //   `Vec<T>`. Strings are always in the buffer, even empty ones.
                assert_eq!(niche.value(), 0);
                format!("STATE.int32[{}] === 0", pos_offset_shift(niche_offset, 2))
            }
            8 => {
                let value = niche.value();
                format!(
                    "STATE.int32[{}] === {} && STATE.int32[{}] === {}",
                    pos_offset_shift(niche_offset, 2),
                    value & u128::from(u32::MAX),
                    pos_offset_shift(niche_offset + 4, 2),
                    value >> 32,
                )
            }
            size => panic!("Invalid niche size: {size}"),
        };
        (none_condition, offset)
    } else {
        (format!("STATE.uint8[{}] === 0", pos_offset(offset)), offset + inner_layout.align)
    }
}

/// Generate deserialize function for a `Vec`.
///
/// Elements are pushed onto `arr` if it is provided, or onto a new array otherwise.
fn generate_vec(
    vec_def: &VecDef,
    code: &mut String,
    is_concat_target: bool,
    enum_payloads: &FieldlessEnums,
    estree_derive_id: DeriveId,
    schema: &Schema,
) {
    let inner_type = vec_def.inner_type(schema);
    if should_skip_innermost_type(inner_type, estree_derive_id, schema) {
        return;
    }

    let fn_name = vec_def.deser_name(schema);
    let (inner_deser, _, _) =
        generate_deser_expr(inner_type, PosExpr::Offset(0), false, enum_payloads, schema);
    let inner_type_size = inner_type.layout_64().size;

    let ptr_pos32 = pos32_offset(VEC_PTR_FIELD_OFFSET);
    let len_pos32 = pos32_offset(VEC_LEN_FIELD_OFFSET);

    // `| 0` on calculations involving `i` removes TurboFan's overflow checks on them
    // (see `pos_offset`). TurboFan can't always prove that incrementing `i` can't overflow.
    // e.g. in concat target, `i` may start from `arr.length`, which it only knows is a `u32`.
    if is_concat_target {
        #[rustfmt::skip]
        write_it!(code, "
            const {fn_name} = (pos, arr) => {{
                var {{ int32 }} = STATE,
                    pos32 = pos >> 2,
                    len = int32[{len_pos32}];
                if (len === 0) return arr === undefined ? [] : arr;
                pos = int32[{ptr_pos32}];
                var i = 0;
                if (arr === undefined || arr.length === 0) {{
                    arr = Array(len);
                }} else {{
                    i = arr.length;
                    arr.length = (i + len) | 0;
                }}
                var end = (i + len) | 0;
                for (; i < end; i = (i + 1) | 0) {{
                    arr[i] = {inner_deser};
                    pos = (pos + {inner_type_size}) | 0;
                }}
                return arr;
            }};
        ");
    } else {
        #[rustfmt::skip]
        write_it!(code, "
            const {fn_name} = (pos) => {{
                var {{ int32 }} = STATE,
                    pos32 = pos >> 2,
                    len = int32[{len_pos32}];
                if (len === 0) return [];
                pos = int32[{ptr_pos32}];
                var arr = Array(len);
                for (var i = 0; i < len; i = (i + 1) | 0) {{
                    arr[i] = {inner_deser};
                    pos = (pos + {inner_type_size}) | 0;
                }}
                return arr;
            }};
        ");
    }
}

/// Byte position expression in generated deserializer JS.
#[derive(Clone, Copy)]
enum PosExpr<'a> {
    /// `((pos + offset) | 0)` (or `pos` when `offset == 0`). See [`pos_offset`].
    Offset(u32),
    /// Arbitrary JS expression evaluating to a byte offset.
    Expr(&'a str),
}

impl<'a> PosExpr<'a> {
    /// Generate byte position expression.
    fn pos(self) -> Cow<'a, str> {
        match self {
            Self::Offset(offset) => pos_offset(offset),
            Self::Expr(expr) => Cow::Borrowed(expr),
        }
    }

    /// Generate right-shifted index expression for a typed-array view.
    ///
    /// * `Offset(offset)`: folds aligned constant offsets before shifting (e.g. `(pos >> 2) + 2`).
    /// * `Expr(expr)`: `({expr}) >> {shift}`.
    fn pos_shifted(self, shift: u32) -> Cow<'static, str> {
        match self {
            Self::Offset(offset) => {
                assert!(
                    offset.is_multiple_of(1 << shift),
                    "Unaligned offset {offset} for shift {shift}",
                );
                pos_offset_shift(offset, shift)
            }
            Self::Expr(expr) => format_cow!("({expr}) >> {shift}"),
        }
    }
}

/// Primitives whose deserializers are inlined directly at call sites instead of emitting helpers.
#[derive(Clone, Copy)]
enum InlinedPrimitive {
    Bool,
    U8,
    U32,
    I32,
    F64,
}

impl InlinedPrimitive {
    fn from_def(primitive_def: &PrimitiveDef, schema: &Schema) -> Option<Self> {
        match primitive_def.plain_name(schema).as_ref() {
            "Bool" => Some(Self::Bool),
            "U8" => Some(Self::U8),
            "U32" => Some(Self::U32),
            "I32" => Some(Self::I32),
            "F64" => Some(Self::F64),
            _ => None,
        }
    }
}

/// Return the inner type if `type_def` is a `Box` or `Pointer`.
fn boxed_inner_type<'s>(type_def: &'s TypeDef, schema: &'s Schema) -> Option<&'s TypeDef> {
    match type_def {
        TypeDef::Box(box_def) => Some(box_def.inner_type(schema)),
        TypeDef::Pointer(ptr_def) => Some(ptr_def.inner_type(schema)),
        _ => None,
    }
}

/// Check whether `type_def` is inlined directly at call sites rather than emitting a helper function.
fn is_inlined_type(type_def: &TypeDef, enum_payloads: &FieldlessEnums, schema: &Schema) -> bool {
    match type_def {
        TypeDef::Primitive(primitive_def) => {
            InlinedPrimitive::from_def(primitive_def, schema).is_some()
        }
        TypeDef::Enum(enum_def) => enum_payloads.get(enum_def).is_some(),
        TypeDef::Option(option_def) => enum_payloads.get_option_inner(option_def, schema).is_some(),
        TypeDef::Box(_) | TypeDef::Pointer(_) => true,
        TypeDef::Cell(cell_def) => {
            is_inlined_type(cell_def.inner_type(schema), enum_payloads, schema)
        }
        _ => false,
    }
}

/// Generate a JS expression to deserialize `type_def` at `pos`.
///
/// Trivial types (`bool`, `u8`, `u32`, `i32`, `f64`, fieldless enums in `ENUM_PAYLOADS` and
/// `Option`s of them, `Box`, `Pointer`, and `Cell` wrappers around them) are deserialized inline.
/// Other types call a dedicated deserializer function.
///
/// Strings (`&str`, `Str`, `Ident` and `JSStr`) are deserialized with the fast path of
/// `deserializeStr` / `deserializeJSStr` inlined. That requires a preamble (code which must run
/// before the expression), which is returned along with the expression.
///
/// If `minimal_preamble` is `false`, preamble calculates values used by the expression,
/// so must run immediately before the expression.
/// If `minimal_preamble` is `true`, preamble only declares variables, and the expression calculates
/// their values itself. So preamble can go anywhere in the function.
///
/// Also returns where the value should be calculated if it's a struct field:
///
/// - `Inline`: Values read directly from the buffer, without a function call. Only `bool`, `u8`,
///   `u32`, `i32`, `f64`, fieldless enums in `ENUM_PAYLOADS` and `Option`s of them
///   (and `Box`, `Pointer` and `Cell` wrappers around them).
/// - `After`: Strings, and types containing them (e.g. `Option<Str>`).
/// - `Before`: Other values which can't contain a node.
/// - `AfterAsParent`: Values which can contain a node.
///
/// See [`StructFieldPosition`] and [`FieldlessEnums`].
///
/// Returned expressions are parenthesized when needed so they are safe in any expression context.
fn generate_deser_expr(
    type_def: &TypeDef,
    pos: PosExpr<'_>,
    minimal_preamble: bool,
    enum_payloads: &FieldlessEnums,
    schema: &Schema,
) -> (String, Option<String>, StructFieldPosition) {
    if let Some(inner_type) = boxed_inner_type(type_def, schema) {
        let ptr = format!("STATE.int32[{}]", pos.pos_shifted(2));
        return generate_deser_expr(
            inner_type,
            PosExpr::Expr(&ptr),
            minimal_preamble,
            enum_payloads,
            schema,
        );
    }

    match type_def {
        TypeDef::Primitive(primitive_def)
            if let Some(kind) = InlinedPrimitive::from_def(primitive_def, schema) =>
        {
            let expr = match kind {
                InlinedPrimitive::Bool => format!("(STATE.uint8[{}] !== 0)", pos.pos()),
                InlinedPrimitive::U8 => format!("STATE.uint8[{}]", pos.pos()),
                InlinedPrimitive::U32 => format!("(STATE.int32[{}] >>> 0)", pos.pos_shifted(2)),
                InlinedPrimitive::I32 => format!("STATE.int32[{}]", pos.pos_shifted(2)),
                InlinedPrimitive::F64 => format!("STATE.float64[{}]", pos.pos_shifted(3)),
            };
            (expr, None, StructFieldPosition::Inline)
        }
        // String, with fast path of `deserializeStr` / `deserializeJSStr` inlined.
        // Slices the string from `sourceTextLatin` if it's in source text,
        // and otherwise calls the slow path deserializer.
        TypeDef::Primitive(primitive_def)
            if let PosExpr::Offset(offset) = pos
                && matches!(primitive_def.name(), "&str" | "Str" | "Ident" | "JSStr") =>
        {
            // Subtracting `sourceStartPos` cannot overflow `int32`. Every string is in the source text
            // or the arena, so its pointer is an offset in the buffer, which is less than `2 ** 31`.
            //
            // V8 doesn't know that, so TurboFan guards the subtraction with an overflow check,
            // which deoptimizes if it fails. `| 0` truncates the result to `int32`, so an overflow
            // would just wrap around, and TurboFan emits a plain subtraction with no check.
            // The subtraction cannot overflow, so `| 0` never changes the result.
            let str_offset = format!(
                "(STATE.int32[{}] - STATE.sourceStartPos) | 0",
                pos_offset_shift(offset, 2)
            );

            let (preamble, str_offset) = if minimal_preamble {
                ("var strOffset;".to_string(), format!("(strOffset = {str_offset})"))
            } else {
                (format!("var strOffset = {str_offset};"), "strOffset".to_string())
            };

            let slow_deser_fn = if primitive_def.name() == "JSStr" {
                "deserializeJSStrSlow"
            } else {
                "deserializeStrSlow"
            };

            // `JSStr` has its pointer and length at same offsets as `&str`
            let expr = format!(
                "({str_offset} >= 0
                    ? STATE.sourceTextLatin.substr(strOffset, STATE.int32[{len}])
                    : {slow_deser_fn}({pos}))",
                len = pos_offset_shift(offset + STR_LEN_OFFSET, 2),
                pos = pos_offset(offset)
            );

            // String, so assign after creating object (see `StructFieldPosition::After`)
            (expr, Some(preamble), StructFieldPosition::After)
        }
        TypeDef::Enum(enum_def) if let Some(fieldless_enum) = enum_payloads.get(enum_def) => {
            (fieldless_enum.lookup_expr(pos, None), None, StructFieldPosition::Inline)
        }
        TypeDef::Option(option_def)
            if let Some(fieldless_enum) = enum_payloads.get_option_inner(option_def, schema) =>
        {
            let expr = fieldless_enum.lookup_expr(pos, fieldless_enum.option_mask);
            (expr, None, StructFieldPosition::Inline)
        }
        TypeDef::Cell(cell_def) if is_inlined_type(type_def, enum_payloads, schema) => {
            generate_deser_expr(
                cell_def.inner_type(schema),
                pos,
                minimal_preamble,
                enum_payloads,
                schema,
            )
        }
        _ => {
            let expr = format!("{}({})", type_def.deser_name(schema), pos.pos());
            let position = match type_def.innermost_type(schema) {
                TypeDef::Primitive(primitive_def)
                    if matches!(primitive_def.name(), "&str" | "Str" | "Ident" | "JSStr") =>
                {
                    StructFieldPosition::After
                }
                _ if is_parent_free(type_def, schema) => StructFieldPosition::Before,
                _ => StructFieldPosition::AfterAsParent,
            };
            (expr, None, position)
        }
    }
}

/// Check if innermost type does not require a deserializer.
pub(super) fn should_skip_innermost_type(
    type_def: &TypeDef,
    estree_derive_id: DeriveId,
    schema: &Schema,
) -> bool {
    match type_def.innermost_type(schema) {
        TypeDef::Struct(struct_def) => {
            !struct_def.generates_derive(estree_derive_id) || struct_def.estree.skip
        }
        TypeDef::Enum(enum_def) => {
            !enum_def.generates_derive(estree_derive_id) || enum_def.estree.skip
        }
        _ => false,
    }
}

/// Generate pos offset string.
///
/// * If `offset == 0` -> `pos`.
/// * Otherwise -> `((pos + <offset>) | 0)` (e.g. `((pos + 8) | 0)`).
///
/// `pos` is a position in the buffer, and the offset is the position of a field within a type
/// which is in the buffer. So the addition can't take the position past the end of the buffer,
/// which is less than `2 ** 31`, and the addition can't overflow `int32`.
/// V8 doesn't know that, so TurboFan guards the addition with an overflow check, which deoptimizes
/// if it fails. `| 0` truncates the result to `int32`, so TurboFan emits a plain addition with
/// no check. The addition can't overflow, so `| 0` never changes the result.
///
/// The outer parentheses make the expression safe to use in any context. Code generation removes
/// them where they're not needed.
pub(super) fn pos_offset<O>(offset: O) -> Cow<'static, str>
where
    O: TryInto<u64>,
    <O as TryInto<u64>>::Error: Debug,
{
    let offset = offset.try_into().unwrap();
    if offset == 0 { Cow::Borrowed("pos") } else { format_cow!("((pos + {offset}) | 0)") }
}

/// Generate pos offset and shift string.
///
/// * If `offset == 0` and `shift == 0` -> `pos`.
/// * If `offset == 0` -> `pos >> <shift>` (e.g. `pos >> 2`).
/// * If `shift == 0` -> `((pos + <offset>) | 0)` (e.g. `((pos + 8) | 0)`). See [`pos_offset`].
/// * Otherwise -> `(pos >> <shift>) + <offset shifted>` (e.g. `(pos >> 2) + 2`).
///   No `| 0` is needed here. TurboFan knows `pos >> <shift>` is in range of `int32 >> <shift>`,
///   so adding a small offset can't overflow, and it emits no overflow check.
pub(super) fn pos_offset_shift<O, S>(offset: O, shift: S) -> Cow<'static, str>
where
    O: TryInto<u64>,
    <O as TryInto<u64>>::Error: Debug,
    S: TryInto<u64>,
    <S as TryInto<u64>>::Error: Debug,
{
    let offset = offset.try_into().unwrap();
    let shift = shift.try_into().unwrap();
    match (offset, shift) {
        (0, 0) => Cow::Borrowed("pos"),
        (0, _) => format_cow!("pos >> {shift}"),
        (_, 0) => pos_offset(offset),
        (_, _) => {
            let shifted_offset = offset >> shift;
            format_cow!("(pos >> {shift}) + {shifted_offset}")
        }
    }
}

/// Generate pos32 offset string.
///
/// * If `offset == 0` -> `pos32`.
/// * Otherwise -> `pos32 + <offset>` (e.g. `pos32 + 4`).
pub(super) fn pos32_offset<O>(offset: O) -> Cow<'static, str>
where
    O: TryInto<u64>,
    <O as TryInto<u64>>::Error: Debug,
{
    let offset = offset.try_into().unwrap();
    let offset32 = offset >> 2;
    if offset32 == 0 { Cow::Borrowed("pos32") } else { format_cow!("pos32 + {offset32}") }
}

// `raw_deser` replacements

/// Get `raw_deser` for converter, and replace `DISCRIMINANT`, `POS`, `POS_OFFSET`, `DESER`
/// and `SOURCE_TEXT` within it.
///
/// Returns `None` if converter is not annotated `#[estree(raw_deser = "...")]`.
fn apply_converter_for_enum(
    converter_name: &str,
    offset: u32,
    enum_payloads: &FieldlessEnums,
    schema: &Schema,
) -> Option<String> {
    let converter = schema.meta_by_name(converter_name);
    let raw_deser = converter.estree.raw_deser.as_deref()?;

    let value = DISCRIMINANT_REGEX.replace_all(raw_deser, DiscriminantReplacer::new(schema));
    // Resolve `POS_OFFSET` / `POS` before `DESER` so `DESER_REGEX` sees normalized position args
    let value = POS_OFFSET_REGEX.replace_all(&value, PosOffsetReplacer::new(schema, None, offset));
    let value = POS_REGEX.replace_all(&value, PosReplacer::new(offset));
    let mut deser_replacer = DeserReplacer::new(enum_payloads, schema);
    let value = DESER_REGEX.replace_all(&value, deser_replacer.by_ref());
    let value = value.cow_replace("SOURCE_TEXT", "STATE.sourceText");

    let value = value.trim();
    let (value, preamble) = match value.rsplit_once('\n') {
        Some((preamble, value)) => (value, Some(preamble.to_string())),
        None => (value, None),
    };
    let value = if let Some(preamble) = deser_replacer.prepend_preamble(preamble) {
        format!("{preamble} return {value};")
    } else {
        format!("return {value};")
    };

    Some(value)
}

pub(super) static DISCRIMINANT_REGEX: Lazy<Regex> =
    lazy_regex!(r"DISCRIMINANT<([A-Za-z0-9_]+)>\(([A-Za-z0-9_]+)\)");

/// Replacer for `DISCRIMINANT<Enum>(Variant)` in `raw_deser`.
/// Replaces it with the discriminant of `Enum::Variant`.
///
/// e.g. `DISCRIMINANT<ArrowFunctionBody>(FunctionBody)` is replaced with `64`.
/// `Variant` can be one of the enum's own variants, or an inherited variant.
///
/// Must run before all other replacements, so they can't alter enum or variant names
/// (e.g. a name containing `POS`).
///
/// # Panics
/// Panics if `Enum` is not an enum, or has no variant called `Variant`.
pub(super) struct DiscriminantReplacer<'s> {
    schema: &'s Schema,
}

impl<'s> DiscriminantReplacer<'s> {
    /// Create [`DiscriminantReplacer`].
    pub(super) fn new(schema: &'s Schema) -> Self {
        Self { schema }
    }
}

impl Replacer for DiscriminantReplacer<'_> {
    fn replace_append(&mut self, caps: &Captures, dst: &mut String) {
        assert_eq!(caps.len(), 3);
        let enum_name = caps.get(1).unwrap().as_str();
        let variant_name = caps.get(2).unwrap().as_str();
        if let TypeDef::Enum(enum_def) = self.schema.type_by_name(enum_name)
            && let Some(variant) =
                enum_def.all_variants(self.schema).find(|variant| variant.name() == variant_name)
        {
            dst.push_str(&variant.discriminant.to_string());
        } else {
            panic!(
                "`DISCRIMINANT<{enum_name}>({variant_name})` in `raw_deser`: `{enum_name}` has no variant `{variant_name}`"
            );
        }
    }
}

static THIS_REGEX: Lazy<Regex> = lazy_regex!(r"THIS\.([a-zA-Z_]+)");

struct ThisReplacer<'d> {
    dependent_field_names: &'d mut FxHashSet<String>,
}

impl<'d> ThisReplacer<'d> {
    fn new(generator: &'d mut StructDeserializerGenerator<'_>) -> Self {
        Self { dependent_field_names: &mut generator.dependent_field_names }
    }
}

impl Replacer for ThisReplacer<'_> {
    fn replace_append(&mut self, caps: &Captures, dst: &mut String) {
        assert_eq!(caps.len(), 2);
        let field_name = caps.get(1).unwrap().as_str();
        dst.push_str(field_name);
        self.dependent_field_names.insert(field_name.to_string());
    }
}

/// Matches `DESER[Type]`, optionally followed by a position argument: `(pos)`, `(pos + N)`,
/// or `(((pos + N) | 0))` (as generated by [`pos_offset`]).
static DESER_REGEX: Lazy<Regex> = lazy_regex!(
    r"DESER\[([A-Za-z0-9<>_]+)\](?:\(\s*(pos(?:\s*\+\s*(\d+))?|\(\(pos\s*\+\s*(\d+)\)\s*\|\s*0\))\s*\))?"
);

struct DeserReplacer<'s> {
    enum_payloads: &'s FieldlessEnums,
    schema: &'s Schema,
    /// Preamble required by `DESER` expressions (strings require one).
    /// Only declarations, so it can go at start of the converter's code.
    preamble: Option<String>,
}

impl<'s> DeserReplacer<'s> {
    fn new(enum_payloads: &'s FieldlessEnums, schema: &'s Schema) -> Self {
        Self { enum_payloads, schema, preamble: None }
    }

    /// Add preamble required by `DESER` expressions to start of a converter's `preamble`.
    fn prepend_preamble(self, preamble: Option<String>) -> Option<String> {
        match (self.preamble, preamble) {
            (Some(deser_preamble), Some(preamble)) => Some(format!("{deser_preamble}\n{preamble}")),
            (deser_preamble, preamble) => deser_preamble.or(preamble),
        }
    }
}

impl Replacer for DeserReplacer<'_> {
    fn replace_append(&mut self, caps: &Captures, dst: &mut String) {
        assert_eq!(caps.len(), 5);
        let type_name = caps.get(1).unwrap().as_str();
        let type_def = self.schema.type_by_name(type_name);
        if caps.get(2).is_some() {
            // Offset is in capture 3 for `pos + N`, or capture 4 for `((pos + N) | 0)`
            let offset = caps
                .get(3)
                .or_else(|| caps.get(4))
                .map_or(0, |m| m.as_str().parse::<u32>().unwrap());
            // `DESER` expression may be anywhere in converter's code, and its preamble goes at
            // start of converter's code, so preamble must be only declarations
            let (deser, preamble, _) = generate_deser_expr(
                type_def,
                PosExpr::Offset(offset),
                true,
                self.enum_payloads,
                self.schema,
            );
            if let Some(preamble) = preamble {
                // Preambles are only declarations, so repeating a declaration is harmless
                self.preamble = Some(match self.preamble.take() {
                    Some(existing) => format!("{existing}\n{preamble}"),
                    None => preamble,
                });
            }
            dst.push_str(&deser);
        } else {
            assert!(
                !is_inlined_type(type_def, self.enum_payloads, self.schema),
                "Inlined deserializer `DESER[{type_name}]` must be called with a single `POS` or `POS_OFFSET` argument",
            );
            dst.push_str(&type_def.deser_name(self.schema));
        }
    }
}

#[expect(clippy::trivial_regex)]
static POS_REGEX: Lazy<Regex> = lazy_regex!("POS");

struct PosReplacer {
    offset: u32,
}

impl PosReplacer {
    fn new(offset: u32) -> Self {
        Self { offset }
    }
}

impl Replacer for PosReplacer {
    fn replace_append(&mut self, _caps: &Captures, dst: &mut String) {
        dst.push_str(&pos_offset(self.offset));
    }
}

/// Matches `POS_OFFSET<Type>.field` and `OFFSET<Type>.field`.
/// `field` can be a path of nested fields (e.g. `span.start`).
/// The last part of the path can be `len`, if the field before it is a `Vec`
/// (e.g. `decorators.len` is the position of the length of `decorators`).
///
/// * `POS_OFFSET<Type>.field` is the position of the field in a `Type` which is at `POS`.
/// * `OFFSET<Type>.field` is the offset of the field within `Type`.
///
/// In converters for structs, `<Type>` can be omitted, and defaults to that struct.
static POS_OFFSET_REGEX: Lazy<Regex> =
    lazy_regex!(r"\b(POS_)?OFFSET(?:<([A-Za-z]+)>)?\.([a-zA-Z_]+(?:\.[a-zA-Z_]+)*)");

struct PosOffsetReplacer<'s, 'd> {
    schema: &'s Schema,
    /// Struct which converter is for. `None` if converter is for an enum.
    struct_def: Option<&'d StructDef>,
    /// Offset of `POS` from `pos`
    offset: u32,
}

impl<'s, 'd> PosOffsetReplacer<'s, 'd> {
    /// Create [`PosOffsetReplacer`].
    fn new(schema: &'s Schema, struct_def: Option<&'d StructDef>, offset: u32) -> Self {
        Self { schema, struct_def, offset }
    }
}

impl Replacer for PosOffsetReplacer<'_, '_> {
    fn replace_append(&mut self, caps: &Captures, dst: &mut String) {
        assert_eq!(caps.len(), 4);

        let struct_def = if let Some(struct_name) = caps.get(2) {
            self.schema.type_by_name(struct_name.as_str()).as_struct().unwrap()
        } else {
            self.struct_def
                .expect("`POS_OFFSET` / `OFFSET` in converter for an enum must specify the type")
        };

        let mut field_names = caps.get(3).unwrap().as_str().split('.');
        let field_name = field_names.next().unwrap();
        let field = struct_def.field_by_name(field_name);
        let mut offset = field.offset_64();
        let mut type_def = field.type_def(self.schema);
        for field_name in field_names {
            if let TypeDef::Vec(vec_def) = type_def {
                assert!(
                    field_name == "len",
                    "`{}` has no field `{field_name}`. Only `len` is supported.",
                    vec_def.name()
                );
                offset += VEC_LEN_FIELD_OFFSET;
                continue;
            }

            let struct_def = type_def.as_struct().unwrap();
            let field = struct_def.field_by_name(field_name);
            offset += field.offset_64();
            type_def = field.type_def(self.schema);
        }

        if caps.get(1).is_some() {
            dst.push_str(&pos_offset(self.offset + offset));
        } else {
            write_it!(dst, "{offset}");
        }
    }
}

/// Trait to get deserializer function name for a type.
pub(super) trait DeserializeFunctionName {
    fn deser_name(&self, schema: &Schema) -> String {
        format!("deserialize{}", self.plain_name(schema))
    }

    fn plain_name<'s>(&'s self, schema: &'s Schema) -> Cow<'s, str>;
}

impl DeserializeFunctionName for TypeDef {
    fn plain_name<'s>(&'s self, schema: &'s Schema) -> Cow<'s, str> {
        match self {
            TypeDef::Struct(def) => def.plain_name(schema),
            TypeDef::Enum(def) => def.plain_name(schema),
            TypeDef::Primitive(def) => def.plain_name(schema),
            TypeDef::Option(def) => def.plain_name(schema),
            TypeDef::Box(def) => def.plain_name(schema),
            TypeDef::Vec(def) => def.plain_name(schema),
            TypeDef::Cell(def) => def.plain_name(schema),
            TypeDef::Pointer(def) => def.plain_name(schema),
        }
    }
}

macro_rules! impl_deser_name_simple {
    ($ty:ident) => {
        impl DeserializeFunctionName for $ty {
            fn plain_name<'s>(&'s self, _schema: &'s Schema) -> Cow<'s, str> {
                Cow::Borrowed(self.name())
            }
        }
    };
}

impl_deser_name_simple!(StructDef);
impl_deser_name_simple!(EnumDef);

macro_rules! impl_deser_name_concat {
    ($ty:ident, $prefix:expr) => {
        impl DeserializeFunctionName for $ty {
            fn plain_name<'s>(&'s self, schema: &'s Schema) -> Cow<'s, str> {
                format_cow!("{}{}", $prefix, self.inner_type(schema).plain_name(schema))
            }
        }
    };
}

impl_deser_name_concat!(OptionDef, "Option");
// Used in composite wrapper names such as `deserializeOptionBox*` and `deserializeVecBox*`
impl_deser_name_concat!(BoxDef, "Box");
impl_deser_name_concat!(VecDef, "Vec");

impl DeserializeFunctionName for PrimitiveDef {
    fn plain_name<'s>(&'s self, _schema: &'s Schema) -> Cow<'s, str> {
        let type_name = self.name();
        if matches!(type_name, "&str" | "Str" | "Ident") {
            // Use 1 deserializer for `&str`, `Str`, and `Ident`
            Cow::Borrowed("Str")
        } else if let Some(type_name) = type_name.strip_prefix("NonZero") {
            // Use zeroed type's deserializer for `NonZero*` types
            Cow::Borrowed(type_name)
        } else if let Some(type_name) = type_name.strip_prefix("Atomic") {
            // Use standard type's deserializer for `Atomic*` types
            Cow::Borrowed(type_name)
        } else {
            upper_case_first(type_name)
        }
    }
}

impl DeserializeFunctionName for CellDef {
    fn plain_name<'s>(&'s self, schema: &'s Schema) -> Cow<'s, str> {
        // `Cell`s use same deserializer as inner type, as layout is identical
        self.inner_type(schema).plain_name(schema)
    }
}

impl DeserializeFunctionName for PointerDef {
    fn plain_name<'s>(&'s self, schema: &'s Schema) -> Cow<'s, str> {
        // Pointers share `Box` naming in composite wrappers (e.g. `deserializeOptionBox*`), as layout is identical
        format_cow!("Box{}", self.inner_type(schema).plain_name(schema))
    }
}

/// Constants for position of fields in buffer which deserialization starts from.
#[derive(Clone, Copy)]
struct Constants {
    /// Size of buffer in bytes
    buffer_size: u32,
    /// Size of active data section of buffer in bytes (excluding `ChunkFooter`)
    active_size: u32,
    /// Offset within buffer of `u32` containing position of `RawTransferData`
    data_pointer_pos: u32,
    /// Offset within buffer of `bool` indicating if AST is TS or JS
    is_ts_pos: u32,
    /// Offset within buffer of `bool` indicating if AST is JSX
    is_jsx_pos: u32,
    /// Offset within buffer of `bool` indicating if source text has BOM
    has_bom_pos: u32,
    /// Offset within buffer of `u32` containing position of lexer `Token`s
    tokens_offset_pos: u32,
    /// Offset within buffer of `u32` containing number of lexer `Token`s
    tokens_len_pos: u32,
    /// Offset within buffer of `u32` containing offset of end of region containing copies of
    /// strings from source text which contain non-ASCII characters
    non_ascii_strs_end_offset_pos: u32,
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

/// Generate constants file.
fn generate_constants(consts: Constants) -> (String, TokenStream) {
    let Constants {
        buffer_size,
        active_size,
        data_pointer_pos,
        is_ts_pos,
        is_jsx_pos,
        has_bom_pos,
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

/// Calculate constants.
fn get_constants(schema: &Schema) -> Constants {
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

/// Visitor that instantiates AST node objects with `new AstNode(type)`.
/// `AstNode` caches `loc` in a private `#loc` field without post-creation V8 Map transitions
/// or 4-slot `Object.create` overflow.
///
/// AST node objects are object literals with `type` as first property and a `range` field.
/// Other objects (e.g. `NameSpan`) are left as plain object literals.
///
/// Each object literal is replaced with a sequence expression which instantiates `AstNode`
/// and assigns its remaining properties in order, using a temp var:
///
/// ```js
/// // Object literal
/// { type: 'X', foo, ...(RANGE && { range: [start, end] }) }
/// // Replaced with
/// (node$0 = new AstNode('X'), node$0.foo = foo,
///   RANGE && (node$0.range = [start, end]), node$0)
/// ```
///
/// The sequence expression evaluates property values in the same order as the object literal does,
/// and produces an object with the same own properties in the same order with the same attributes.
///
/// Getters are defined with `Object.defineProperty`, with the same attributes as a getter in an object literal
/// (enumerable, configurable).
///
/// Temp vars are declared at the start of each function. Each level of nested object literals uses
/// a separate temp var (`node$0`, `node$1`, ...).
///
/// Works on AST pre-minification.
struct LocFieldAdder<'a> {
    ast: DummyAstBuilder<'a>,
    /// Nesting depth of object literals being converted
    depth: usize,
    /// Number of temp vars required in current function. `None` if not in a function.
    temp_count: Option<usize>,
}

impl<'a> LocFieldAdder<'a> {
    fn new(allocator: &'a Allocator) -> Self {
        Self { ast: DummyAstBuilder::new(allocator), depth: 0, temp_count: None }
    }

    /// Start visiting a function.
    ///
    /// Returns state of the enclosing function, to pass to [`exit_function`].
    ///
    /// [`exit_function`]: Self::exit_function
    fn enter_function(&mut self) -> (usize, Option<usize>) {
        let depth = mem::take(&mut self.depth);
        let temp_count = self.temp_count.replace(0);
        (depth, temp_count)
    }

    /// Finish visiting a function, and restore state of the enclosing function.
    ///
    /// Returns declaration of the temp vars which the function needs (`var node$0, node$1;`),
    /// to insert at start of the function's body, or `None` if it doesn't need any.
    fn exit_function(&mut self, outer: (usize, Option<usize>)) -> Option<Statement<'a>> {
        let count = self.temp_count.unwrap();
        (self.depth, self.temp_count) = outer;
        if count == 0 {
            return None;
        }

        let declarations = ArenaVec::from_iter_in(
            (0..count).map(|index| {
                VariableDeclarator::new(
                    SPAN,
                    BindingPattern::new_binding_identifier(SPAN, self.temp_name(index), &self.ast),
                    None,
                    None,
                    false,
                    &self.ast,
                )
            }),
            &self.ast,
        );
        Some(Statement::new_variable_declaration(
            SPAN,
            VariableDeclarationKind::Var,
            declarations,
            false,
            &self.ast,
        ))
    }

    /// Get name of temp var for object literals at nesting depth `index`.
    fn temp_name(&self, index: usize) -> Ident<'a> {
        // In practice, nested object literals don't occur, so `index` is always 0.
        // Use a static `Ident` for that case, with hash calculated at compile time.
        if index == 0 {
            static_ident!("node$0")
        } else {
            format_ident!(self.ast.allocator(), "node${index}")
        }
    }

    /// Create sequence expression which instantiates `new AstNode(type)`
    /// and assigns remaining properties of `obj_expr` to it, using temp var `temp`.
    ///
    /// `obj_expr` must be an AST node object (see [`Self::is_ast_node`]).
    fn create_node(&self, obj_expr: ObjectExpression<'a>, temp: Ident<'a>) -> Expression<'a> {
        let mut exprs = ArenaVec::new_in(&self.ast);

        // `new AstNode(type)`
        let mut props = obj_expr.properties.into_iter();
        let Some(ObjectPropertyKind::ObjectProperty(type_prop)) = props.next() else {
            unreachable!()
        };
        let type_arg = Argument::from(type_prop.unbox().value);
        let init_node = Expression::new_new_expression(
            SPAN,
            Expression::new_identifier(SPAN, "AstNode", &self.ast),
            None,
            ArenaVec::from_iter_in([type_arg], &self.ast),
            &self.ast,
        );

        let target = AssignmentTarget::new_assignment_target_identifier(SPAN, temp, &self.ast);
        exprs.push(Expression::new_assignment_expression(
            SPAN,
            AssignmentOperator::Assign,
            target,
            init_node,
            &self.ast,
        ));

        for prop in props {
            match prop {
                ObjectPropertyKind::SpreadProperty(spread) => {
                    // `...(cond && { a, b })` -> `cond && (node$0.a = a, node$0.b = b)`
                    let Expression::LogicalExpression(logical_expr) =
                        spread.unbox().argument.into_inner_expression()
                    else {
                        panic!("Unsupported spread in object literal");
                    };
                    let LogicalExpression { left, operator, right, .. } = logical_expr.unbox();
                    let Expression::ObjectExpression(obj_expr) = right.into_inner_expression()
                    else {
                        panic!("Unsupported spread in object literal");
                    };
                    assert!(
                        operator == LogicalOperator::And,
                        "Unsupported spread in object literal"
                    );

                    let mut assignments = ArenaVec::new_in(&self.ast);
                    for prop in obj_expr.unbox().properties {
                        assert!(!prop.is_spread(), "Unsupported spread in object literal");
                        assignments.push(self.define(prop, temp));
                    }
                    let right = if assignments.len() == 1 {
                        assignments.pop().unwrap()
                    } else {
                        Expression::new_sequence_expression(SPAN, assignments, &self.ast)
                    };
                    exprs.push(Expression::new_logical_expression(
                        SPAN,
                        left,
                        LogicalOperator::And,
                        right,
                        &self.ast,
                    ));
                }
                prop => exprs.push(self.define(prop, temp)),
            }
        }

        exprs.push(Expression::new_identifier(SPAN, temp, &self.ast));
        Expression::new_sequence_expression(SPAN, exprs, &self.ast)
    }

    /// Check if object literal is an AST node object.
    ///
    /// AST node objects have `type` as first property, and a `range` field
    /// (`...(RANGE && { range: [start, end] })`).
    fn is_ast_node(obj_expr: &ObjectExpression<'a>) -> bool {
        // Check first field is `type`
        if !matches!(
            obj_expr.properties.first(),
            Some(ObjectPropertyKind::ObjectProperty(prop))
                if matches!(&prop.key, PropertyKey::StaticIdentifier(id) if id.name == "type")
        ) {
            return false;
        }

        // Check has range field
        obj_expr.properties[1..].iter().any(|prop| {
            if let ObjectPropertyKind::SpreadProperty(spread) = prop
                && let Expression::ParenthesizedExpression(paren_expr) = &spread.argument
                && let Expression::LogicalExpression(logical_expr) = &paren_expr.expression
                && logical_expr.operator == LogicalOperator::And
                && let Expression::Identifier(ident) = &logical_expr.left
                && ident.name == "RANGE"
            {
                true
            } else {
                false
            }
        })
    }

    /// Create expression which defines property `prop` on temp var `temp`.
    ///
    /// * `foo: value` -> `node$0.foo = value`
    /// * `get foo() {}` ->
    ///   `Object.defineProperty(node$0, 'foo', { get() {}, enumerable: true, configurable: true })`
    fn define(&self, prop: ObjectPropertyKind<'a>, temp: Ident<'a>) -> Expression<'a> {
        match prop {
            ObjectPropertyKind::ObjectProperty(prop) => {
                let ObjectProperty { key, value, .. } = prop.unbox();
                let key = Self::define_key(key);
                let target = AssignmentTarget::new_static_member_expression(
                    SPAN,
                    Expression::new_identifier(SPAN, temp, &self.ast),
                    key.unbox(),
                    false,
                    &self.ast,
                );
                Expression::new_assignment_expression(
                    SPAN,
                    AssignmentOperator::Assign,
                    target,
                    value,
                    &self.ast,
                )
            }
            ObjectPropertyKind::MethodProperty(prop) => {
                let ObjectMethodProperty { kind, key, value, .. } = prop.unbox();
                match kind {
                    ObjectMethodKind::Get => {}
                    ObjectMethodKind::Method => panic!("Unsupported property in object literal"),
                    ObjectMethodKind::Set => panic!("Unsupported setter in object literal"),
                }
                let key_name = Self::define_key(key).name.as_str();

                // Same attributes as a getter in an object literal
                let descriptor_prop = |name, value| {
                    ObjectPropertyKind::new_object_property(
                        SPAN,
                        PropertyKey::new_static_identifier(SPAN, name, &self.ast),
                        value,
                        false,
                        &self.ast,
                    )
                };
                let descriptor = Expression::new_object_expression(
                    SPAN,
                    ArenaVec::from_iter_in(
                        [
                            ObjectPropertyKind::new_method_property(
                                SPAN,
                                ObjectMethodKind::Method,
                                PropertyKey::new_static_identifier(SPAN, "get", &self.ast),
                                value,
                                &self.ast,
                            ),
                            descriptor_prop(
                                "enumerable",
                                Expression::new_boolean_literal(SPAN, true, &self.ast),
                            ),
                            descriptor_prop(
                                "configurable",
                                Expression::new_boolean_literal(SPAN, true, &self.ast),
                            ),
                        ],
                        &self.ast,
                    ),
                    &self.ast,
                );
                let define_property = Expression::new_static_member_expression(
                    SPAN,
                    Expression::new_identifier(SPAN, "Object", &self.ast),
                    IdentifierName::new(SPAN, "defineProperty", &self.ast),
                    false,
                    &self.ast,
                );
                let args = [
                    Argument::from(Expression::new_identifier(SPAN, temp, &self.ast)),
                    Argument::from(Expression::new_string_literal(SPAN, key_name, None, &self.ast)),
                    Argument::from(descriptor),
                ];
                Expression::new_call_expression(
                    SPAN,
                    define_property,
                    None,
                    ArenaVec::from_iter_in(args, &self.ast),
                    false,
                    &self.ast,
                )
            }
            ObjectPropertyKind::SpreadProperty(_) => {
                panic!("Unsupported spread in object literal")
            }
        }
    }

    fn define_key(key: PropertyKey<'a>) -> ArenaBox<'a, IdentifierName<'a>> {
        let PropertyKey::StaticIdentifier(key) = key else {
            panic!("Unsupported property in object literal");
        };
        let key_name = key.name.as_str();
        // Assigning these would hit a getter / setter on prototype chain, instead of defining a property
        assert!(!matches!(key_name, "loc" | "__proto__"), "Unsupported property `{key_name}`");
        key
    }
}

impl<'a> VisitMut<'a> for LocFieldAdder<'a> {
    fn visit_function(&mut self, func: &mut Function<'a>, flags: ScopeFlags) {
        let outer = self.enter_function();
        walk_mut::walk_function(self, func, flags);
        if let Some(decl) = self.exit_function(outer) {
            func.body.as_mut().unwrap().statements.insert(0, decl);
        }
    }

    fn visit_arrow_function_expression(&mut self, func: &mut ArrowFunctionExpression<'a>) {
        let outer = self.enter_function();
        walk_mut::walk_arrow_function_expression(self, func);
        if let Some(decl) = self.exit_function(outer) {
            if let ArrowFunctionBody::FunctionBody(body) = &mut func.body {
                body.statements.insert(0, decl);
            } else {
                // Convert expression body to block body, to make room for temp vars declaration.
                // `() => expr` -> `() => { var node$0; return expr; }`.
                func.body.replace_with(|body| {
                    let ret = Statement::new_return_statement(
                        SPAN,
                        Some(body.into_expression()),
                        &self.ast,
                    );
                    ArrowFunctionBody::new_function_body(
                        SPAN,
                        [],
                        ArenaVec::from_array_in([decl, ret], &self.ast),
                        &self.ast,
                    )
                });
            }
        }
    }

    fn visit_expression(&mut self, expr: &mut Expression<'a>) {
        let Expression::ObjectExpression(obj_expr) = expr else {
            walk_mut::walk_expression(self, expr);
            return;
        };
        if !Self::is_ast_node(obj_expr) {
            walk_mut::walk_expression(self, expr);
            return;
        }

        // Convert any nested object literals first, using the next temp var
        let temp_count =
            self.temp_count.as_mut().expect("Object literal with `range` field outside function");
        let index = self.depth;
        *temp_count = (*temp_count).max(index + 1);
        self.depth += 1;
        walk_mut::walk_expression(self, expr);
        self.depth -= 1;

        let temp = self.temp_name(index);
        expr.replace_with(|expr| {
            let Expression::ObjectExpression(obj_expr) = expr else { unreachable!() };
            self.create_node(obj_expr.unbox(), temp)
        });
    }

    fn visit_binding_identifier(&mut self, ident: &mut BindingIdentifier<'a>) {
        assert!(!ident.name.starts_with("node$"), "`{}` clashes with temp vars", ident.name);
    }
}

/// Name of function called by `INLINING_BARRIER();` statements
const INLINING_BARRIER: Ident<'static> = static_ident!("INLINING_BARRIER");

/// Name of object which holds state of the file being deserialized
const STATE: Ident<'static> = static_ident!("STATE");

/// Name of deserializer functions' `pos` param
const POS: Ident<'static> = static_ident!("pos");

/// Name of local var for `pos >> 2`
const POS32: Ident<'static> = static_ident!("pos32");

/// Visitor which post-processes code after minification. It:
///
/// 1. Removes `INLINING_BARRIER();` statements.
/// 2. Moves reads of `STATE` properties into local vars.
///
/// ## `INLINING_BARRIER();`
///
/// `INLINING_BARRIER()` calls an unknown global function, so the minifier assumes it has
/// side effects, and doesn't move code across it. In particular, it doesn't move the initializer
/// of a variable declared before an `INLINING_BARRIER();` statement into the statement after it.
///
/// Code (generated, or in a converter's `raw_deser`) can use this to call a function before
/// creating an object, and stop the minifier moving the call into the object literal:
///
/// ```js
/// // Before minification
/// var value = deserializeFoo(pos + 8);
/// INLINING_BARRIER();
/// return { type: "Bar", value, end: int32[pos32 + 1] };
/// // After minification, without `INLINING_BARRIER();`
/// return { type: "Bar", value: deserializeFoo(pos + 8), end: int32[pos32 + 1] };
/// ```
///
/// Calling the function before the object is allocated means V8 doesn't need to keep the object
/// alive across the call (spilling it to the stack). And as no GC can happen between allocating
/// the object and initializing its fields, writing the value into the object needs no
/// write barrier.
///
/// Panics if `INLINING_BARRIER` is referenced anywhere other than in an `INLINING_BARRIER();`
/// statement.
///
/// ## `STATE` reads
///
/// Moves reads of `STATE` properties into local vars, in functions which read
/// the same property more than once.
///
/// Also moves `pos >> 2` into a `pos32` local var, in functions which contain it more than once,
/// and don't write to `pos`.
///
/// ```js
/// // Before
/// const deserializeFoo = (pos) => ({
///   start: STATE.int32[pos >> 2],
///   end: STATE.int32[(pos >> 2) + 1],
/// });
/// // After
/// const deserializeFoo = (pos) => {
///   var { int32 } = STATE, pos32 = pos >> 2;
///   return { start: int32[pos32], end: int32[pos32 + 1] };
/// };
/// ```
///
/// If the function body starts with a `var` declaration, the locals are added to the start of it
/// (`var { int32 } = STATE, pos32 = pos >> 2, node = ...`), as the minifier would have done
/// if they'd been there before minification.
///
/// This reduces size of bytecode, which V8 uses to decide what to inline. And V8 only needs to
/// check the type of a local once, whereas it has to load and check `STATE.int32` again after
/// any call.
///
/// `STATE`'s properties are only written by `deserializeWith` and `resetBuffer`, before and after
/// deserialization, so they're constant while any other function runs. Functions which write to
/// `STATE`, or contain a nested function which does, are left unchanged.
///
/// Each function is processed independently. A nested function gets its own locals, and does not
/// use locals of the enclosing function, as that would force V8 to allocate a context for
/// the enclosing function on every call.
///
/// Reads in parameters' default values are not moved, as they're evaluated before function body.
///
/// Works on AST post-minification, so only reads which remain in each variant are counted.
struct PostProcess<'a> {
    ast: DummyAstBuilder<'a>,
    /// Reads of `STATE` in the function currently being visited
    counter: StateReadCounter<'a>,
}

impl<'a> PostProcess<'a> {
    fn transform(program: &mut Program<'a>, allocator: &'a Allocator) {
        let mut post_process =
            Self { ast: DummyAstBuilder::new(allocator), counter: StateReadCounter::default() };
        post_process.visit_program(program);
    }
}

impl<'a> VisitMut<'a> for PostProcess<'a> {
    fn visit_statements(&mut self, stmts: &mut ArenaVec<'a, Statement<'a>>) {
        // Remove `INLINING_BARRIER();` statements, and visit all other statements.
        // If the statements either side of a barrier are both `var` declarations, merge them
        // into one, as the minifier would have done if the barrier wasn't there.
        let mut index = 0;
        while index < stmts.len() {
            let stmt = &mut stmts[index];
            if !Self::is_inlining_barrier(stmt) {
                self.visit_statement(stmt);
                index += 1;
                continue;
            }

            // Barriers are rare, so just shuffle up the statements after it
            stmts.remove(index);

            if index > 0
                && let Some(
                    [
                        Statement::VariableDeclaration(prev_decl),
                        Statement::VariableDeclaration(next_decl),
                    ],
                ) = stmts.get_mut(index - 1..=index)
                && prev_decl.kind == VariableDeclarationKind::Var
                && next_decl.kind == VariableDeclarationKind::Var
            {
                // Visit the declaration after the barrier before merging it into the one before
                // the barrier, which has already been visited
                self.visit_variable_declaration(next_decl);
                prev_decl.declarations.append(&mut next_decl.declarations);
                stmts.remove(index);
            }
        }
    }

    fn visit_function(&mut self, func: &mut Function<'a>, flags: ScopeFlags) {
        let parent_counter = mem::take(&mut self.counter);
        walk_mut::walk_function(self, func, flags);
        let counter = mem::replace(&mut self.counter, parent_counter);

        let locals = counter.locals();
        if !locals.is_empty() {
            let body = func.body.as_mut().unwrap();
            StateReadReplacer { ast: &self.ast, locals: &locals }.visit_function_body(body);
            self.insert_declaration(&mut body.statements, &locals);
        }

        self.counter.merge_nested(counter);
    }

    fn visit_arrow_function_expression(&mut self, func: &mut ArrowFunctionExpression<'a>) {
        let parent_counter = mem::take(&mut self.counter);
        walk_mut::walk_arrow_function_expression(self, func);
        let counter = mem::replace(&mut self.counter, parent_counter);

        let locals = counter.locals();
        if !locals.is_empty() {
            StateReadReplacer { ast: &self.ast, locals: &locals }
                .visit_arrow_function_body(&mut func.body);
            if let ArrowFunctionBody::FunctionBody(body) = &mut func.body {
                self.insert_declaration(&mut body.statements, &locals);
            } else {
                // Convert expression body to block body, to make room for declaration.
                // `() => expr` -> `() => { var { int32 } = STATE; return expr; }`.
                let decl = self.create_declaration(&locals);
                func.body.replace_with(|body| {
                    let ret = Statement::new_return_statement(
                        SPAN,
                        Some(body.into_expression()),
                        &self.ast,
                    );
                    ArrowFunctionBody::new_function_body(
                        SPAN,
                        [],
                        ArenaVec::from_array_in([decl, ret], &self.ast),
                        &self.ast,
                    )
                });
            }
        }

        self.counter.merge_nested(counter);
    }

    fn visit_class(&mut self, class: &mut Class<'a>) {
        // Class field initializers and static blocks are evaluated in their own function scopes.
        // Don't count reads in them, and don't move them into locals.
        let parent_counter = mem::take(&mut self.counter);
        walk_mut::walk_class(self, class);
        let counter = mem::replace(&mut self.counter, parent_counter);
        self.counter.merge_nested(counter);
    }

    fn visit_formal_parameters(&mut self, params: &mut FormalParameters<'a>) {
        self.counter.in_params = true;
        walk_mut::walk_formal_parameters(self, params);
        self.counter.in_params = false;
    }

    fn visit_expression(&mut self, expr: &mut Expression<'a>) {
        if let Some(prop) = state_prop_read(expr) {
            self.counter.add_read(prop);
        } else if is_pos_shift(expr) {
            self.counter.add_pos_shift();
        } else {
            walk_mut::walk_expression(self, expr);
        }
    }

    fn visit_simple_assignment_target(&mut self, target: &mut SimpleAssignmentTarget<'a>) {
        let object = match target {
            SimpleAssignmentTarget::StaticMemberExpression(member) => Some(&member.object),
            SimpleAssignmentTarget::ComputedMemberExpression(member) => Some(&member.object),
            SimpleAssignmentTarget::PrivateFieldExpression(member) => Some(&member.object),
            _ => None,
        };
        if object.is_some_and(is_state) {
            self.counter.has_write = true;
        }

        if let SimpleAssignmentTarget::AssignmentTargetIdentifier(ident) = target
            && ident.name == POS
        {
            self.counter.pos_write = true;
        }

        walk_mut::walk_simple_assignment_target(self, target);
    }

    fn visit_identifier_reference(&mut self, ident: &mut IdentifierReference<'a>) {
        assert!(
            ident.name != INLINING_BARRIER,
            "`INLINING_BARRIER` must only be used in `INLINING_BARRIER();` statements"
        );
        self.counter.names.insert(ident.name);
    }

    fn visit_binding_identifier(&mut self, ident: &mut BindingIdentifier<'a>) {
        // Declaring a `pos` var in function body shadows the `pos` param, so treat as a write to it
        if ident.name == POS && !self.counter.in_params {
            self.counter.pos_write = true;
        }
        self.counter.names.insert(ident.name);
    }
}

impl<'a> PostProcess<'a> {
    /// Check if `stmt` is `INLINING_BARRIER();`.
    fn is_inlining_barrier(stmt: &Statement<'_>) -> bool {
        if let Statement::ExpressionStatement(expr_stmt) = stmt
            && let Expression::CallExpression(call) = &expr_stmt.expression
            && let Expression::Identifier(callee) = &call.callee
            && callee.name == INLINING_BARRIER
        {
            assert!(call.arguments.is_empty(), "`INLINING_BARRIER()` takes no arguments");
            true
        } else {
            false
        }
    }

    /// Insert declaration of `locals` at start of a function body's statements.
    ///
    /// If first statement is a `var` declaration, add to start of it
    /// (`var { int32 } = STATE, pos32 = pos >> 2, node = ...`).
    /// Otherwise, insert a `var` declaration (`var { int32 } = STATE, pos32 = pos >> 2;`).
    fn insert_declaration(
        &self,
        statements: &mut ArenaVec<'a, Statement<'a>>,
        locals: &Locals<'a>,
    ) {
        if let Some(Statement::VariableDeclaration(decl)) = statements.first_mut()
            && decl.kind == VariableDeclarationKind::Var
        {
            for (index, declarator) in self.create_declarators(locals).into_iter().enumerate() {
                decl.declarations.insert(index, declarator);
            }
        } else {
            statements.insert(0, self.create_declaration(locals));
        }
    }

    /// Create `var` declaration of `locals`
    /// (`var { int32, uint8 } = STATE, pos32 = pos >> 2;`).
    ///
    /// `var`, not `let`, like all variables in functions. See [`generate_deserializers`].
    fn create_declaration(&self, locals: &Locals<'a>) -> Statement<'a> {
        Statement::new_variable_declaration(
            SPAN,
            VariableDeclarationKind::Var,
            self.create_declarators(locals),
            false,
            &self.ast,
        )
    }

    /// Create declarators of `locals` (`{ int32, uint8 } = STATE` and `pos32 = pos >> 2`).
    fn create_declarators(&self, locals: &Locals<'a>) -> ArenaVec<'a, VariableDeclarator<'a>> {
        let mut declarators = ArenaVec::new_in(&self.ast);
        if !locals.props.is_empty() {
            declarators.push(self.create_state_declarator(&locals.props));
        }
        if locals.pos32 {
            declarators.push(self.create_pos32_declarator());
        }
        declarators
    }

    /// Create declarator of locals for `STATE` properties `props` (`{ int32, uint8 } = STATE`).
    fn create_state_declarator(&self, props: &[Ident<'a>]) -> VariableDeclarator<'a> {
        let properties = ArenaVec::from_iter_in(
            props.iter().map(|&prop| {
                BindingProperty::new(
                    SPAN,
                    PropertyKey::new_static_identifier(SPAN, prop, &self.ast),
                    BindingPattern::new_binding_identifier(SPAN, prop, &self.ast),
                    true,
                    &self.ast,
                )
            }),
            &self.ast,
        );
        VariableDeclarator::new(
            SPAN,
            BindingPattern::new_object_pattern(SPAN, properties, None, &self.ast),
            None,
            Some(Expression::new_identifier(SPAN, STATE, &self.ast)),
            false,
            &self.ast,
        )
    }

    /// Create declarator of `pos32` local (`pos32 = pos >> 2`).
    fn create_pos32_declarator(&self) -> VariableDeclarator<'a> {
        let init = Expression::new_binary_expression(
            SPAN,
            Expression::new_identifier(SPAN, POS, &self.ast),
            BinaryOperator::ShiftRight,
            Expression::new_numeric_literal(SPAN, 2.0, None, &self.ast),
            &self.ast,
        );
        VariableDeclarator::new(
            SPAN,
            BindingPattern::new_binding_identifier(SPAN, POS32, &self.ast),
            None,
            Some(init),
            false,
            &self.ast,
        )
    }
}

/// Locals to add to a function, for [`PostProcess`].
struct Locals<'a> {
    /// `STATE` properties to move into locals
    props: Vec<Ident<'a>>,
    /// `true` if `pos >> 2` should be moved into a `pos32` local
    pos32: bool,
}

impl Locals<'_> {
    /// Returns `true` if there are no locals to add.
    fn is_empty(&self) -> bool {
        self.props.is_empty() && !self.pos32
    }
}

/// Reads of `STATE` properties and `pos >> 2` expressions in a function, for [`PostProcess`].
#[derive(Default)]
struct StateReadCounter<'a> {
    /// `STATE` properties read in the function body, with number of reads, in order of first read.
    /// Does not include reads in nested functions or in params.
    reads: Vec<(Ident<'a>, u32)>,
    /// `true` if function, or a nested function, writes to `STATE`
    has_write: bool,
    /// Number of `pos >> 2` expressions in the function body.
    /// Does not include those in nested functions or in params.
    pos_shift_count: u32,
    /// `true` if function, or a nested function, writes to `pos` (or declares a `pos` var)
    pos_write: bool,
    /// Names of all bindings and references in the function, including in nested functions
    names: IdentHashSet<'a>,
    /// `true` while visiting the function's params
    in_params: bool,
}

impl<'a> StateReadCounter<'a> {
    /// Record a read of `STATE` property `prop`.
    fn add_read(&mut self, prop: Ident<'a>) {
        if self.in_params {
            return;
        }
        if let Some(entry) = self.reads.iter_mut().find(|(p, _)| *p == prop) {
            entry.1 += 1;
        } else {
            self.reads.push((prop, 1));
        }
    }

    /// Record a `pos >> 2` expression.
    fn add_pos_shift(&mut self) {
        if !self.in_params {
            self.pos_shift_count += 1;
        }
    }

    /// Get locals to add to the function.
    ///
    /// * `STATE` properties which are read more than once, and whose names don't clash with
    ///   an existing binding or reference. None if function writes to `STATE`.
    /// * `pos32`, if `pos >> 2` occurs more than once, function doesn't write to `pos`,
    ///   and `pos32` doesn't clash with an existing binding or reference.
    fn locals(&self) -> Locals<'a> {
        let props = if self.has_write {
            vec![]
        } else {
            self.reads
                .iter()
                .filter(|&&(prop, count)| count > 1 && !self.names.contains(&prop))
                .map(|&(prop, _)| prop)
                .collect()
        };
        let pos32 = self.pos_shift_count > 1 && !self.pos_write && !self.names.contains(&POS32);
        Locals { props, pos32 }
    }

    /// Add info from a nested function or class, which is relevant to the enclosing function.
    ///
    /// Reads are not added, as nested function's reads don't use enclosing function's locals.
    fn merge_nested(&mut self, nested: Self) {
        self.has_write |= nested.has_write;
        self.pos_write |= nested.pos_write;
        self.names.extend(nested.names);
    }
}

/// Visitor which replaces reads of `STATE` properties and `pos >> 2` expressions with references
/// to locals, for [`PostProcess`].
///
/// Does not enter nested functions or classes.
struct StateReadReplacer<'a, 'r> {
    ast: &'r DummyAstBuilder<'a>,
    /// Locals to replace with
    locals: &'r Locals<'a>,
}

impl<'a> VisitMut<'a> for StateReadReplacer<'a, '_> {
    fn visit_expression(&mut self, expr: &mut Expression<'a>) {
        if let Some(prop) = state_prop_read(expr)
            && self.locals.props.contains(&prop)
        {
            *expr = Expression::new_identifier(SPAN, prop, self.ast);
            return;
        }
        if self.locals.pos32 && is_pos_shift(expr) {
            *expr = Expression::new_identifier(SPAN, POS32, self.ast);
            return;
        }

        walk_mut::walk_expression(self, expr);
    }

    fn visit_function(&mut self, _func: &mut Function<'a>, _flags: ScopeFlags) {}

    fn visit_arrow_function_expression(&mut self, _func: &mut ArrowFunctionExpression<'a>) {}

    fn visit_class(&mut self, _class: &mut Class<'a>) {}
}

/// If `expr` is a read of a `STATE` property (`STATE.int32`), get name of the property.
fn state_prop_read<'a>(expr: &Expression<'a>) -> Option<Ident<'a>> {
    if let Expression::StaticMemberExpression(member) = expr
        && !member.optional
        && is_state(&member.object)
    {
        Some(member.property.name)
    } else {
        None
    }
}

/// Check if `expr` is a reference to `STATE`.
fn is_state(expr: &Expression<'_>) -> bool {
    matches!(expr, Expression::Identifier(ident) if ident.name == STATE)
}

/// Check if `expr` is `pos >> 2`.
fn is_pos_shift(expr: &Expression<'_>) -> bool {
    if let Expression::BinaryExpression(binary) = expr
        && binary.operator == BinaryOperator::ShiftRight
        && let Expression::Identifier(left) = &binary.left
        && left.name == POS
        && let Expression::NumericLiteral(right) = &binary.right
    {
        right.value.to_bits() == 2.0f64.to_bits()
    } else {
        false
    }
}
