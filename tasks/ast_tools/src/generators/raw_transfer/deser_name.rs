//! Names of deserializer functions.

use std::borrow::Cow;

use crate::{
    schema::{
        BoxDef, CellDef, Def, EnumDef, OptionDef, PointerDef, PrimitiveDef, Schema, StructDef,
        TypeDef, VecDef,
    },
    utils::{format_cow, upper_case_first},
};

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

impl DeserializeFunctionName for StructDef {
    fn plain_name<'s>(&'s self, _schema: &'s Schema) -> Cow<'s, str> {
        Cow::Borrowed(self.name())
    }
}

impl DeserializeFunctionName for EnumDef {
    fn plain_name<'s>(&'s self, _schema: &'s Schema) -> Cow<'s, str> {
        Cow::Borrowed(self.name())
    }
}

impl DeserializeFunctionName for OptionDef {
    fn plain_name<'s>(&'s self, schema: &'s Schema) -> Cow<'s, str> {
        format_cow!("Option{}", self.inner_type(schema).plain_name(schema))
    }
}

impl DeserializeFunctionName for BoxDef {
    fn plain_name<'s>(&'s self, schema: &'s Schema) -> Cow<'s, str> {
        format_cow!("Box{}", self.inner_type(schema).plain_name(schema))
    }
}

impl DeserializeFunctionName for VecDef {
    fn plain_name<'s>(&'s self, schema: &'s Schema) -> Cow<'s, str> {
        format_cow!("Vec{}", self.inner_type(schema).plain_name(schema))
    }
}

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
