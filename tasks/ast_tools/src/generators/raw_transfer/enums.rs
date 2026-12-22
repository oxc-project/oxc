//! Deserializers for enums.
//!
//! Most fieldless enums are deserialized by a lookup in the `ENUM_PAYLOADS` table
//! (see [`FieldlessEnums`]). All other enums get a deserializer function (see [`generate_enum`]).

use std::cmp::max;

use cow_utils::CowUtils;
use lazy_regex::{Lazy, Regex, lazy_regex, regex::Replacer};
use rustc_hash::FxHashMap;

use crate::{
    codegen::DeriveId,
    derives::estree::{get_fieldless_variant_value, should_skip_enum_variant},
    schema::{Def, EnumDef, OptionDef, Schema, TypeId, extensions::layout::GetLayout},
    utils::write_it,
};

use super::{
    deser_expr::{boxed_inner_type, generate_deser_expr},
    deser_name::DeserializeFunctionName,
    pos::PosExpr,
    raw_deser::{
        DESER_REGEX, DISCRIMINANT_REGEX, DeserReplacer, DiscriminantReplacer, POS_OFFSET_REGEX,
        POS_REGEX, PosOffsetReplacer, PosReplacer,
    },
};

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

/// Generate deserialize function for an enum.
pub(super) fn generate_enum(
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
pub(super) struct FieldlessEnums {
    /// Contents of `ENUM_PAYLOADS` array (JS expressions)
    values: Vec<String>,
    /// Enums in `ENUM_PAYLOADS`, keyed by the enum's `TypeId`
    enums: FxHashMap<TypeId, FieldlessEnum>,
}

impl FieldlessEnums {
    /// Collect values of fieldless enums' variants.
    pub fn new(estree_derive_id: DeriveId, schema: &Schema) -> Self {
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

    /// Generate JS code which defines the `ENUM_PAYLOADS` table.
    ///
    /// It goes in the file of tables which all deserializers share.
    pub fn generate_table(&self) -> String {
        let values = self.values.join(", ");

        #[rustfmt::skip]
        let code = format!("
            // Values of fieldless enums' variants. Each enum has a contiguous range in the array,
            // indexed by discriminant. Lookups in the array are inlined at call sites.
            export const ENUM_PAYLOADS = [{values}];
        ");
        code
    }

    /// Get details of the fieldless enum in `ENUM_PAYLOADS` which an `Option` contains.
    ///
    /// Returns `None` if `Option` does not contain an enum which is in `ENUM_PAYLOADS`.
    pub fn get_option_inner(
        &self,
        option_def: &OptionDef,
        schema: &Schema,
    ) -> Option<FieldlessEnum> {
        self.get(option_def.inner_type(schema).as_enum()?)
    }

    /// Get details of a fieldless enum in `ENUM_PAYLOADS`.
    ///
    /// Returns `None` if enum is not in `ENUM_PAYLOADS`.
    pub fn get(&self, enum_def: &EnumDef) -> Option<FieldlessEnum> {
        self.enums.get(&enum_def.id).copied()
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

/// A fieldless enum in `ENUM_PAYLOADS`.
#[derive(Clone, Copy)]
pub(super) struct FieldlessEnum {
    /// Offset of enum's range in `ENUM_PAYLOADS`
    offset: usize,
    /// Mask applied to discriminant when deserializing `Option<Enum>`, to map `None` to a `null`
    /// slot in enum's range. `None` if no mask is required.
    pub option_mask: Option<usize>,
}

impl FieldlessEnum {
    /// Generate expression which looks up the value for discriminant at `pos` in `ENUM_PAYLOADS`,
    /// applying `mask` to discriminant first, if provided.
    pub fn lookup_expr(self, pos: PosExpr<'_>, mask: Option<usize>) -> String {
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
