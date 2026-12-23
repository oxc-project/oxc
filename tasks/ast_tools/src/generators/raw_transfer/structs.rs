//! Deserializers for structs.

use std::borrow::Cow;

use rustc_hash::FxHashSet;

use crate::{
    derives::estree::{
        get_struct_field_name, is_ts_field, should_flatten_field, should_skip_field,
    },
    schema::{Def, FieldDef, MetaType, StructDef, TypeDef, extensions::layout::GetOffset},
    utils::{FxIndexMap, write_it},
};

use super::{
    context::Context,
    deser_expr::generate_deser_expr,
    deser_name::DeserializeFunctionName,
    options::get_option_none_condition_and_offset,
    parent::{is_node_struct, raw_deser_uses_parent},
    pos::{PosExpr, pos_offset},
    post_process::INLINING_BARRIER,
    raw_deser::replace_placeholders,
    vecs::VEC_LEN_FIELD_OFFSET,
};

/// Type of deserializer in which some code appears.
#[derive(Clone, Copy, PartialEq, Eq)]
enum DeserializerType {
    Both,
    JsOnly,
    TsOnly,
}

struct StructFieldValue {
    /// Value of the field
    value: String,
    /// Code which must run before calculating `value` (e.g. declaring variables which `value` uses).
    /// Where it goes depends on `position`. For fields calculated `Before` creating the object or
    /// `Inline` in it, it goes before the object definition. For fields assigned after creating
    /// the object, it goes immediately before the field's assignment. Fields which other fields
    /// depend on are calculated before all others, with their preamble immediately before them.
    preamble: Option<String>,
    /// Which deserializer(s) should include this field
    deser_type: DeserializerType,
    /// Where value is calculated, relative to creating the object
    position: StructFieldPosition,
}

/// Where a struct field's value is calculated, relative to creating the object for the struct.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum StructFieldPosition {
    /// Calculated before creating the object, and stored in a variable.
    ///
    /// For values which can't contain a node, but contain a function call or a branch.
    /// Calculating them before the object literal means V8 doesn't need to keep the object alive
    /// across function calls, and can write all fields when it allocates the object.
    Before,
    /// Calculated within the object literal.
    ///
    /// For values which contain no function calls or branches (constants, reads from the buffer).
    Inline,
    /// Assigned to the object after creating it.
    ///
    /// For strings, even though they can't contain a node. Measured to be faster than calculating
    /// them before creating the object, or within the object literal, with V8 on Apple M-series
    /// CPUs. The cause is unknown, but appears to be related to V8 copying short strings
    /// (`substr` and `slice` copy strings shorter than 13 characters).
    After,
    /// Assigned to the object after creating it, with the object passed as `parent`
    /// to the value's deserializer.
    ///
    /// For values which can contain a node, which needs the object to exist to set its `parent`.
    /// If struct is not an AST node, calculated `Before` creating the object instead,
    /// and passed the struct deserializer's own `parent`.
    AfterAsParent,
}

/// Generate deserialize function for a struct.
pub(super) fn generate_struct(struct_def: &StructDef, code: &mut String, ctx: &Context) {
    if !struct_def.generates_derive(ctx.estree_derive_id) || struct_def.estree.skip {
        return;
    }

    let fn_name = struct_def.deser_name(ctx.schema);
    let mut generator = StructDeserializerGenerator::new(struct_def, ctx);

    let body = generator
        .generate_body_from_converter(struct_def)
        .unwrap_or_else(|| generator.generate_body(struct_def));

    let parent_param = struct_def.parent_param(ctx);

    #[rustfmt::skip]
    write_it!(code, "
        const {fn_name} = (pos{parent_param}) => {{
            {body}
        }};
    ");
}

struct StructDeserializerGenerator<'s> {
    /// `true` if struct is an AST node, which has a `parent` field (see [`is_node_struct`])
    is_node: bool,
    /// Dependencies - fields that must be computed before they're used
    dependent_field_names: FxHashSet<String>,
    /// Fields that should use inline assignment pattern: `var x; return { x: x = value };`
    /// This allows minifiers to eliminate unused variables when RANGE is false.
    inline_assignment_field_names: FxHashSet<String>,
    /// Fields, keyed by fields name (field name in ESTree AST)
    fields: FxIndexMap<String, StructFieldValue>,
    /// Context
    ctx: &'s Context<'s>,
}

impl<'s> StructDeserializerGenerator<'s> {
    fn new(struct_def: &StructDef, ctx: &'s Context<'s>) -> Self {
        Self {
            is_node: is_node_struct(struct_def),
            dependent_field_names: FxHashSet::default(),
            inline_assignment_field_names: FxHashSet::default(),
            fields: FxIndexMap::default(),
            ctx,
        }
    }

    /// Get name of the JS variable which holds the parent of the values of the struct's fields.
    ///
    /// If the struct is an AST node, that's `node`.
    /// Otherwise, it's the `parent` param of the struct's deserializer function.
    fn fields_parent(&self) -> &'static str {
        if self.is_node { "node" } else { "parent" }
    }

    /// Generate body of deserializer function for a struct, from the struct's converter
    /// (`#[estree(via = ...)]`).
    ///
    /// Returns `None` if struct has no converter, or the converter is not annotated
    /// `#[estree(raw_deser = "...")]`.
    fn generate_body_from_converter(&mut self, struct_def: &StructDef) -> Option<String> {
        let converter_name = struct_def.estree.via.as_deref()?;
        let converter = self.ctx.schema.meta_by_name(converter_name);
        let raw_deser = converter.estree.raw_deser.as_deref()?;

        // The converter produces the struct's value, so its parent is the function's `parent` param
        let (value, preamble) = replace_placeholders(
            raw_deser,
            Some(struct_def),
            0,
            "parent",
            Some(&mut self.dependent_field_names),
            self.ctx,
        );

        let body = if let Some(preamble) = preamble {
            format!(
                "
                    {preamble}
                    return {value};
                "
            )
        } else {
            format!("return {value};")
        };
        Some(body)
    }

    /// Generate body of deserializer function for a struct, from the struct's fields.
    fn generate_body(mut self, struct_def: &StructDef) -> String {
        self.generate_struct_fields(struct_def, 0, DeserializerType::Both);

        // `is_node_struct` relies on a struct which is marked `#[estree(no_type)]` not having
        // a `type` field
        assert!(
            !(struct_def.estree.no_type && self.fields.contains_key("type")),
            "`{}` is marked `#[estree(no_type)]`, but has a `type` field",
            struct_def.name()
        );

        let mut body = StructBody::default();

        for (field_name, mut field) in self.fields {
            // A field's preamble is not inside the `IS_TS` / `!IS_TS` condition which gates
            // the field, so it would also be included in the deserializer which doesn't have it
            assert!(
                field.preamble.is_none() || field.deser_type == DeserializerType::Both,
                "`{}::{field_name}` is only in JS or TS AST, so its converter cannot have a preamble",
                struct_def.name(),
            );

            // If node has no `parent` field, values containing nodes don't need to wait for
            // the node to be created. They contain function calls, so calculate them before.
            if field.position == StructFieldPosition::AfterAsParent && !self.is_node {
                field.position = StructFieldPosition::Before;
            }

            let is_dependent = self.dependent_field_names.contains(&field_name);

            if let Some(value) = field.value.strip_prefix("...") {
                body.add_spread_field(value, &field);
            } else if matches!(
                field.position,
                StructFieldPosition::Before | StructFieldPosition::Inline
            ) {
                let uses_inline_assignment =
                    self.inline_assignment_field_names.contains(&field_name);
                body.add_initialized_field(
                    &field_name,
                    field,
                    is_dependent,
                    uses_inline_assignment,
                );
            } else {
                body.add_assigned_field(&field_name, &field, is_dependent);
            }
        }

        body.finish(self.is_node)
    }

    fn generate_struct_fields(
        &mut self,
        struct_def: &StructDef,
        struct_offset: u32,
        deser_type: DeserializerType,
    ) {
        for &field_index in &struct_def.estree.field_indices {
            let field_index = field_index as usize;
            if let Some(field) = struct_def.fields.get(field_index) {
                self.generate_struct_field_owned(field, struct_def, struct_offset, deser_type);
            } else {
                let (field_name, converter_name) =
                    &struct_def.estree.add_fields[field_index - struct_def.fields.len()];
                self.generate_struct_field_added(
                    struct_def,
                    field_name,
                    converter_name,
                    struct_offset,
                    deser_type,
                );
            }
        }

        // Add `type` field if there isn't one already, and struct isn't marked `#[estree(no_type)]`
        if !struct_def.estree.no_type && !self.fields.contains_key("type") {
            let struct_name =
                struct_def.estree.rename.as_deref().unwrap_or_else(|| struct_def.name());
            self.fields.insert_before(
                0,
                "type".to_string(),
                StructFieldValue {
                    value: format!("'{struct_name}'"),
                    preamble: None,
                    deser_type: DeserializerType::Both,
                    position: StructFieldPosition::Inline,
                },
            );
        }
    }

    fn generate_struct_field_owned(
        &mut self,
        field: &FieldDef,
        struct_def: &StructDef,
        struct_offset: u32,
        mut deser_type: DeserializerType,
    ) {
        if should_skip_field(field, self.ctx.schema) {
            return;
        }

        if field.estree.is_js {
            deser_type = DeserializerType::JsOnly;
        } else if is_ts_field(field, struct_def, self.ctx.schema) {
            deser_type = DeserializerType::TsOnly;
        }

        let field_name = get_struct_field_name(field).to_string();
        let field_type_id = field.type_id;
        let field_type = &self.ctx.schema.types[field_type_id];
        let field_offset = struct_offset + field.offset_64();

        if should_flatten_field(field, self.ctx.schema) {
            self.generate_flattened_field(field, field_type, struct_def, field_offset, deser_type);
            return;
        }

        // Get fields to concatenate
        // (if fields marked `#[estree(prepend_to)]` or `#[estree(append_to)]` targeting this field)
        let mut concat_fields = [field; 3];
        let mut concat_field_count = 1;
        if let Some(prepend_field_index) = field.estree.prepend_field_index {
            concat_fields[0] = &struct_def.fields[prepend_field_index];
            concat_field_count = 2;
        }
        if let Some(append_field_index) = field.estree.append_field_index {
            concat_fields[concat_field_count] = &struct_def.fields[append_field_index];
            concat_field_count += 1;
        }

        let (value, preamble, position) = if concat_field_count > 1 {
            let preamble = self.generate_concat_preamble(
                &concat_fields[..concat_field_count],
                &field_name,
                struct_def,
                struct_offset,
            );
            (field_name.clone(), Some(preamble), StructFieldPosition::AfterAsParent)
        } else if field.estree.from_span {
            let value = self.generate_from_span_value(field, field_type, field_offset, struct_def);
            // String, so assign after creating object (see `StructFieldPosition::After`)
            (value, None, StructFieldPosition::After)
        } else if let Some(converter_name) = &field.estree.via {
            let converter = self.ctx.schema.meta_by_name(converter_name);
            self.apply_field_converter(converter, struct_def, struct_offset).unwrap()
        } else {
            let parent = self.fields_parent();
            generate_deser_expr(field_type, PosExpr::Offset(field_offset), parent, false, self.ctx)
        };

        self.fields.insert(field_name, StructFieldValue { value, preamble, deser_type, position });
    }

    /// Generate fields for a field which is flattened (`#[estree(flatten)]`).
    ///
    /// The fields of the field's type (which must be a struct) are added to this struct's fields.
    /// If the field is a `Span`, a `range` field is added too.
    fn generate_flattened_field(
        &mut self,
        field: &FieldDef,
        field_type: &TypeDef,
        struct_def: &StructDef,
        field_offset: u32,
        deser_type: DeserializerType,
    ) {
        let TypeDef::Struct(field_struct_def) = field_type else {
            panic!(
                "Cannot flatten a field which is not a struct: `{}::{}`",
                struct_def.name(),
                field.name(),
            );
        };

        self.generate_struct_fields(field_struct_def, field_offset, deser_type);

        if field.type_id == self.ctx.span_type_id {
            self.fields.insert(
                "range".to_string(),
                StructFieldValue {
                    value: "...(RANGE && { range: [start, end] })".to_string(),
                    preamble: None,
                    deser_type,
                    position: StructFieldPosition::Inline,
                },
            );

            // Use inline assignment for `start` and `end` so minifiers can eliminate
            // them when RANGE is false. Pattern: `var start, end; { start: start = v1, end: end = v2 }`
            // But only if no other field depends on them (e.g., `Comment.value` uses `THIS.start`).
            for name in ["start", "end"] {
                if !self.dependent_field_names.contains(name) {
                    self.inline_assignment_field_names.insert(name.to_string());
                }
            }
        }
    }

    /// Generate preamble for a field which other fields are concatenated with
    /// (fields marked `#[estree(prepend_to)]` or `#[estree(append_to)]` which target the field).
    ///
    /// `concat_fields` are the fields to concatenate, in order. The preamble deserializes them
    /// into a single array, in a var called `field_name`.
    fn generate_concat_preamble(
        &self,
        concat_fields: &[&FieldDef],
        field_name: &str,
        struct_def: &StructDef,
        struct_offset: u32,
    ) -> String {
        let parent = self.fields_parent();

        let mut preamble = String::new();
        if concat_fields.len() == 2
            && let (TypeDef::Vec(first_vec), TypeDef::Vec(second_vec)) = (
                concat_fields[0].type_def(self.ctx.schema),
                concat_fields[1].type_def(self.ctx.schema),
            )
        {
            let first_offset = struct_offset + concat_fields[0].offset_64();
            let first_pos = pos_offset(first_offset);
            let first_len_offset = first_offset + VEC_LEN_FIELD_OFFSET;
            debug_assert!(first_len_offset.is_multiple_of(4));
            let first_len_pos32 = format!("(pos >> 2) + {}", first_len_offset >> 2);
            let first_deser = first_vec.deser_call(&first_pos, parent, None, self.ctx);
            let second_pos = pos_offset(struct_offset + concat_fields[1].offset_64());
            let second_deser = second_vec.deser_call(&second_pos, parent, None, self.ctx);
            let arr = Some(first_deser.as_str());
            let both_deser = second_vec.deser_call(&second_pos, parent, arr, self.ctx);
            write_it!(
                preamble,
                "var {field_name} = STATE.int32[{first_len_pos32}] === 0 ? {second_deser} : {both_deser};\n"
            );
        } else {
            for (index, &field) in concat_fields.iter().enumerate() {
                let field_pos = pos_offset(struct_offset + field.offset_64());
                match field.type_def(self.ctx.schema) {
                    TypeDef::Vec(vec_def) => {
                        if index == 0 {
                            let deser = vec_def.deser_call(&field_pos, parent, None, self.ctx);
                            write_it!(preamble, "var {field_name} = {deser};\n");
                        } else {
                            let arr = Some(field_name);
                            let deser = vec_def.deser_call(&field_pos, parent, arr, self.ctx);
                            write_it!(preamble, "{field_name} = {deser};\n");
                        }
                    }
                    TypeDef::Option(option_def) => {
                        let option_field_name = get_struct_field_name(field).to_string();
                        let deser = option_def.deser_call(&field_pos, parent, None, self.ctx);
                        write_it!(preamble, "var {option_field_name} = {deser};\n");
                        if index == 0 {
                            write_it!(
                                preamble,
                                "var {field_name} = {option_field_name} === null ? [] : [{option_field_name}];\n"
                            );
                        } else {
                            write_it!(
                                preamble,
                                "if ({option_field_name} !== null) {field_name}.push({option_field_name});\n"
                            );
                        }
                    }
                    _ => panic!("Cannot append: `{}::{}`", struct_def.name(), field.name()),
                }
            }
        }
        preamble
    }

    /// Generate value of a field marked `#[estree(from_span)]`.
    ///
    /// The value is derived from `sourceText.slice(start, end)` instead of deserializing.
    /// Field must be `Str`, `Ident`, `&str`, or `Option` containing one of those types.
    fn generate_from_span_value(
        &mut self,
        field: &FieldDef,
        field_type: &TypeDef,
        field_offset: u32,
        struct_def: &StructDef,
    ) -> String {
        let (inner_type, prefix) = if let TypeDef::Option(option_def) = field_type {
            let inner_type = option_def.inner_type(self.ctx.schema);
            let (none_condition, _) =
                get_option_none_condition_and_offset(option_def, inner_type, field_offset);
            (inner_type, format!("({none_condition}) ? null : "))
        } else {
            (field_type, String::new())
        };

        if inner_type
            .as_primitive()
            .is_none_or(|primitive_def| !matches!(primitive_def.name(), "Str" | "Ident" | "&str"))
        {
            panic!(
                "`#[estree(from_span)]` can only be on a field of type `Str`, `Ident`, `&str`, or `Option` containing one of those types: `{}::{}`",
                struct_def.name(),
                field.name(),
            );
        }

        // Check that struct has a `span: Span` field, and that it is flattened, so `start` and `end` are available
        assert!(
            struct_def.fields.iter().any(|field| {
                field.type_id == self.ctx.span_type_id
                    && field.name() == "span"
                    && should_flatten_field(field, self.ctx.schema)
            }),
            "`#[estree(from_span)]` can only be used on a field of a struct with a flattened `span: Span` field: `{}::{}`",
            struct_def.name(),
            field.name(),
        );

        self.dependent_field_names.insert("start".to_string());
        self.dependent_field_names.insert("end".to_string());

        format!("{prefix}STATE.sourceText.slice(start, end)")
    }

    fn generate_struct_field_added(
        &mut self,
        struct_def: &StructDef,
        field_name: &str,
        converter_name: &str,
        struct_offset: u32,
        mut deser_type: DeserializerType,
    ) {
        let converter = self.ctx.schema.meta_by_name(converter_name);

        if converter.estree.is_js {
            deser_type = DeserializerType::JsOnly;
        } else if converter.estree.is_ts {
            deser_type = DeserializerType::TsOnly;
        }

        let (value, preamble, position) =
            self.apply_field_converter(converter, struct_def, struct_offset).unwrap();
        self.fields.insert(
            field_name.to_string(),
            StructFieldValue { value, preamble, deser_type, position },
        );
    }

    /// Get `raw_deser` for a field's converter, and replace placeholders within it
    /// (see [`replace_placeholders`]).
    ///
    /// Returns value, preamble (code which must run before calculating value),
    /// and position of value.
    ///
    /// Returns `None` if converter is not annotated `#[estree(raw_deser = "...")]`.
    fn apply_field_converter(
        &mut self,
        converter: &MetaType,
        struct_def: &StructDef,
        struct_offset: u32,
    ) -> Option<(String, Option<String>, StructFieldPosition)> {
        let raw_deser = converter.estree.raw_deser.as_deref()?;
        // If value contains a function call or a branch, converter calculates it in its preamble
        let position = if converter.estree.raw_deser_inline {
            // Value is calculated within the object literal, where `node` doesn't exist yet
            assert!(
                !(self.is_node && raw_deser_uses_parent(raw_deser)),
                "`{}` is `raw_deser_inline`, so it cannot use `PARENT_NODE`",
                converter.name(),
            );
            StructFieldPosition::Inline
        } else {
            StructFieldPosition::AfterAsParent
        };

        let parent = self.fields_parent();
        let (value, preamble) = replace_placeholders(
            raw_deser,
            Some(struct_def),
            struct_offset,
            parent,
            Some(&mut self.dependent_field_names),
            self.ctx,
        );
        Some((value, preamble, position))
    }
}

/// Code for the body of a struct's deserializer function.
///
/// Fields are added one at a time, and then [`StructBody::finish`] combines the parts.
#[derive(Default)]
struct StructBody {
    /// Code which goes before the object definition. Declarations, and values of fields which
    /// other fields depend on. `late_inline_preamble` is added to the end of it.
    inline_preamble_str: String,
    /// Calculations of values of fields which are calculated before creating the object,
    /// and preambles of fields which are calculated before or within the object definition.
    /// Added to end of `inline_preamble_str`, as they may depend on declarations in it.
    late_inline_preamble: Vec<String>,
    /// Properties of the object literal
    fields_str: String,
    /// Code which goes after the object definition, before all assignments.
    /// Values of fields which other fields depend on, which are assigned after creating the object.
    assignments_preamble_str: String,
    /// Assignments of fields to the object after creating it, and those fields' preambles
    assignments_str: String,
    /// `true` if any field's value is calculated before creating the object, and stored in a var
    needs_inlining_barrier: bool,
}

impl StructBody {
    /// Add a field whose value is spread into the object literal (`...value`).
    ///
    /// `value` is the field's value without the `...` prefix.
    fn add_spread_field(&mut self, value: &str, field: &StructFieldValue) {
        assert!(field.position == StructFieldPosition::Inline, "Spread fields must be inlined");
        assert!(field.preamble.is_none(), "Spread fields cannot have a preamble");
        match field.deser_type {
            DeserializerType::Both => write_it!(self.fields_str, "...{value},"),
            DeserializerType::JsOnly => write_it!(self.fields_str, "...(!IS_TS && {value}),"),
            DeserializerType::TsOnly => write_it!(self.fields_str, "...(IS_TS && {value}),"),
        }
    }

    /// Add a field whose value is calculated before creating the object, or within
    /// the object literal ([`StructFieldPosition::Before`] or [`StructFieldPosition::Inline`]).
    ///
    /// - `is_dependent`: `true` if other fields depend on this field's value.
    /// - `uses_inline_assignment`: `true` if field should use the inline assignment pattern
    ///   (`var x; return { x: x = value };`).
    fn add_initialized_field(
        &mut self,
        field_name: &str,
        field: StructFieldValue,
        is_dependent: bool,
        uses_inline_assignment: bool,
    ) {
        let StructFieldValue { value, preamble, deser_type, position } = field;

        // Preamble goes before the value is calculated, before creating the object.
        // Values of fields which other fields depend on are calculated in
        // `inline_preamble_str`.
        if let Some(preamble) = preamble {
            if is_dependent {
                write_it!(self.inline_preamble_str, "{preamble}\n");
            } else {
                self.late_inline_preamble.push(preamble);
            }
        }

        let value = if uses_inline_assignment {
            // Use inline assignment pattern: `var x; return { x: x = value };`
            // This allows minifiers to eliminate the variable when RANGE is false.
            write_it!(self.inline_preamble_str, "var {field_name};\n");
            Cow::Owned(format!("{field_name} = {value}"))
        } else if is_dependent {
            write_it!(self.inline_preamble_str, "var {field_name} = {value};\n");
            Cow::Borrowed(field_name)
        } else if position == StructFieldPosition::Before {
            // Calculate value before creating the object (see below).
            // If field is only in JS or TS deserializer, only calculate it in that one.
            // Add to end of `late_inline_preamble`, which goes after all other
            // declarations, which value may depend on.
            let init: Cow<str> = match deser_type {
                DeserializerType::Both => Cow::Borrowed(value.as_str()),
                DeserializerType::JsOnly => Cow::Owned(format!("!IS_TS ? {value} : null")),
                DeserializerType::TsOnly => Cow::Owned(format!("IS_TS ? {value} : null")),
            };
            self.late_inline_preamble.push(format!("var {field_name} = {init};"));
            self.needs_inlining_barrier = true;
            Cow::Borrowed(field_name)
        } else {
            Cow::Borrowed(value.as_str())
        };

        if deser_type == DeserializerType::Both {
            write_it!(self.fields_str, "{field_name}: {value},");
        } else {
            let condition = match deser_type {
                DeserializerType::JsOnly => "!IS_TS",
                DeserializerType::TsOnly => "IS_TS",
                DeserializerType::Both => unreachable!(),
            };
            write_it!(self.fields_str, "...({condition} && {{ {field_name}: {value} }}),");
        }
    }

    /// Add a field which is assigned to the object after creating it
    /// ([`StructFieldPosition::After`] or [`StructFieldPosition::AfterAsParent`]).
    ///
    /// - `is_dependent`: `true` if other fields depend on this field's value.
    fn add_assigned_field(
        &mut self,
        field_name: &str,
        field: &StructFieldValue,
        is_dependent: bool,
    ) {
        let StructFieldValue { value, preamble, deser_type, .. } = field;

        // Fields which other fields depend on are calculated before all assignments.
        // Other fields' preambles go immediately before their assignment, so values in them
        // are calculated just before they're used.
        let value = if is_dependent {
            if let Some(preamble) = preamble {
                write_it!(self.assignments_preamble_str, "{preamble}\n");
            }
            write_it!(self.assignments_preamble_str, "var {field_name} = {value};\n");
            field_name
        } else {
            if let Some(preamble) = preamble {
                write_it!(self.assignments_str, "{preamble}\n");
            }
            value
        };

        if *deser_type == DeserializerType::Both {
            write_it!(self.fields_str, "{field_name}: null,");
            if value != "null" {
                write_it!(self.assignments_str, "node.{field_name} = {value};");
            }
        } else {
            let condition = match deser_type {
                DeserializerType::JsOnly => "!IS_TS",
                DeserializerType::TsOnly => "IS_TS",
                DeserializerType::Both => unreachable!(),
            };
            write_it!(self.fields_str, "...({condition} && {{ {field_name}: null }}),");
            if value != "null" {
                write_it!(self.assignments_str, "if ({condition}) node.{field_name} = {value};");
            }
        }
    }

    /// Combine the parts into the body of the deserializer function.
    ///
    /// `is_node` is `true` if the struct is an AST node, which has a `parent` field.
    fn finish(mut self, is_node: bool) -> String {
        for part in self.late_inline_preamble {
            self.inline_preamble_str.push_str(part.trim());
        }

        if is_node {
            self.fields_str.push_str("...(PARENT && { parent }),\n");
        }

        // Values of fields which contain a function call or a branch are calculated before creating
        // the object. So V8 doesn't need to keep the object alive across function calls, and can write
        // all fields when it allocates the object, instead of writing placeholders and overwriting them.
        // `INLINING_BARRIER();` stops the minifier moving them back into the object literal.
        // See [`PostProcess`].
        if self.needs_inlining_barrier {
            write_it!(self.inline_preamble_str, "{INLINING_BARRIER}();\n");
        }

        let Self {
            inline_preamble_str, fields_str, assignments_preamble_str, assignments_str, ..
        } = self;

        if assignments_preamble_str.is_empty() && assignments_str.is_empty() {
            // Nothing to do after creating the object, so return it directly, without a `node` var
            format!(
                "
                {inline_preamble_str}
                return {{
                    {fields_str}
                }};
                "
            )
        } else {
            format!(
                "
                {inline_preamble_str}
                var node = {{
                    {fields_str}
                }};
                {assignments_preamble_str}
                {assignments_str}
                return node;
                "
            )
        }
    }
}
