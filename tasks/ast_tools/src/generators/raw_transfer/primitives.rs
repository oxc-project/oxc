//! Deserializers for primitives.
//!
//! JS code for deserializing strings is in `strings.rs`.

use crate::{
    schema::{Def, PrimitiveDef, Schema},
    utils::write_it,
};

use super::{
    deser_name::DeserializeFunctionName,
    strings::{
        JS_STR_DESERIALIZER_BODY, STR_DESERIALIZER_BODY, STR_SLOW_DESERIALIZER_BODY,
        WTF8_DESERIALIZER_BODY,
    },
};

/// Generate deserialize function for a primitive.
pub(super) fn generate_primitive(primitive_def: &PrimitiveDef, code: &mut String, schema: &Schema) {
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

/// Primitives whose deserializers are inlined directly at call sites instead of emitting helpers.
#[derive(Clone, Copy)]
pub(super) enum InlinedPrimitive {
    Bool,
    U8,
    U32,
    I32,
    F64,
}

impl InlinedPrimitive {
    pub fn from_def(primitive_def: &PrimitiveDef, schema: &Schema) -> Option<Self> {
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
