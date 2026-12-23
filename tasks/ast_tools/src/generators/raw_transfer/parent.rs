//! Calculation of which types' deserializers need the parent of the value they deserialize.
//!
//! A deserializer function which needs the parent takes it as a `parent` param.

use rustc_hash::FxHashSet;

use oxc_index::{IndexVec, index_vec};

use crate::{
    codegen::DeriveId,
    derives::estree::{should_flatten_field, should_skip_enum_variant, should_skip_field},
    schema::{Def, EnumDef, Schema, StructDef, TypeDef, TypeId},
};

use super::{context::Context, deser_name::DeserializeFunctionName};

/// Index of `parent` param in deserializer functions which take one.
/// `pos` is the 1st param, and `parent` is the 2nd.
pub(super) const PARENT_PARAM_INDEX: usize = 1;

/// State of calculation for whether a type's deserializer needs the parent.
///
/// Same as `CalculationState` in `scopes_collector.rs`.
/// Types can be recursive, so need to avoid infinite loops.
///
/// * When start calculating for a type, state is set to `Calculating`.
/// * If can definitively determine whether type needs the parent, state is set to `Calculated`.
/// * If hit a circular reference, state is set back to `NotCalculated`.
///   It will be possible to determine definitively whether type needs the parent later on.
#[derive(Clone, Copy, PartialEq, Eq)]
enum CalculationState {
    Calculated(bool),
    NotCalculated,
    Calculating,
}

/// Get whether each type's deserializer needs the parent of the value it deserializes.
///
/// A deserializer needs the parent if it creates an AST node (which has a `parent` field),
/// or calls another deserializer which needs the parent:
///
/// - Structs which are AST nodes create a node, so they need the parent.
/// - Other structs, and enums, `Option`s, `Vec`s, `Box`es, `Pointer`s and `Cell`s, need the parent
///   if any of their fields' / variants' / contents' deserializers do.
/// - Custom deserializers (`#[estree(raw_deser = "...")]`) need the parent if they use
///   `PARENT_NODE` (see [`raw_deser_uses_parent`]).
///
/// Types can be recursive. Circular references are handled the same way as in `ScopesCalculator`
/// in `scopes_collector.rs` (see [`CalculationState`]).
pub(super) fn get_parent_types(
    estree_derive_id: DeriveId,
    schema: &Schema,
) -> IndexVec<TypeId, bool> {
    let mut calculator = ParentTypesCalculator::new(estree_derive_id, schema);

    for type_id in schema.types.indices() {
        let state = calculator.calculate_type(type_id);
        if state == CalculationState::NotCalculated {
            // No child needs the parent, but hit a circular reference.
            // As this was the starting point of traversal through types graph,
            // circular references can't lead to a type which needs the parent.
            // So this type does not need the parent.
            calculator.states[type_id] = CalculationState::Calculated(false);
        }
    }

    calculator
        .states
        .iter()
        .map(|&state| match state {
            CalculationState::Calculated(takes_parent) => takes_parent,
            CalculationState::NotCalculated | CalculationState::Calculating => unreachable!(),
        })
        .collect()
}

/// Calculator of which types' deserializers need the parent.
///
/// See [`get_parent_types`].
struct ParentTypesCalculator<'s> {
    /// Calculation state of each type
    states: IndexVec<TypeId, CalculationState>,
    /// ID of `ESTree` derive
    estree_derive_id: DeriveId,
    /// Schema
    schema: &'s Schema,
}

impl<'s> ParentTypesCalculator<'s> {
    /// Create [`ParentTypesCalculator`].
    fn new(estree_derive_id: DeriveId, schema: &'s Schema) -> Self {
        let states = index_vec![CalculationState::NotCalculated; schema.types.len()];
        Self { states, estree_derive_id, schema }
    }

    /// Calculate if a type's deserializer needs the parent.
    ///
    /// Returns:
    /// * `Calculated(true)` if definitely needs the parent.
    /// * `Calculated(false)` if definitely does not need the parent.
    /// * `NotCalculated` if not possible to determine definitively due to circular dependency.
    fn calculate_type(&mut self, type_id: TypeId) -> CalculationState {
        match self.states[type_id] {
            // Already calculated. Return result.
            state @ CalculationState::Calculated(_) => return state,
            // Currently calculating. Exit to avoid infinite loop.
            CalculationState::Calculating => return CalculationState::NotCalculated,
            // Not yet calculated. Calculate now.
            CalculationState::NotCalculated => {}
        }

        // Flag that currently calculating
        self.states[type_id] = CalculationState::Calculating;

        let state = match &self.schema.types[type_id] {
            TypeDef::Struct(struct_def) => self.calculate_struct(struct_def),
            TypeDef::Enum(enum_def) => self.calculate_enum(enum_def),
            TypeDef::Primitive(_) => CalculationState::Calculated(false),
            // Containers need the parent if their inner type's deserializer does
            TypeDef::Option(option_def) => self.calculate_type(option_def.inner_type_id),
            TypeDef::Vec(vec_def) => self.calculate_type(vec_def.inner_type_id),
            TypeDef::Box(box_def) => self.calculate_type(box_def.inner_type_id),
            TypeDef::Pointer(pointer_def) => self.calculate_type(pointer_def.inner_type_id),
            TypeDef::Cell(cell_def) => self.calculate_type(cell_def.inner_type_id),
        };

        // Either `Calculated(true)`, `Calculated(false)`, or `NotCalculated`.
        // Note: Never `Calculating`.
        self.states[type_id] = state;

        state
    }

    /// Calculate if a struct's deserializer needs the parent.
    ///
    /// Returns same as [`Self::calculate_type`].
    fn calculate_struct(&mut self, struct_def: &StructDef) -> CalculationState {
        if !struct_def.generates_derive(self.estree_derive_id) || struct_def.estree.skip {
            return CalculationState::Calculated(false);
        }

        if let Some(converter_name) = &struct_def.estree.via
            && let Some(raw_deser) =
                self.schema.meta_by_name(converter_name).estree.raw_deser.as_deref()
        {
            return CalculationState::Calculated(raw_deser_uses_parent(raw_deser));
        }

        if is_node_struct(struct_def) {
            return CalculationState::Calculated(true);
        }

        self.calculate_struct_fields(struct_def)
    }

    /// Calculate if any of a struct's fields' deserializers need the parent.
    ///
    /// Fields of flattened structs count as fields of this struct.
    /// Follows the same logic as `StructDeserializerGenerator::generate_struct_fields`.
    ///
    /// Returns same as [`Self::calculate_type`].
    fn calculate_struct_fields(&mut self, struct_def: &StructDef) -> CalculationState {
        combine_states(
            struct_def
                .estree
                .field_indices
                .iter()
                .map(|&field_index| self.calculate_struct_field(struct_def, field_index as usize)),
        )
    }

    /// Calculate if a struct field's deserializer needs the parent.
    ///
    /// Returns same as [`Self::calculate_type`].
    fn calculate_struct_field(
        &mut self,
        struct_def: &StructDef,
        field_index: usize,
    ) -> CalculationState {
        let schema = self.schema;

        let Some(field) = struct_def.fields.get(field_index) else {
            let (_, converter_name) =
                &struct_def.estree.add_fields[field_index - struct_def.fields.len()];
            return CalculationState::Calculated(converter_uses_parent(converter_name, schema));
        };

        if should_skip_field(field, schema) {
            return CalculationState::Calculated(false);
        }

        if should_flatten_field(field, schema) {
            let field_struct_def = field.type_def(schema).as_struct().unwrap();
            return self.calculate_struct_fields(field_struct_def);
        }

        if field.estree.prepend_field_index.is_some() || field.estree.append_field_index.is_some() {
            return combine_states(
                [
                    Some(field_index),
                    field.estree.prepend_field_index,
                    field.estree.append_field_index,
                ]
                .into_iter()
                .flatten()
                .map(|index| self.calculate_type(struct_def.fields[index].type_id)),
            );
        }

        if field.estree.from_span {
            return CalculationState::Calculated(false);
        }

        if let Some(converter_name) = &field.estree.via {
            return CalculationState::Calculated(converter_uses_parent(converter_name, schema));
        }

        self.calculate_type(field.type_id)
    }

    /// Calculate if an enum's deserializer needs the parent.
    ///
    /// Returns same as [`Self::calculate_type`].
    fn calculate_enum(&mut self, enum_def: &EnumDef) -> CalculationState {
        if !enum_def.generates_derive(self.estree_derive_id) || enum_def.estree.skip {
            return CalculationState::Calculated(false);
        }

        let schema = self.schema;

        if let Some(converter_name) = &enum_def.estree.via
            && let Some(raw_deser) = schema.meta_by_name(converter_name).estree.raw_deser.as_deref()
        {
            return CalculationState::Calculated(raw_deser_uses_parent(raw_deser));
        }

        combine_states(
            enum_def.all_variants(schema).filter(|variant| !should_skip_enum_variant(variant)).map(
                |variant| {
                    if let Some(converter_name) = &variant.estree.via {
                        CalculationState::Calculated(converter_uses_parent(converter_name, schema))
                    } else if let Some(variant_type_id) = variant.field_type_id {
                        self.calculate_type(variant_type_id)
                    } else {
                        CalculationState::Calculated(false)
                    }
                },
            ),
        )
    }
}

/// Combine calculation states of a type's children.
///
/// Returns:
/// * `Calculated(true)` if any child needs the parent.
/// * `NotCalculated` if no child needs the parent, but some could not be determined definitively
///   due to circular dependency.
/// * `Calculated(false)` if no child needs the parent.
///
/// Stops consuming `states` at the first `Calculated(true)`.
fn combine_states(states: impl IntoIterator<Item = CalculationState>) -> CalculationState {
    let mut combined = CalculationState::Calculated(false);
    for state in states {
        match state {
            CalculationState::Calculated(true) => return state,
            CalculationState::Calculated(false) => {}
            CalculationState::NotCalculated => combined = CalculationState::NotCalculated,
            CalculationState::Calculating => unreachable!(),
        }
    }

    combined
}

/// Get whether a converter's custom deserializer uses the parent.
fn converter_uses_parent(converter_name: &str, schema: &Schema) -> bool {
    let converter = schema.meta_by_name(converter_name);
    converter.estree.raw_deser.as_deref().is_some_and(raw_deser_uses_parent)
}

/// Get whether custom deserializer code uses the parent.
///
/// Custom deserializers can only refer to the parent as `PARENT_NODE`.
pub(super) fn raw_deser_uses_parent(code: &str) -> bool {
    code.contains("PARENT_NODE")
}

/// Get whether a struct is an AST node, which has `type` and `parent` fields.
///
/// Only applies to structs which are deserialized from their fields. For a struct which has
/// a custom deserializer (`#[estree(via = ...)]`), the custom deserializer creates the object.
///
/// A struct has a `type` field unless it's marked `#[estree(no_type)]`.
/// `StructDeserializerGenerator::generate_body` asserts that a struct which is marked
/// `#[estree(no_type)]` doesn't have one.
pub(super) fn is_node_struct(struct_def: &StructDef) -> bool {
    !struct_def.estree.no_type && !struct_def.estree.no_parent
}

/// Get names of all deserializer functions which take a `parent` param.
///
/// The set also contains names for types which have no deserializer function of their own
/// (e.g. `Box`es). Those names don't match any function, so they have no effect.
pub(super) fn get_parent_fn_names(ctx: &Context) -> FxHashSet<String> {
    ctx.schema
        .types
        .iter()
        .filter(|type_def| ctx.parent_types[type_def.id()])
        .map(|type_def| type_def.deser_name(ctx.schema))
        .collect()
}
