//! Placeholders in custom deserializers (`#[estree(raw_deser = "...")]`), and the replacers
//! which substitute code for them.
//!
//! In the order they're applied: `DISCRIMINANT`, `THIS`, `POS_OFFSET` / `OFFSET`, `POS`, `DESER`.

use lazy_regex::{Captures, Lazy, Regex, lazy_regex, regex::Replacer};
use rustc_hash::FxHashSet;

use crate::{
    schema::{Def, Schema, StructDef, TypeDef, extensions::layout::GetOffset},
    utils::write_it,
};

use super::{
    deser_expr::{generate_deser_expr, is_inlined_type},
    deser_name::DeserializeFunctionName,
    enums::FieldlessEnums,
    pos::{PosExpr, pos_offset},
    structs::StructDeserializerGenerator,
    vecs::VEC_LEN_FIELD_OFFSET,
};

/// Matches `DISCRIMINANT<Enum>(Variant)`, the discriminant of `Enum::Variant`.
pub static DISCRIMINANT_REGEX: Lazy<Regex> =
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
pub struct DiscriminantReplacer<'s> {
    schema: &'s Schema,
}

impl<'s> DiscriminantReplacer<'s> {
    /// Create [`DiscriminantReplacer`].
    pub fn new(schema: &'s Schema) -> Self {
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

/// Matches `THIS.field`, the value of another field of the object being deserialized.
/// `field` is the field's name in the ESTree AST (e.g. `THIS.start`).
pub(super) static THIS_REGEX: Lazy<Regex> = lazy_regex!(r"THIS\.([a-zA-Z_]+)");

pub(super) struct ThisReplacer<'d> {
    dependent_field_names: &'d mut FxHashSet<String>,
}

impl<'d> ThisReplacer<'d> {
    pub fn new(generator: &'d mut StructDeserializerGenerator<'_>) -> Self {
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

/// Matches `POS_OFFSET<Type>.field` and `OFFSET<Type>.field`.
/// `field` can be a path of nested fields (e.g. `span.start`).
/// The last part of the path can be `len`, if the field before it is a `Vec`
/// (e.g. `decorators.len` is the position of the length of `decorators`).
///
/// * `POS_OFFSET<Type>.field` is the position of the field in a `Type` which is at `POS`.
/// * `OFFSET<Type>.field` is the offset of the field within `Type`.
///
/// In converters for structs, `<Type>` can be omitted, and defaults to that struct.
pub(super) static POS_OFFSET_REGEX: Lazy<Regex> =
    lazy_regex!(r"\b(POS_)?OFFSET(?:<([A-Za-z]+)>)?\.([a-zA-Z_]+(?:\.[a-zA-Z_]+)*)");

pub(super) struct PosOffsetReplacer<'s, 'd> {
    schema: &'s Schema,
    /// Struct which converter is for. `None` if converter is for an enum.
    struct_def: Option<&'d StructDef>,
    /// Offset of `POS` from `pos`
    offset: u32,
}

impl<'s, 'd> PosOffsetReplacer<'s, 'd> {
    /// Create [`PosOffsetReplacer`].
    pub fn new(schema: &'s Schema, struct_def: Option<&'d StructDef>, offset: u32) -> Self {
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

/// Matches `POS`, the position of the struct or enum which the converter is for.
/// In a converter for an enum variant, it's the position of the variant's payload
/// (or of the boxed value, if all the enum's variants are boxed).
///
/// Also matches `POS` within a longer name, so `POS_OFFSET` must be replaced before `POS`.
#[expect(clippy::trivial_regex)]
pub(super) static POS_REGEX: Lazy<Regex> = lazy_regex!("POS");

pub(super) struct PosReplacer {
    offset: u32,
}

impl PosReplacer {
    pub fn new(offset: u32) -> Self {
        Self { offset }
    }
}

impl Replacer for PosReplacer {
    fn replace_append(&mut self, _caps: &Captures, dst: &mut String) {
        dst.push_str(&pos_offset(self.offset));
    }
}

/// Matches `DESER[Type]`, optionally followed by a position argument: `(pos)`, `(pos + N)`,
/// or `(((pos + N) | 0))` (as generated by [`pos_offset`]).
pub(super) static DESER_REGEX: Lazy<Regex> = lazy_regex!(
    r"DESER\[([A-Za-z0-9<>_]+)\](?:\(\s*(pos(?:\s*\+\s*(\d+))?|\(\(pos\s*\+\s*(\d+)\)\s*\|\s*0\))\s*\))?"
);

pub(super) struct DeserReplacer<'s> {
    enum_payloads: &'s FieldlessEnums,
    schema: &'s Schema,
    /// Preamble required by `DESER` expressions (strings require one).
    /// Only declarations, so it can go at start of the converter's code.
    preamble: Option<String>,
}

impl<'s> DeserReplacer<'s> {
    pub fn new(enum_payloads: &'s FieldlessEnums, schema: &'s Schema) -> Self {
        Self { enum_payloads, schema, preamble: None }
    }

    /// Add preamble required by `DESER` expressions to start of a converter's `preamble`.
    pub fn prepend_preamble(self, preamble: Option<String>) -> Option<String> {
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
