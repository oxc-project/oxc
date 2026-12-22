//! Deserializers for `Option`s.

use crate::{
    codegen::DeriveId,
    schema::{Def, OptionDef, Schema, TypeDef, extensions::layout::GetLayout},
    utils::write_it,
};

use super::{
    deser_expr::{boxed_inner_type, generate_deser_expr, should_skip_innermost_type},
    deser_name::DeserializeFunctionName,
    enums::FieldlessEnums,
    pos::{PosExpr, pos_offset, pos_offset_shift},
};

/// Generate deserialize function for an `Option`.
pub(super) fn generate_option(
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
pub(super) fn get_option_none_condition_and_offset(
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
