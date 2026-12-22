//! Deserializers for `Vec`s.

use crate::{
    codegen::DeriveId,
    schema::{Schema, VecDef, extensions::layout::GetLayout},
    utils::write_it,
};

use super::{
    deser_expr::{generate_deser_expr, should_skip_innermost_type},
    deser_name::DeserializeFunctionName,
    enums::FieldlessEnums,
    pos::{PosExpr, pos32_offset},
};

// Offsets of `Vec`'s fields.
// `Vec` is `#[repr(transparent)]` and `RawVec` is `#[repr(C)]`, so these offsets are fixed.
pub const VEC_PTR_FIELD_OFFSET: u32 = 0;
pub const VEC_LEN_FIELD_OFFSET: u32 = 8;

/// Generate deserialize function for a `Vec`.
///
/// Elements are pushed onto `arr` if it is provided, or onto a new array otherwise.
pub(super) fn generate_vec(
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
