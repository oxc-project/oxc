//! Deserializers for `Vec`s.

use rustc_hash::FxHashSet;

use crate::{
    schema::{Schema, TypeDef, TypeId, VecDef, extensions::layout::GetLayout},
    utils::write_it,
};

use super::{
    context::Context,
    deser_expr::{generate_deser_expr, should_skip_innermost_type},
    deser_name::DeserializeFunctionName,
    pos::{PosExpr, pos32_offset},
};

// Offsets of `Vec`'s fields.
// `Vec` is `#[repr(transparent)]` and `RawVec` is `#[repr(C)]`, so these offsets are fixed.
pub const VEC_PTR_FIELD_OFFSET: u32 = 0;
pub const VEC_LEN_FIELD_OFFSET: u32 = 8;

/// Get `TypeId`s of `Vec`s which are concatenated onto another field's value
/// (in structs with fields marked `#[estree(prepend_to)]` or `#[estree(append_to)]`).
///
/// Deserializers for these `Vec`s take an optional array to push elements onto.
pub(super) fn get_concat_target_vec_ids(schema: &Schema) -> FxHashSet<TypeId> {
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
    concat_target_vec_ids
}

/// Generate deserialize function for a `Vec`.
///
/// If the function takes a `parent` param, it passes it on to the deserializer
/// for the `Vec`'s elements.
///
/// If the `Vec` is a concat target (see [`get_concat_target_vec_ids`]), elements are pushed
/// onto `arr` if it is provided, or onto a new array otherwise.
pub(super) fn generate_vec(vec_def: &VecDef, code: &mut String, ctx: &Context) {
    let inner_type = vec_def.inner_type(ctx.schema);
    if should_skip_innermost_type(inner_type, ctx.estree_derive_id, ctx.schema) {
        return;
    }

    let fn_name = vec_def.deser_name(ctx.schema);
    let pos = PosExpr::Offset(0);
    let (inner_deser, _, _) = generate_deser_expr(inner_type, pos, "parent", false, ctx);
    let parent_param = vec_def.parent_param(ctx);
    let inner_type_size = inner_type.layout_64().size;

    let ptr_pos32 = pos32_offset(VEC_PTR_FIELD_OFFSET);
    let len_pos32 = pos32_offset(VEC_LEN_FIELD_OFFSET);

    let is_concat_target = ctx.concat_target_vec_ids.contains(&vec_def.id);

    // `| 0` on calculations involving `i` removes TurboFan's overflow checks on them
    // (see `pos_offset`). TurboFan can't always prove that incrementing `i` can't overflow.
    // e.g. in concat target, `i` may start from `arr.length`, which it only knows is a `u32`.
    if is_concat_target {
        #[rustfmt::skip]
        write_it!(code, "
            const {fn_name} = (pos{parent_param}, arr) => {{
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
            const {fn_name} = (pos{parent_param}) => {{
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
