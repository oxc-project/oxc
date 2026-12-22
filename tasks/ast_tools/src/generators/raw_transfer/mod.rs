//! Generator for raw transfer deserializer.
//!
//! This file contains the generator's entry point, and `generate_deserializers`, which generates
//! the code for all the deserializers. The rest of the generator is in other files:
//!
//! - `structs.rs`, `enums.rs`, `primitives.rs`, `options.rs`, `vecs.rs`: Deserializer functions
//!   for each kind of type.
//! - `strings.rs`: JS code and constants for deserializing strings.
//! - `deser_expr.rs`: JS expressions which deserialize a value where it's used.
//! - `pos.rs`: JS expressions for positions in the buffer.
//! - `deser_name.rs`: Names of deserializer functions.
//! - `raw_deser.rs`: Placeholders in custom deserializers (`#[estree(raw_deser = "...")]`).
//! - `tables.rs`: Tables which all deserializers share.
//! - `loc_field_adder.rs`: Visitor which transforms deserializer code before minification,
//!   for deserializers which have a `loc` field on AST nodes.
//! - `post_process.rs`: Visitor which post-processes deserializer code after minification.
//! - `constants.rs`: Constants describing layout of the raw transfer buffer.

use rustc_hash::FxHashSet;

use oxc_allocator::Allocator;
use oxc_ast::ast::Program;
use oxc_ast_visit::VisitMut;

use crate::{
    ALLOCATOR_CRATE_PATH, Generator, NAPI_PARSER_PACKAGE_PATH, OXLINT_APP_PATH,
    codegen::Codegen,
    output::{Output, javascript::VariantGenerator},
    schema::{Schema, TypeDef},
};

use super::define_generator;

mod constants;
mod deser_expr;
mod deser_name;
mod enums;
mod loc_field_adder;
mod options;
mod pos;
mod post_process;
mod primitives;
mod raw_deser;
mod strings;
mod structs;
mod tables;
mod vecs;

pub(super) use deser_expr::should_skip_innermost_type;
pub(super) use pos::{pos_offset, pos_offset_shift, pos32_offset};
pub(super) use raw_deser::{DISCRIMINANT_REGEX, DiscriminantReplacer};
pub(super) use strings::WTF8_DESERIALIZER_BODY;
pub(super) use vecs::{VEC_LEN_FIELD_OFFSET, VEC_PTR_FIELD_OFFSET};

use constants::{Constants, generate_constants, get_constants};
use enums::{FieldlessEnums, generate_enum};
use loc_field_adder::LocFieldAdder;
use options::generate_option;
use post_process::PostProcess;
use primitives::generate_primitive;
use strings::STRING_DECODE_CROSSOVER;
use structs::generate_struct;
use tables::regexp_flags_string;
use vecs::generate_vec;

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

/// Generator of the variants of the deserializer.
///
/// `generate_deserializers` generates a single file containing the code for all variants.
/// This creates each variant from it, by setting the flag consts (`IS_TS`, `RANGE` etc),
/// and running the code through the minifier, which removes the code that variant doesn't use.
///
/// The variants are the 8 deserializers for `napi/parser` (JS or TS, with or without `range`,
/// with or without `parent`), and the deserializer for Oxlint.
struct VariantGen {
    /// Path of the file for each variant, in the order that `variants` returns them
    variant_paths: Vec<String>,
}

impl VariantGenerator<6> for VariantGen {
    const FLAG_NAMES: [&str; 6] = ["IS_TS", "RANGE", "LOC", "PARENT", "PRESERVE_PARENS", "LINTER"];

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
