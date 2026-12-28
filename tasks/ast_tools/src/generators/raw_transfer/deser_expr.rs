//! JS expressions which deserialize a value where it's used.
//!
//! The expression is either a call to the type's deserializer function, or inline code which
//! deserializes the value directly. Also contains functions which classify types by how
//! they're deserialized.

use crate::{
    codegen::DeriveId,
    schema::{Def, Schema, TypeDef},
};

use super::{
    context::Context,
    deser_name::DeserializeFunctionName,
    pos::PosExpr,
    primitives::InlinedPrimitive,
    strings::{generate_string_deser_expr, is_string_type},
    structs::StructFieldPosition,
};

/// Generate a JS expression to deserialize `type_def` at `pos`.
///
/// `parent` is the JS variable which holds the parent of the value.
/// It's passed to the type's deserializer function, if the function takes a `parent` param.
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
    parent: &str,
    minimal_preamble: bool,
    ctx: &Context,
) -> (String, Option<String>, StructFieldPosition) {
    if let Some(inner_type) = boxed_inner_type(type_def, ctx.schema) {
        let ptr = format!("STATE.int32[{}]", pos.pos_shifted(2));
        return generate_deser_expr(inner_type, PosExpr::Expr(&ptr), parent, minimal_preamble, ctx);
    }

    match type_def {
        TypeDef::Primitive(primitive_def)
            if let Some(kind) = InlinedPrimitive::from_def(primitive_def, ctx.schema) =>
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
        // String, with fast path of `deserializeStr` / `deserializeJSStr` inlined
        TypeDef::Primitive(primitive_def)
            if let PosExpr::Offset(offset) = pos
                && is_string_type(primitive_def) =>
        {
            let (expr, preamble) =
                generate_string_deser_expr(primitive_def, offset, minimal_preamble);
            // String, so assign after creating object (see `StructFieldPosition::After`)
            (expr, Some(preamble), StructFieldPosition::After)
        }
        TypeDef::Enum(enum_def) if let Some(fieldless_enum) = ctx.enum_payloads.get(enum_def) => {
            (fieldless_enum.lookup_expr("STATE", pos, None), None, StructFieldPosition::Inline)
        }
        TypeDef::Option(option_def)
            if let Some(fieldless_enum) =
                ctx.enum_payloads.get_option_inner(option_def, ctx.schema) =>
        {
            let expr = fieldless_enum.lookup_expr("STATE", pos, fieldless_enum.option_mask);
            (expr, None, StructFieldPosition::Inline)
        }
        TypeDef::Cell(cell_def) if is_inlined_type(type_def, ctx) => {
            generate_deser_expr(cell_def.inner_type(ctx.schema), pos, parent, minimal_preamble, ctx)
        }
        _ => {
            let expr = type_def.deser_call(&pos.pos(), parent, None, ctx);
            let position = match type_def.innermost_type(ctx.schema) {
                TypeDef::Primitive(primitive_def) if is_string_type(primitive_def) => {
                    StructFieldPosition::After
                }
                _ if !ctx.parent_types[type_def.id()] => StructFieldPosition::Before,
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
pub(super) fn is_inlined_type(type_def: &TypeDef, ctx: &Context) -> bool {
    match type_def {
        TypeDef::Primitive(primitive_def) => {
            InlinedPrimitive::from_def(primitive_def, ctx.schema).is_some()
        }
        TypeDef::Enum(enum_def) => ctx.enum_payloads.get(enum_def).is_some(),
        TypeDef::Option(option_def) => {
            ctx.enum_payloads.get_option_inner(option_def, ctx.schema).is_some()
        }
        TypeDef::Box(_) | TypeDef::Pointer(_) => true,
        TypeDef::Cell(cell_def) => is_inlined_type(cell_def.inner_type(ctx.schema), ctx),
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
