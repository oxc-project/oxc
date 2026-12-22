//! JS expressions which deserialize a value where it's used.
//!
//! The expression is either a call to the type's deserializer function, or inline code which
//! deserializes the value directly. Also contains functions which classify types by how
//! they're deserialized.

use crate::{
    codegen::DeriveId,
    derives::estree::{get_struct_field_name, should_skip_field},
    schema::{Def, Schema, TypeDef},
};

use super::{
    deser_name::DeserializeFunctionName,
    enums::FieldlessEnums,
    pos::{PosExpr, pos_offset, pos_offset_shift},
    primitives::InlinedPrimitive,
    strings::STR_LEN_OFFSET,
    structs::StructFieldPosition,
};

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
pub(super) fn generate_deser_expr(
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

/// Return the inner type if `type_def` is a `Box` or `Pointer`.
pub(super) fn boxed_inner_type<'s>(
    type_def: &'s TypeDef,
    schema: &'s Schema,
) -> Option<&'s TypeDef> {
    match type_def {
        TypeDef::Box(box_def) => Some(box_def.inner_type(schema)),
        TypeDef::Pointer(ptr_def) => Some(ptr_def.inner_type(schema)),
        _ => None,
    }
}

/// Check whether `type_def` is inlined directly at call sites rather than emitting a helper function.
pub(super) fn is_inlined_type(
    type_def: &TypeDef,
    enum_payloads: &FieldlessEnums,
    schema: &Schema,
) -> bool {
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

/// Check if innermost type does not require a deserializer.
pub fn should_skip_innermost_type(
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
