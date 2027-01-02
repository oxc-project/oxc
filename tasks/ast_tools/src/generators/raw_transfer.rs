//! Generator for raw transfer deserializer.

use std::{borrow::Cow, fmt::Debug, mem, str};

use cow_utils::CowUtils;
use lazy_regex::{Captures, Lazy, Regex, lazy_regex, regex::Replacer};
use proc_macro2::TokenStream;
use quote::quote;
use rustc_hash::FxHashSet;

use oxc_allocator::{Allocator, ArenaBox, ArenaVec, GetAllocator, ReplaceWith};
use oxc_ast::{
    ast::{
        Argument, ArrowFunctionBody, ArrowFunctionExpression, AssignmentOperator, AssignmentTarget,
        BindingIdentifier, BindingPattern, CallExpression, Expression, Function, IdentifierName,
        LogicalExpression, LogicalOperator, NewExpression, ObjectExpression, ObjectMethodKind,
        ObjectMethodProperty, ObjectProperty, ObjectPropertyKind, Program, PropertyKey, Statement,
        StringLiteral, VariableDeclarationKind, VariableDeclarator,
    },
    builder::DummyAstBuilder,
};
use oxc_ast_visit::{Visit, VisitMut, walk, walk_mut};
use oxc_parser::Source;
use oxc_span::{SPAN, SourceType as OxcSourceType};
use oxc_str::{Ident, format_ident, static_ident};
use oxc_syntax::scope::ScopeFlags;

use crate::{
    ALLOCATOR_CRATE_PATH, Generator, LINTER_CRATE_PATH, NAPI_PARSER_PACKAGE_PATH, OXLINT_APP_PATH,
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
        let oxlint_deser_path = format!("{OXLINT_APP_PATH}/src-js/generated/deserialize.js");
        let oxlint_deser_code = &deserializers
            .iter()
            .find(|(path, _)| path == &oxlint_deser_path)
            .expect("missing oxlint deserialize.js output")
            .1;
        let estree_mask_rust =
            generate_estree_node_type_mask_rust(oxlint_deser_code, schema, codegen);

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
            Output::Rust {
                path: format!("{LINTER_CRATE_PATH}/src/generated/estree_node_type_mask.rs"),
                tokens: estree_mask_rust,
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
    let first_non_ascii_offset_pos_32 = consts.first_non_ascii_offset_pos / 4;
    let last_non_ascii_char_end_offset_pos_32 = consts.last_non_ascii_char_end_offset_pos / 4;
    let program_span_start_pos32 = pos_offset_shift(consts.program_span_offset, 2);
    let program_span_end_pos32 = pos_offset_shift(consts.program_span_offset + 4, 2);
    let program_module_kind_pos = pos_offset(consts.module_kind_offset);
    let program_directives_pos = pos_offset(consts.program_directives_offset);
    let program_body_pos = pos_offset(consts.program_body_offset);

    #[rustfmt::skip]
    let mut code = format!("
        /* IF LINTER */
        import {{ tokens, initTokens }} from '../plugins/tokens.js';
        import {{ comments, initComments }} from '../plugins/comments.js';
        import {{ computeLoc }} from '../plugins/location.js';
        /* END_IF */

        let uint8, int32, float64, sourceText, sourceTextLatin,
            sourceStartPos = 0, firstNonAsciiPos = 0, lastNonAsciiCharEndPos = 0;

        let parent = null;

        const {{ fromCharCode }} = String,
            {{ utf8Slice, latin1Slice }} = Buffer.prototype;

        const STRING_DECODE_CROSSOVER = 64;

        // Arrays used by `deserializeStrSlow` for passing to `String.fromCharCode`.
        // These arrays are reused over and over, avoiding allocating a new temporary array for each string.
        const stringDecodeArrays = new Array(STRING_DECODE_CROSSOVER + 1).fill(null);
        for (let i = 0; i <= STRING_DECODE_CROSSOVER; i++) {{
            stringDecodeArrays[i] = new Array(i).fill(0);
        }}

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
                        let loc = this.#loc;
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

        export const deserializeProgramShellOnly = (buffer, onNeedBody, onSetBody) => {{
            uint8 = buffer;
            const {{ int32 }} = buffer,
                pos = int32[{data_pointer_pos_32}],
                start = int32[{program_span_start_pos32}],
                end = int32[{program_span_end_pos32}],
                sourceType = deserializeModuleKind({program_module_kind_pos}),
                node = new AstNode('Program');
            uint8 = undefined;
            Object.defineProperty(node, 'body', {{
                get() {{
                    return onNeedBody(node);
                }},
                set(v) {{
                    Object.defineProperty(node, 'body', {{
                        value: v,
                        writable: true,
                        enumerable: true,
                        configurable: true,
                    }});
                    onSetBody(node);
                }},
                enumerable: true,
                configurable: true,
            }});
            node.sourceType = sourceType;
            Object.defineProperty(node, 'comments', {{
                get() {{
                    if (comments === null) initComments();
                    return comments;
                }},
                enumerable: true,
                configurable: true,
            }});
            Object.defineProperty(node, 'tokens', {{
                get() {{
                    if (tokens === null) initTokens();
                    return tokens;
                }},
                enumerable: true,
                configurable: true,
            }});
            node.start = start;
            node.end = end;
            node.range = [start, end];
            node.parent = null;
            return node;
        }};

        export const populateProgramBodyOnly = (program, buffer, sourceText, sourceStartPos, sourceByteLen) => {{
            return deserializeWith(buffer, sourceText, sourceStartPos, sourceByteLen, (pos) => {{
                parent = program;
                let body = deserializeVecDirective({program_directives_pos});
                body = deserializeVecStatement({program_body_pos}, body);
                parent = null;
                Object.defineProperty(program, 'body', {{
                    value: body,
                    writable: true,
                    enumerable: true,
                    configurable: true,
                }});
                return body;
            }});
        }};
        /* END_IF */

        export const resetBuffer = () => {{
            // Clear buffer and source text strings to allow them to be garbage collected
            uint8 = int32 = float64 = sourceText = sourceTextLatin = undefined;
        }};

        const deserializeWith = (buffer, sourceTextInput, sourceStartPosInput, sourceByteLen, deserialize) => {{
            uint8 = buffer;
            int32 = buffer.int32;
            float64 = buffer.float64;

            sourceText = sourceTextInput;
            sourceStartPos = sourceStartPosInput;

            // Get positions of first non-ASCII byte, and end of last non-ASCII character, in source region.
            // Rust side writes their offsets relative to start of source text into `RawTransferMetadata`.
            // If source text is all ASCII, they're the end and the start of source text respectively.
            // Source text is after all other strings in the buffer, so strings which start at or after
            // `lastNonAsciiCharEndPos` are within source text, and all ASCII.
            // Strings within source text which end at or before `firstNonAsciiPos` are also all ASCII.
            // These strings can be sliced from `sourceTextLatin`.
            firstNonAsciiPos = sourceStartPos + int32[{first_non_ascii_offset_pos_32}];
            lastNonAsciiCharEndPos = sourceStartPos + int32[{last_non_ascii_char_end_offset_pos_32}];

            // Decode source text as Latin-1 (or reuse `sourceText` if it's all ASCII)
            const sourceIsAscii = sourceText.length === sourceByteLen;
            if (sourceIsAscii === true) {{
                sourceTextLatin = sourceText;
            }} else {{
                sourceTextLatin = latin1Slice.call(uint8, sourceStartPos, sourceStartPos + sourceByteLen);
            }}

            const data = deserialize(int32[{data_pointer_pos_32}]);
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

        export declare function deserializeProgramShellOnly(
            buffer: BufferWithArrays,
            onNeedBody: (program: Program) => Program['body'],
            onSetBody: (program: Program) => void,
        ): Program;

        export declare function populateProgramBodyOnly(
            program: Program,
            buffer: BufferWithArrays,
            sourceText: string,
            sourceStartPosInput: number,
            sourceByteLen: number,
        ): Program['body'];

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

    for type_def in &schema.types {
        match type_def {
            TypeDef::Struct(struct_def) => {
                generate_struct(struct_def, &mut code, span_type_id, estree_derive_id, schema);
            }
            TypeDef::Enum(enum_def) => {
                generate_enum(enum_def, &mut code, estree_derive_id, schema);
            }
            TypeDef::Primitive(primitive_def) => {
                generate_primitive(primitive_def, &mut code, schema);
            }
            TypeDef::Option(option_def) => {
                generate_option(option_def, &mut code, estree_derive_id, schema);
            }
            TypeDef::Vec(vec_def) => {
                generate_vec(
                    vec_def,
                    &mut code,
                    concat_target_vec_ids.contains(&vec_def.id),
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
    span_type_id: TypeId,
    estree_derive_id: DeriveId,
    schema: &Schema,
) {
    if !struct_def.generates_derive(estree_derive_id) || struct_def.estree.skip {
        return;
    }

    let fn_name = struct_def.deser_name(schema);
    let mut generator = StructDeserializerGenerator::new(span_type_id, schema);

    let body = struct_def.estree.via.as_deref().and_then(|converter_name| {
        let converter = schema.meta_by_name(converter_name);
        generator.apply_converter(converter, struct_def, 0).map(|(value, _)| {
            let preamble = if generator.inline_preamble.is_empty() {
                generator.assignments_preamble.as_slice()
            } else {
                generator.inline_preamble.as_slice()
            };

            if preamble.is_empty() {
                format!("return {value};")
            } else {
                let preamble = preamble.join("");
                format!(
                    "
                        {preamble}
                        return {value};
                    "
                )
            }
        })
    });

    let body = body.unwrap_or_else(|| {
        let mut inline_preamble_str = String::new();
        let mut fields_str = String::new();
        let mut assignments_preamble_str = String::new();
        let mut assignments_str = String::new();

        generator.generate_struct_fields(struct_def, 0, DeserializerType::Both);

        let needs_parent_field =
            generator.fields.contains_key("type") && !struct_def.estree.no_parent;

        let mut all_fields_inline = true;
        for (field_name, StructFieldValue { value, deser_type, inline }) in generator.fields {
            if let Some(value) = value.strip_prefix("...") {
                assert!(inline, "Spread fields must be inlined");
                match deser_type {
                    DeserializerType::Both => write_it!(fields_str, "...{value},"),
                    DeserializerType::JsOnly => write_it!(fields_str, "...(!IS_TS && {value}),"),
                    DeserializerType::TsOnly => write_it!(fields_str, "...(IS_TS && {value}),"),
                }
            } else if inline || !needs_parent_field {
                let value: Cow<str> =
                    if generator.inline_assignment_field_names.contains(&field_name) {
                        // Use inline assignment pattern: `let x; return { x: x = value };`
                        // This allows minifiers to eliminate the variable when RANGE is false.
                        write_it!(inline_preamble_str, "let {field_name};\n");
                        Cow::Owned(format!("{field_name} = {value}"))
                    } else if generator.dependent_field_names.contains(&field_name) {
                        write_it!(inline_preamble_str, "const {field_name} = {value};\n");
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
                all_fields_inline = false;

                let value = if generator.dependent_field_names.contains(&field_name) {
                    write_it!(assignments_preamble_str, "const {field_name} = {value};\n");
                    &field_name
                } else {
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

        for preamble_part in generator.inline_preamble {
            inline_preamble_str.push_str(preamble_part.trim());
        }

        for preamble_part in generator.assignments_preamble {
            assignments_preamble_str.push_str(preamble_part.trim());
        }

        let mut parent_assignment_str = "";
        if needs_parent_field {
            fields_str.push_str("...(PARENT && { parent }),\n");

            if !all_fields_inline {
                inline_preamble_str.push_str("const previousParent = parent;\n");
                parent_assignment_str = "parent = ";
                assignments_str.push_str("if (PARENT) parent = previousParent;\n");
            }
        }

        format!(
            "
            {inline_preamble_str}
            const node = {parent_assignment_str} {{
                {fields_str}
            }};
            {assignments_preamble_str}
            {assignments_str}
            return node;
        "
        )
    });

    #[rustfmt::skip]
    write_it!(code, "
        const {fn_name} = (pos) => {{
            {body}
        }};
    ");
}

struct StructDeserializerGenerator<'s> {
    /// Dependencies - fields that must be computed before they're used
    dependent_field_names: FxHashSet<String>,
    /// Fields that should use inline assignment pattern: `let x; return { x: x = value };`
    /// This allows minifiers to eliminate unused variables when RANGE is false.
    inline_assignment_field_names: FxHashSet<String>,
    /// Preamble before object definition
    inline_preamble: Vec<String>,
    /// Preamble before assignments
    assignments_preamble: Vec<String>,
    /// Fields, keyed by fields name (field name in ESTree AST)
    fields: FxIndexMap<String, StructFieldValue>,
    /// `TypeId` for `Span`
    span_type_id: TypeId,
    /// Schema
    schema: &'s Schema,
}

struct StructFieldValue {
    /// Value of the field
    value: String,
    /// Which deserializer(s) should include this field
    deser_type: DeserializerType,
    /// `true` if value can be inlined in object definition
    inline: bool,
}

impl<'s> StructDeserializerGenerator<'s> {
    fn new(span_type_id: TypeId, schema: &'s Schema) -> Self {
        Self {
            dependent_field_names: FxHashSet::default(),
            inline_assignment_field_names: FxHashSet::default(),
            inline_preamble: vec![],
            assignments_preamble: vec![],
            fields: FxIndexMap::default(),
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
                    deser_type: DeserializerType::Both,
                    inline: true,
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
                        deser_type,
                        inline: true,
                    },
                );

                // Use inline assignment for `start` and `end` so minifiers can eliminate
                // them when RANGE is false. Pattern: `let start, end; { start: start = v1, end: end = v2 }`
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

        let mut inline = false;
        let value = if concat_field_count > 1 {
            // Concatenate fields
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
                self.assignments_preamble.push(format!(
                    "const {field_name} = int32[{first_len_pos32}] === 0 ? {second_fn}({second_pos}) : {second_fn}({second_pos}, {first_fn}({first_pos}));"
                ));
            } else {
                for (index, &field) in concat_fields[..concat_field_count].iter().enumerate() {
                    let field_pos = pos_offset(struct_offset + field.offset_64());
                    match field.type_def(self.schema) {
                        TypeDef::Vec(vec_def) => {
                            let field_fn = vec_def.deser_name(self.schema);
                            if index == 0 {
                                self.assignments_preamble
                                    .push(format!("let {field_name} = {field_fn}({field_pos});"));
                            } else {
                                self.assignments_preamble.push(format!(
                                    "{field_name} = {field_fn}({field_pos}, {field_name});"
                                ));
                            }
                        }
                        TypeDef::Option(option_def) => {
                            let option_field_name = get_struct_field_name(field).to_string();
                            let field_fn = option_def.deser_name(self.schema);
                            self.assignments_preamble.push(format!(
                                "const {option_field_name} = {field_fn}({field_pos});"
                            ));
                            if index == 0 {
                                self.assignments_preamble.push(format!(
                                    "let {field_name} = {option_field_name} === null ? [] : [{option_field_name}];"
                                ));
                            } else {
                                self.assignments_preamble.push(format!(
                                    "if ({option_field_name} !== null) {field_name}.push({option_field_name});"
                                ));
                            }
                        }
                        _ => panic!("Cannot append: `{}::{}`", struct_def.name(), field.name()),
                    }
                }
            }

            field_name.clone()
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

            inline = true;
            self.dependent_field_names.insert("start".to_string());
            self.dependent_field_names.insert("end".to_string());

            format!("{prefix}sourceText.slice(start, end)")
        } else if let Some(converter_name) = &field.estree.via {
            let converter = self.schema.meta_by_name(converter_name);
            let (value, can_inline) =
                self.apply_converter(converter, struct_def, struct_offset).unwrap();
            inline = can_inline;
            value
        } else if let Some(value) = self.generate_str_field(&field_name, field_type, field_offset) {
            // Strings are primitives, so can be inlined into object literal
            inline = true;
            value
        } else {
            // Primitives and fieldless enums can be inlined into object literal,
            // because they don't have a `parent` field
            inline = match field_type.innermost_type(self.schema) {
                TypeDef::Primitive(_) => true,
                TypeDef::Enum(enum_def) => enum_def.is_fieldless(),
                _ => false,
            };

            generate_deser_expr(field_type, PosExpr::Offset(field_offset), self.schema)
        };

        self.fields.insert(field_name, StructFieldValue { value, deser_type, inline });
    }

    /// Generate deserializer for a string field (`&str`, `Str`, `Ident` or `JSStr`),
    /// with the fast path of `deserializeStr` / `deserializeJSStr` inlined.
    ///
    /// Adds declarations of the string's position and length to the preamble, and returns an expression
    /// which slices the string from `sourceTextLatin` if it starts at or after the end of the last
    /// non-ASCII character in source text, and otherwise calls the slow path deserializer.
    ///
    /// Returns `None` if field is not a string.
    fn generate_str_field(
        &mut self,
        field_name: &str,
        field_type: &TypeDef,
        field_offset: u32,
    ) -> Option<String> {
        let primitive_def = field_type.as_primitive()?;

        let is_js_str = match primitive_def.name() {
            "&str" | "Str" | "Ident" => false,
            "JSStr" => true,
            _ => return None,
        };

        let str_pos = format!("{field_name}StrPos");
        let str_len = format!("{field_name}StrLen");

        // `JSStr` has its pointer and length at same offsets as `&str`
        self.inline_preamble.push(format!(
            "const {str_pos} = int32[{}], {str_len} = int32[{}];",
            pos_offset_shift(field_offset, 2),
            pos_offset_shift(field_offset + STR_LEN_OFFSET, 2),
        ));

        let slow_deser = if is_js_str {
            // `deserializeJSStrSlow` needs position of the `JSStr`, to read its lone surrogates flag
            let pos = pos_offset(field_offset);
            format!("deserializeJSStrSlow({pos}, {str_pos}, {str_len})")
        } else {
            format!("deserializeStrSlow({str_pos}, {str_len})")
        };

        Some(format!(
            "{str_pos} >= lastNonAsciiCharEndPos \
                ? sourceTextLatin.substr({str_pos} - sourceStartPos, {str_len}) \
                : {slow_deser}"
        ))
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

        let (value, inline) = self.apply_converter(converter, struct_def, struct_offset).unwrap();
        self.fields.insert(field_name.to_string(), StructFieldValue { value, deser_type, inline });
    }

    fn apply_converter(
        &mut self,
        converter: &MetaType,
        struct_def: &StructDef,
        struct_offset: u32,
    ) -> Option<(String, bool)> {
        let raw_deser = converter.estree.raw_deser.as_deref()?;
        let inline = converter.estree.raw_deser_inline;

        let value = THIS_REGEX.replace_all(raw_deser, ThisReplacer::new(self));
        // Resolve `POS_OFFSET` / `POS` before `DESER` so `DESER_REGEX` sees normalized `pos (+ N)` args
        let value = POS_OFFSET_REGEX
            .replace_all(&value, PosOffsetReplacer::new(self, struct_def, struct_offset));
        let value = POS_REGEX.replace_all(&value, PosReplacer::new(struct_offset));
        let value = DESER_REGEX.replace_all(&value, DeserReplacer::new(self.schema));
        let value = value.cow_replace("SOURCE_TEXT", "sourceText");

        let value = if let Some((preamble, value)) = value.trim().rsplit_once('\n') {
            if inline {
                self.inline_preamble.push(preamble.to_string());
            } else {
                self.assignments_preamble.push(preamble.to_string());
            }
            value.trim().to_string()
        } else {
            value.trim().to_string()
        };
        Some((value, inline))
    }
}

/// Generate deserialize function for an enum.
fn generate_enum(
    enum_def: &EnumDef,
    code: &mut String,
    estree_derive_id: DeriveId,
    schema: &Schema,
) {
    if !enum_def.generates_derive(estree_derive_id) || enum_def.estree.skip {
        return;
    }

    let fn_name = enum_def.deser_name(schema);
    let payload_offset = enum_def.layout_64().align;

    let body = if let Some(converter_name) = &enum_def.estree.via {
        apply_converter_for_enum(converter_name, 0, schema)
    } else {
        None
    };

    let body = body.unwrap_or_else(|| {
        let mut variants = enum_def
            .all_variants(schema)
            .filter(|variant| !should_skip_enum_variant(variant))
            .collect::<Vec<_>>();
        variants.sort_by_key(|variant| variant.discriminant);

        // Hoist the single pointer load before the switch when every variant is a `Box` / `Pointer`,
        // avoiding repeated pointer loads across multiple switch arms.
        let all_boxed = variants.len() >= 2
            && variants.iter().all(|variant| {
                variant.estree.via.is_none()
                    && variant
                        .field_type(schema)
                        .is_some_and(|ty| boxed_inner_type(ty, schema).is_some())
            });

        let mut switch_cases = String::new();
        for variant in variants {
            write_it!(switch_cases, "case {}: ", variant.discriminant);

            if let Some(converter_name) = &variant.estree.via {
                let ret = apply_converter_for_enum(converter_name, payload_offset, schema).unwrap();
                switch_cases.push_str(&ret);
            } else if let Some(variant_type) = variant.field_type(schema) {
                let deser = if all_boxed {
                    let inner_type = boxed_inner_type(variant_type, schema).unwrap();
                    generate_deser_expr(inner_type, PosExpr::Expr("payloadPos"), schema)
                } else {
                    generate_deser_expr(variant_type, PosExpr::Offset(payload_offset), schema)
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

        let prelude = if all_boxed {
            assert!(payload_offset.is_multiple_of(4));
            let ptr_pos32 = pos_offset_shift(payload_offset, 2);
            format!("const payloadPos = int32[{ptr_pos32}];")
        } else {
            String::new()
        };

        format!(
            "
            {prelude}
            switch(uint8[pos]) {{
                {switch_cases}
                default: return null;
            }}
            "
        )
    });

    #[rustfmt::skip]
    write_it!(code, "
        const {fn_name} = (pos) => {{
            {body}
        }};
    ");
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
            const pos32 = pos >> 2;
            return (int32[pos32] >>> 0)
                + (int32[pos32 + 1] >>> 0) * /* 2^32 */ 4294967296;
        ",
        // Will be approximate if larger than `Number.MAX_SAFE_INTEGER`
        #[rustfmt::skip]
        "u128" => "
            const pos32 = pos >> 2;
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
                function deserializeStrSlow(pos, len) {{
                    {STR_SLOW_DESERIALIZER_BODY}
                }}
            ");
            STR_DESERIALIZER_BODY
        }
        "JSStr" => {
            // Slow path is in a separate function, as for `&str`.
            // If string contains no lone surrogates, it's valid UTF-8, so use `&str`'s slow path.
            #[rustfmt::skip]
            write_it!(code, "
                function deserializeJSStrSlow(pos, strPos, strLen) {{
                    if (uint8[pos + 12] === 0) return deserializeStrSlow(strPos, strLen);
                    const buffer = uint8;
                    {WTF8_DESERIALIZER_BODY}
                }}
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
static STR_DESERIALIZER_BODY: &str = "
    const pos32 = pos >> 2,
        len = int32[pos32 + 2];
    pos = int32[pos32];

    // String which starts at or after end of last non-ASCII character in source text
    // is within source text, and all ASCII. So slice it from `sourceTextLatin`.
    if (pos >= lastNonAsciiCharEndPos) return sourceTextLatin.substr(pos - sourceStartPos, len);

    return deserializeStrSlow(pos, len);
";

/// Body of `deserializeJSStr` (fast path). Same fast path as `deserializeStr`.
static JS_STR_DESERIALIZER_BODY: &str = "
    const pos32 = pos >> 2,
        strPos = int32[pos32],
        len = int32[pos32 + 2];

    // String which starts at or after end of last non-ASCII character in source text
    // is within source text, and all ASCII. So slice it from `sourceTextLatin`.
    if (strPos >= lastNonAsciiCharEndPos) return sourceTextLatin.substr(strPos - sourceStartPos, len);

    return deserializeJSStrSlow(pos, strPos, len);
";

/// Body of `deserializeStrSlow`, for strings which don't start in the ASCII tail of source text.
/// `pos` is position of the string's bytes, and `len` is its length.
static STR_SLOW_DESERIALIZER_BODY: &str = "
    const end = pos + len;

    // String which is within source text and ends at or before first non-ASCII character in source text
    // is all ASCII. So slice it from `sourceTextLatin`.
    //
    // Note: Tried reducing this check to a single branch by making the comparison the equivalent of this Rust:
    // `end.wrapping_sub(sourceStartPos) <= firstNonAsciiOffset`.
    //
    // The JS versions tried were:
    // - `((end - sourceStartPos) >>> 0) <= firstNonAsciiOffset`
    // - `((end - sourceStartPos) & 0x7FFF_FFFF) <= firstNonAsciiOffset`
    // But it turned out that these are both slower by 5-10% on files which are all ASCII.
    //
    // `>>>` is slower as V8 can't assume result fits in an SMI (which is a 32-bit *signed* integer),
    // as result could be greater or equal to `2 ** 31`. So it converts both the comparison's operands to `float64`s
    // and does float compare (which is slower than integer compare).
    //
    // `& 0x7FFF_FFFF` is slower as it has a longer chain of data dependencies than the 2 independent
    // branch comparisons.
    //
    // Both branches are very predictable, so 2 branches wins.
    const isInSourceRegion = pos >= sourceStartPos;
    if (isInSourceRegion && end <= firstNonAsciiPos) {
        return sourceTextLatin.substr(pos - sourceStartPos, len);
    }

    if (len === 0) return '';

    // Use `utf8Slice` for strings longer than 64 bytes
    if (len > STRING_DECODE_CROSSOVER) return utf8Slice.call(uint8, pos, end);

    // If string is in source region, use slice of `sourceTextLatin` if all ASCII
    if (isInSourceRegion) {
        // Check if all bytes are ASCII, use `utf8Slice` if not.
        //
        // Check 16 bytes at a time. Read blocks of 4 `int32`s, starting with the aligned `int32`
        // which contains the first byte of the string. The blocks can include up to 3 bytes before
        // the string, and up to 15 bytes after it, so a non-ASCII byte just outside the string
        // produces a false positive. Non-ASCII characters are rare, and a false positive only causes
        // an unnecessary call to `utf8Slice`, not an incorrect result. So checking 16 bytes at a time
        // is a net win, despite occasional false positives.
        //
        // The reads stay within the source text, and memory just before and after it which has been
        // written to, so they can't touch uncommitted memory:
        //
        // - Start of source text is aligned on 64 (`SOURCE_ALIGNMENT`), or source text is a section
        //   of a larger source text whose start is (e.g. source text after a BOM, or a `<script>`
        //   section of a Vue file). So the bytes before the start of the source text, back to
        //   a multiple of 4, are part of the larger source text.
        //
        // - The source text (or the larger source text containing it) is followed by 64 bytes
        //   of zero padding (`SOURCE_PADDING`). So the 15 bytes after the end of the source text
        //   are part of the larger source text, or of the padding. Zero padding can't produce
        //   a false positive.
        //
        // Combine the `int32`s with `|`, and check for non-ASCII bytes once at the end.
        // That's cheaper than checking each block, and non-ASCII strings are rare,
        // so exiting the loop early would rarely gain anything.
        //
        // `len` is not 0 (checked above), so string covers at least 1 `int32`.
        const endPos32 = (end + 3) >> 2;
        let pos32 = pos >> 2,
            bits = 0;
        do {
            bits |= int32[pos32] | int32[pos32 + 1] | int32[pos32 + 2] | int32[pos32 + 3];
        } while ((pos32 += 4) < endPos32);

        if ((bits & 0x80808080) !== 0) return utf8Slice.call(uint8, pos, end);

        // String is all ASCII, so slice from `sourceTextLatin`
        return sourceTextLatin.substr(pos - sourceStartPos, len);
    }

    // String is not in source region - use `fromCharCode.apply` with a temp array of correct length.
    // Copy bytes into temp array, and combine them with `|` to check for non-ASCII bytes once at the end.
    // If any byte is non-ASCII, use `utf8Slice`.
    //
    // This loop is byte-by-byte, because strings outside source text contain arbitrary AST data
    // or uninitialized bytes before/after them, so false positives are far more likely.
    //
    // `len` is not 0 (checked above), so string has at least 1 byte.
    const arr = stringDecodeArrays[len];

    let i = 0,
        bits = 0;
    do {
        bits |= arr[i] = uint8[pos + i];
    } while (++i < len);

    if (bits >= 128) return utf8Slice.call(uint8, pos, end);

    // Call `fromCharCode` with temp array
    return fromCharCode.apply(null, arr);
";

/// Decode canonical WTF-8 into a JavaScript string, including lone surrogates.
/// The caller provides `buffer`, `int32`, and the address of a `JSStr` in `pos`.
/// UTF-8 values use the existing string decoder before reaching this slow path.
pub(super) static WTF8_DESERIALIZER_BODY: &str = "
    const pos32 = pos >> 2,
        len = int32[pos32 + 2];
    pos = int32[pos32];
    const end = pos + len;
    let out = '';
    while (pos < end) {
        const first = buffer[pos++];
        let codePoint;
        if (first < 0x80) {
            codePoint = first;
        } else if (first < 0xE0) {
            codePoint = ((first & 0x1F) << 6) | (buffer[pos++] & 0x3F);
        } else if (first < 0xF0) {
            codePoint = ((first & 0x0F) << 12)
                | ((buffer[pos++] & 0x3F) << 6) | (buffer[pos++] & 0x3F);
        } else {
            codePoint = ((first & 7) << 18) | ((buffer[pos++] & 0x3F) << 12)
                | ((buffer[pos++] & 0x3F) << 6) | (buffer[pos++] & 0x3F);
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
    estree_derive_id: DeriveId,
    schema: &Schema,
) {
    let inner_type = option_def.inner_type(schema);
    if should_skip_innermost_type(inner_type, estree_derive_id, schema) {
        return;
    }

    let fn_name = option_def.deser_name(schema);

    let (none_condition, payload_offset) =
        get_option_none_condition_and_offset(option_def, inner_type, 0);
    let inner_deser = generate_deser_expr(inner_type, PosExpr::Offset(payload_offset), schema);

    #[rustfmt::skip]
    write_it!(code, "
        const {fn_name} = (pos) => {{
            return ({none_condition}) ? null : {inner_deser};
        }};
    ");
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
            1 => format!("uint8[{}] === {}", pos_offset(niche_offset), niche.value()),
            // 2 => format!("uint16[{}] === {}", pos_offset_shift(offset, 1), niche.value()),
            4 => format!("int32[{}] === {}", pos_offset_shift(niche_offset, 2), niche.value()),
            8 if niche.is_pointer => {
                // `None` is a null pointer. Checking the bottom 32 bits of the pointer are 0
                // is sufficient, because a non-null pointer never has its bottom 32 bits all 0:
                //
                // - Raw transfer buffer is aligned on 4 GiB, so the bottom 32 bits of a pointer
                //   into the buffer are its offset within the buffer. Fixed-size allocators
                //   never allocate in the first `MIN_CHUNK_START_OFFSET` bytes of the buffer,
                //   and source text never starts there either. So the offset is never 0.
                //
                // - Pointers outside the buffer can only be dangling pointers in empty strings
                //   and empty `Vec`s. Dangling pointers are small non-zero values
                //   e.g. `0x1` for `""`, `align_of::<T>()` for an empty `Vec<T>`.
                assert_eq!(niche.value(), 0);
                format!("int32[{}] === 0", pos_offset_shift(niche_offset, 2))
            }
            8 => {
                let value = niche.value();
                format!(
                    "int32[{}] === {} && int32[{}] === {}",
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
        (format!("uint8[{}] === 0", pos_offset(offset)), offset + inner_layout.align)
    }
}

/// Generate deserialize function for a `Vec`.
///
/// Elements are pushed onto `arr` if it is provided, or onto a new array otherwise.
fn generate_vec(
    vec_def: &VecDef,
    code: &mut String,
    is_concat_target: bool,
    estree_derive_id: DeriveId,
    schema: &Schema,
) {
    let inner_type = vec_def.inner_type(schema);
    if should_skip_innermost_type(inner_type, estree_derive_id, schema) {
        return;
    }

    let fn_name = vec_def.deser_name(schema);
    let inner_deser = generate_deser_expr(inner_type, PosExpr::Offset(0), schema);
    let inner_type_size = inner_type.layout_64().size;

    let ptr_pos32 = pos32_offset(VEC_PTR_FIELD_OFFSET);
    let len_pos32 = pos32_offset(VEC_LEN_FIELD_OFFSET);

    if is_concat_target {
        #[rustfmt::skip]
        write_it!(code, "
            const {fn_name} = (pos, arr) => {{
                const pos32 = pos >> 2;
                const len = int32[{len_pos32}];
                if (len === 0) return arr === undefined ? [] : arr;
                pos = int32[{ptr_pos32}];
                let i = 0;
                if (arr === undefined || arr.length === 0) {{
                    arr = Array(len);
                }} else {{
                    i = arr.length;
                    arr.length = i + len;
                }}
                const end = i + len;
                for (; i < end; i++) {{
                    arr[i] = {inner_deser};
                    pos += {inner_type_size};
                }}
                return arr;
            }};
        ");
    } else {
        #[rustfmt::skip]
        write_it!(code, "
            const {fn_name} = (pos) => {{
                const pos32 = pos >> 2;
                const len = int32[{len_pos32}];
                if (len === 0) return [];
                pos = int32[{ptr_pos32}];
                const arr = Array(len);
                for (let i = 0; i < len; i++) {{
                    arr[i] = {inner_deser};
                    pos += {inner_type_size};
                }}
                return arr;
            }};
        ");
    }
}

/// Byte position expression in generated deserializer JS.
#[derive(Clone, Copy)]
enum PosExpr<'a> {
    /// `pos + offset` (or `pos` when `offset == 0`).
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
fn is_inlined_type(type_def: &TypeDef, schema: &Schema) -> bool {
    match type_def {
        TypeDef::Primitive(primitive_def) => {
            InlinedPrimitive::from_def(primitive_def, schema).is_some()
        }
        TypeDef::Box(_) | TypeDef::Pointer(_) => true,
        TypeDef::Cell(cell_def) => is_inlined_type(cell_def.inner_type(schema), schema),
        _ => false,
    }
}

/// Generate an inlined deserializer expression for trivial types (`bool`, `u8`, `u32`, `i32`,
/// `f64`, `Box`, `Pointer`, and `Cell` wrappers around them), or `None` if the type uses a
/// dedicated deserializer function.
///
/// Returned expressions are parenthesized when needed so they are safe in any expression context.
fn generate_inline_deser_expr(
    type_def: &TypeDef,
    pos: PosExpr<'_>,
    schema: &Schema,
) -> Option<String> {
    if let Some(inner_type) = boxed_inner_type(type_def, schema) {
        let ptr = format!("int32[{}]", pos.pos_shifted(2));
        return Some(generate_deser_expr(inner_type, PosExpr::Expr(&ptr), schema));
    }
    match type_def {
        TypeDef::Primitive(primitive_def) => {
            InlinedPrimitive::from_def(primitive_def, schema).map(|kind| match kind {
                InlinedPrimitive::Bool => format!("(uint8[{}] === 1)", pos.pos()),
                InlinedPrimitive::U8 => format!("uint8[{}]", pos.pos()),
                InlinedPrimitive::U32 => format!("(int32[{}] >>> 0)", pos.pos_shifted(2)),
                InlinedPrimitive::I32 => format!("int32[{}]", pos.pos_shifted(2)),
                InlinedPrimitive::F64 => format!("float64[{}]", pos.pos_shifted(3)),
            })
        }
        TypeDef::Cell(cell_def) => {
            generate_inline_deser_expr(cell_def.inner_type(schema), pos, schema)
        }
        _ => None,
    }
}

/// Generate a JS expression to deserialize `type_def` at `pos`.
fn generate_deser_expr(type_def: &TypeDef, pos: PosExpr<'_>, schema: &Schema) -> String {
    generate_inline_deser_expr(type_def, pos, schema)
        .unwrap_or_else(|| format!("{}({})", type_def.deser_name(schema), pos.pos()))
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
/// * Otherwise -> `pos + <offset>` (e.g. `pos + 8`).
pub(super) fn pos_offset<O>(offset: O) -> Cow<'static, str>
where
    O: TryInto<u64>,
    <O as TryInto<u64>>::Error: Debug,
{
    let offset = offset.try_into().unwrap();
    if offset == 0 { Cow::Borrowed("pos") } else { format_cow!("pos + {offset}") }
}

/// Generate pos offset and shift string.
///
/// * If `offset == 0` and `shift == 0` -> `pos`.
/// * If `offset == 0` -> `pos >> <shift>` (e.g. `pos >> 2`).
/// * If `shift == 0` -> `pos + <offset>` (e.g. `pos + 8`).
/// * Otherwise -> `(pos >> <shift>) + <offset shifted>` (e.g. `(pos >> 2) + 2`).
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
        (_, 0) => format_cow!("pos + {offset}"),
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

/// Get `raw_deser` for converter and replace `POS`, `DESER` and `SOURCE_TEXT` within it.
///
/// Returns `None` if converter is not annotated `#[estree(raw_deser = "...")]`.
fn apply_converter_for_enum(converter_name: &str, offset: u32, schema: &Schema) -> Option<String> {
    let converter = schema.meta_by_name(converter_name);
    let raw_deser = converter.estree.raw_deser.as_deref()?;

    // Resolve `POS` before `DESER` so `DESER_REGEX` sees normalized `pos (+ N)` args
    let value = POS_REGEX.replace_all(raw_deser, PosReplacer::new(offset));
    let value = DESER_REGEX.replace_all(&value, DeserReplacer::new(schema));
    let value = value.cow_replace("SOURCE_TEXT", "sourceText");
    let value = if let Some((preamble, value)) = value.trim().rsplit_once('\n') {
        format!("{preamble} return {value};")
    } else {
        format!("return {value};")
    };

    Some(value)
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

static DESER_REGEX: Lazy<Regex> =
    lazy_regex!(r"DESER\[([A-Za-z0-9<>_]+)\](?:\(\s*(pos(?:\s*\+\s*(\d+))?)\s*\))?");

struct DeserReplacer<'s> {
    schema: &'s Schema,
}

impl<'s> DeserReplacer<'s> {
    fn new(schema: &'s Schema) -> Self {
        Self { schema }
    }
}

impl Replacer for DeserReplacer<'_> {
    fn replace_append(&mut self, caps: &Captures, dst: &mut String) {
        assert_eq!(caps.len(), 4);
        let type_name = caps.get(1).unwrap().as_str();
        let type_def = self.schema.type_by_name(type_name);
        if caps.get(2).is_some() {
            let offset = caps.get(3).map_or(0, |m| m.as_str().parse::<u32>().unwrap());
            dst.push_str(&generate_deser_expr(type_def, PosExpr::Offset(offset), self.schema));
        } else {
            assert!(
                !is_inlined_type(type_def, self.schema),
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

static POS_OFFSET_REGEX: Lazy<Regex> = lazy_regex!(
    r"POS_OFFSET(?:<([A-Za-z]+)>)?\.([a-zA-Z_]+(?:\.[a-zA-Z_]+)*)(?:\s*(\+|>>)\s*(\d+))?"
);

struct PosOffsetReplacer<'s, 'd> {
    schema: &'s Schema,
    struct_def: &'d StructDef,
    struct_offset: u32,
}

impl<'s, 'd> PosOffsetReplacer<'s, 'd> {
    fn new(
        generator: &StructDeserializerGenerator<'s>,
        struct_def: &'d StructDef,
        struct_offset: u32,
    ) -> Self {
        Self { schema: generator.schema, struct_def, struct_offset }
    }
}

impl Replacer for PosOffsetReplacer<'_, '_> {
    fn replace_append(&mut self, caps: &Captures, dst: &mut String) {
        assert_eq!(caps.len(), 5);

        let struct_def = if let Some(struct_name) = caps.get(1) {
            self.schema.type_by_name(struct_name.as_str()).as_struct().unwrap()
        } else {
            self.struct_def
        };

        let mut field_names = caps.get(2).unwrap().as_str().split('.');
        let field_name = field_names.next().unwrap();
        let field = struct_def.field_by_name(field_name);
        let mut offset = self.struct_offset + field.offset_64();
        let mut type_def = field.type_def(self.schema);
        for field_name in field_names {
            let struct_def = type_def.as_struct().unwrap();
            let field = struct_def.field_by_name(field_name);
            offset += field.offset_64();
            type_def = field.type_def(self.schema);
        }

        if let Some(operator) = caps.get(3) {
            let right = str::parse::<u32>(caps.get(4).unwrap().as_str()).unwrap();

            if operator.as_str() == ">>" {
                if offset == 0 {
                    write_it!(dst, "pos >> {right}");
                } else {
                    let offset_shifted = offset >> right;
                    write_it!(dst, "(pos >> {right}) + {offset_shifted}");
                }
                return;
            }

            offset += right;
        }

        if offset == 0 {
            write_it!(dst, "pos");
        } else {
            write_it!(dst, "pos + {offset}");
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
    /// Offset within buffer of `bool` indicating if exact per-file ESTree node mask is populated
    has_node_mask_pos: u32,
    /// Offsets within buffer of the 6 `u32` words of the 192-bit ESTree node mask
    node_mask_0_pos: u32,
    node_mask_1_pos: u32,
    node_mask_2_pos: u32,
    node_mask_3_pos: u32,
    node_mask_4_pos: u32,
    node_mask_5_pos: u32,
    /// Offset within buffer of `u32` containing position of lexer `Token`s
    tokens_offset_pos: u32,
    /// Offset within buffer of `u32` containing number of lexer `Token`s
    tokens_len_pos: u32,
    /// Offset within buffer of `u32` containing offset of first non-ASCII byte in source text
    first_non_ascii_offset_pos: u32,
    /// Offset within buffer of `u32` containing offset of end of last non-ASCII character in source text
    last_non_ascii_char_end_offset_pos: u32,
    /// Offset of `Program` in buffer, relative to position of `RawTransferData`
    program_offset: u32,
    /// Offset of `span` field, relative to position of `Program`
    program_span_offset: u32,
    /// Offset of `directives` `Vec`, relative to position of `Program`
    program_directives_offset: u32,
    /// Offset of `body` `Vec`, relative to position of `Program`
    program_body_offset: u32,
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
        has_node_mask_pos,
        node_mask_0_pos,
        node_mask_1_pos,
        node_mask_2_pos,
        node_mask_3_pos,
        node_mask_4_pos,
        node_mask_5_pos,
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
    let node_mask_0_pos_32 = node_mask_0_pos / 4;
    let node_mask_1_pos_32 = node_mask_1_pos / 4;
    let node_mask_2_pos_32 = node_mask_2_pos / 4;
    let node_mask_3_pos_32 = node_mask_3_pos / 4;
    let node_mask_4_pos_32 = node_mask_4_pos / 4;
    let node_mask_5_pos_32 = node_mask_5_pos / 4;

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
         * Byte offset of the `has_node_mask` flag within the buffer.
         */
        export const HAS_NODE_MASK_FLAG_POS = {has_node_mask_pos};

        /**
         * `Int32Array` indices of the 6 x `u32` words of the 192-bit ESTree node type mask.
         */
        export const NODE_MASK_0_POS_32 = {node_mask_0_pos_32};
        export const NODE_MASK_1_POS_32 = {node_mask_1_pos_32};
        export const NODE_MASK_2_POS_32 = {node_mask_2_pos_32};
        export const NODE_MASK_3_POS_32 = {node_mask_3_pos_32};
        export const NODE_MASK_4_POS_32 = {node_mask_4_pos_32};
        export const NODE_MASK_5_POS_32 = {node_mask_5_pos_32};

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
    let has_node_mask_pos =
        raw_metadata_pos + raw_metadata_struct.field_by_name("has_node_mask").offset_64();
    let node_mask_0_pos =
        raw_metadata_pos + raw_metadata_struct.field_by_name("node_mask_0").offset_64();
    let node_mask_1_pos =
        raw_metadata_pos + raw_metadata_struct.field_by_name("node_mask_1").offset_64();
    let node_mask_2_pos =
        raw_metadata_pos + raw_metadata_struct.field_by_name("node_mask_2").offset_64();
    let node_mask_3_pos =
        raw_metadata_pos + raw_metadata_struct.field_by_name("node_mask_3").offset_64();
    let node_mask_4_pos =
        raw_metadata_pos + raw_metadata_struct.field_by_name("node_mask_4").offset_64();
    let node_mask_5_pos =
        raw_metadata_pos + raw_metadata_struct.field_by_name("node_mask_5").offset_64();
    let tokens_offset_pos =
        raw_metadata_pos + raw_metadata_struct.field_by_name("tokens_offset").offset_64();
    let tokens_len_pos =
        raw_metadata_pos + raw_metadata_struct.field_by_name("tokens_len").offset_64();
    let first_non_ascii_offset_pos =
        raw_metadata_pos + raw_metadata_struct.field_by_name("first_non_ascii_offset").offset_64();
    let last_non_ascii_char_end_offset_pos = raw_metadata_pos
        + raw_metadata_struct.field_by_name("last_non_ascii_char_end_offset").offset_64();

    let program_offset = schema
        .type_by_name("RawTransferData")
        .as_struct()
        .unwrap()
        .field_by_name("program")
        .offset_64();

    let program_struct = schema.type_by_name("Program").as_struct().unwrap();
    let program_span_offset = program_struct.field_by_name("span").offset_64();
    let program_directives_offset = program_struct.field_by_name("directives").offset_64();
    let program_body_offset = program_struct.field_by_name("body").offset_64();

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
        has_node_mask_pos,
        node_mask_0_pos,
        node_mask_1_pos,
        node_mask_2_pos,
        node_mask_3_pos,
        node_mask_4_pos,
        node_mask_5_pos,
        tokens_offset_pos,
        tokens_len_pos,
        first_non_ascii_offset_pos,
        last_non_ascii_char_end_offset_pos,
        program_offset,
        program_span_offset,
        program_directives_offset,
        program_body_offset,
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
    /// Returns declaration of the temp vars which the function needs (`let node$0, node$1;`),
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
            VariableDeclarationKind::Let,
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
                // `() => expr` -> `() => { let node$0; return expr; }`.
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

/// Generate `crates/oxc_linter/src/generated/estree_node_type_mask.rs` mapping each `oxc_ast::AstType`
/// (`0..=AST_TYPE_MAX`) to its 192-bit ESTree node type mask (`[u32; 6]`).
fn generate_estree_node_type_mask_rust(
    oxlint_deser_js: &str,
    schema: &Schema,
    codegen: &Codegen,
) -> TokenStream {
    use rustc_hash::FxHashMap;

    #[derive(Default)]
    struct DeserFnInfo {
        direct_types: Vec<String>,
        dynamic_type_helpers: Vec<String>,
        callees: Vec<String>,
        all_strings: Vec<String>,
    }

    struct DeserFnCollector {
        info: DeserFnInfo,
    }

    impl<'a> Visit<'a> for DeserFnCollector {
        fn visit_new_expression(&mut self, expr: &NewExpression<'a>) {
            if let Expression::Identifier(ident) = &expr.callee
                && ident.name == "AstNode"
                && let Some(first_arg) = expr.arguments.first()
            {
                match first_arg {
                    Argument::StringLiteral(lit) => {
                        if let Some(s) = lit.value.as_str() {
                            self.info.direct_types.push(s.to_owned());
                        }
                    }
                    Argument::CallExpression(call) => {
                        if let Expression::Identifier(helper_ident) = &call.callee {
                            self.info.dynamic_type_helpers.push(helper_ident.name.to_string());
                        }
                    }
                    _ => panic!("Unexpected `new AstNode(...)` argument in generated deserializer"),
                }
            }
            walk::walk_new_expression(self, expr);
        }

        fn visit_call_expression(&mut self, expr: &CallExpression<'a>) {
            if let Expression::Identifier(ident) = &expr.callee
                && ident.name.starts_with("deserialize")
            {
                self.info.callees.push(ident.name.to_string());
            }
            walk::walk_call_expression(self, expr);
        }

        fn visit_string_literal(&mut self, lit: &StringLiteral<'a>) {
            if let Some(s) = lit.value.as_str() {
                self.info.all_strings.push(s.to_owned());
            }
        }
    }

    fn collect_reachable_estree_types(
        fn_name: &str,
        root_struct_name: &str,
        fn_infos: &FxHashMap<String, DeserFnInfo>,
        ast_type_names: &FxHashSet<&str>,
        estree_name_to_id: &FxHashMap<&str, u32>,
        visited: &mut FxHashSet<String>,
        out_ids: &mut Vec<u32>,
    ) {
        if !visited.insert(fn_name.to_string()) {
            return;
        }
        let Some(info) = fn_infos.get(fn_name) else {
            return;
        };
        for name in &info.direct_types {
            let id = *estree_name_to_id
                .get(name.as_str())
                .unwrap_or_else(|| panic!("Unknown ESTree node type `{name}` in `{fn_name}`"));
            out_ids.push(id);
        }
        for helper in &info.dynamic_type_helpers {
            let helper_info = fn_infos
                .get(helper)
                .unwrap_or_else(|| panic!("Missing dynamic type helper `{helper}`"));
            for s in &helper_info.all_strings {
                if let Some(&id) = estree_name_to_id.get(s.as_str()) {
                    out_ids.push(id);
                }
            }
        }
        for callee in &info.callees {
            let callee_plain = callee.strip_prefix("deserialize").unwrap_or("");
            if callee_plain != root_struct_name && !ast_type_names.contains(callee_plain) {
                collect_reachable_estree_types(
                    callee,
                    root_struct_name,
                    fn_infos,
                    ast_type_names,
                    estree_name_to_id,
                    visited,
                    out_ids,
                );
            }
        }
    }

    let sorted_estree_nodes = super::estree_visit::get_sorted_estree_nodes(codegen);
    assert!(
        sorted_estree_nodes.len() <= 192,
        "ESTree node count ({}) exceeds 192-bit mask capacity",
        sorted_estree_nodes.len()
    );
    let estree_name_to_id: FxHashMap<&str, u32> = sorted_estree_nodes
        .iter_enumerated()
        .map(|(id, node)| (node.name.as_str(), id.raw()))
        .collect();

    let ast_type_structs: Vec<&str> =
        schema.structs().filter(|s| s.kind.has_kind).map(Def::name).collect();
    assert!(ast_type_structs.len() <= 256, "AstType count exceeds 256");
    let ast_type_names: FxHashSet<&str> = ast_type_structs.iter().copied().collect();

    let allocator = Allocator::default();
    let parsed = Source::from_str(oxlint_deser_js, OxcSourceType::mjs(), &allocator).parse();
    assert!(parsed.diagnostics.is_empty(), "Failed to parse generated oxlint deserialize.js");

    let mut fn_infos: FxHashMap<String, DeserFnInfo> = FxHashMap::default();
    for stmt in &parsed.program.body {
        if let Statement::VariableDeclaration(var_decl) = stmt {
            for declarator in &var_decl.declarations {
                if let BindingPattern::BindingIdentifier(ident) = &declarator.id
                    && ident.name.starts_with("deserialize")
                    && let Some(init) = &declarator.init
                {
                    let mut collector = DeserFnCollector { info: DeserFnInfo::default() };
                    collector.visit_expression(init);
                    fn_infos.insert(ident.name.to_string(), collector.info);
                }
            }
        }
    }

    let mut covered_estree_mask = [0u32; 6];
    let mut table_entries = TokenStream::new();
    for idx in 0..256usize {
        let mut mask = [0u32; 6];
        if let Some(&struct_name) = ast_type_structs.get(idx) {
            let fn_name = format!("deserialize{struct_name}");
            if !fn_infos.contains_key(&fn_name) {
                assert!(
                    matches!(struct_name, "Hashbang" | "FormalParameterRest"),
                    "Missing `{fn_name}` in generated oxlint deserializer for `AstType::{struct_name}`",
                );
            }
            let mut visited = FxHashSet::default();
            let mut ids = Vec::new();
            collect_reachable_estree_types(
                &fn_name,
                struct_name,
                &fn_infos,
                &ast_type_names,
                &estree_name_to_id,
                &mut visited,
                &mut ids,
            );
            for id in ids {
                mask[(id >> 5) as usize] |= 1u32 << (id & 31);
                covered_estree_mask[(id >> 5) as usize] |= 1u32 << (id & 31);
            }
        }
        let [m0, m1, m2, m3, m4, m5] = mask;
        table_entries.extend(quote! {
            [#m0, #m1, #m2, #m3, #m4, #m5],
        });
    }

    // Verify that every ESTree node type (except parenthesized nodes stripped by Oxlint's deserializer)
    // is produced by at least one `AstType`.
    for (id, node) in sorted_estree_nodes.iter_enumerated() {
        let raw_id = id.raw();
        let is_covered =
            (covered_estree_mask[(raw_id >> 5) as usize] & (1u32 << (raw_id & 31))) != 0;
        if !is_covered {
            assert!(
                matches!(node.name.as_str(), "ParenthesizedExpression" | "TSParenthesizedType"),
                "ESTree node type `{}` (id={raw_id}) is not produced by any `AstType` in `AST_TYPE_TO_ESTREE_MASK`",
                node.name,
            );
        }
    }

    quote! {
        //! Lookup table mapping `oxc_ast::AstType` to a 192-bit ESTree node type mask.
        //!
        //! Auto-generated from the raw transfer deserializer and ESTree visitor node IDs.

        //!@@line_break
        #![expect(clippy::unreadable_literal)]

        ///@@line_break
        use oxc_semantic::AstTypesBitset;

        ///@@line_break
        /// 192-bit mask representing presence of ESTree node types (`0..NODE_TYPES_COUNT`).
        pub type EstreeNodeTypeMask = [u32; 6];

        ///@@line_break
        /// Lookup table mapping `oxc_ast::AstType as u8` to its corresponding ESTree node type bit(s).
        pub static AST_TYPE_TO_ESTREE_MASK: [EstreeNodeTypeMask; 256] = [
            #table_entries
        ];

        ///@@line_break
        /// Convert `Semantic`'s precomputed [`AstTypesBitset`] into an [`EstreeNodeTypeMask`] in `O(popcount)`.
        #[inline]
        pub fn compute_estree_node_type_mask(bitset: &AstTypesBitset) -> EstreeNodeTypeMask {
            let mut mask = [0u32; 6];
            for ast_type in bitset {
                let entry = &AST_TYPE_TO_ESTREE_MASK[ast_type as usize];
                mask[0] |= entry[0];
                mask[1] |= entry[1];
                mask[2] |= entry[2];
                mask[3] |= entry[3];
                mask[4] |= entry[4];
                mask[5] |= entry[5];
            }
            mask
        }

        ///@@line_break
        /// Return `true` if two 192-bit ESTree node type masks share any bit.
        #[inline]
        pub const fn masks_intersect(a: &EstreeNodeTypeMask, b: &EstreeNodeTypeMask) -> bool {
            ((a[0] & b[0])
                | (a[1] & b[1])
                | (a[2] & b[2])
                | (a[3] & b[3])
                | (a[4] & b[4])
                | (a[5] & b[5]))
                != 0
        }
    }
}
