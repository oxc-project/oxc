//! Data which all the code that generates deserializers shares.

use rustc_hash::FxHashSet;

use oxc_index::IndexVec;

use crate::{
    codegen::{Codegen, DeriveId},
    schema::{Schema, TypeId},
};

use super::{enums::FieldlessEnums, parent::get_parent_types, vecs::get_concat_target_vec_ids};

/// Data which is calculated before generating any deserializers, and which the code that
/// generates them reads.
pub(super) struct Context<'s> {
    /// Schema
    pub schema: &'s Schema,
    /// ID of `ESTree` derive
    pub estree_derive_id: DeriveId,
    /// `TypeId` for `Span`
    pub span_type_id: TypeId,
    /// Values of fieldless enums
    pub enum_payloads: FieldlessEnums,
    /// `TypeId`s of `Vec`s which are concat targets (see [`get_concat_target_vec_ids`])
    pub concat_target_vec_ids: FxHashSet<TypeId>,
    /// Whether each type's deserializer needs the parent of the value it deserializes
    /// (see [`get_parent_types`]), indexed by `TypeId`
    pub parent_types: IndexVec<TypeId, bool>,
}

impl<'s> Context<'s> {
    /// Create [`Context`].
    pub fn new(schema: &'s Schema, codegen: &Codegen) -> Self {
        let estree_derive_id = codegen.get_derive_id_by_name("ESTree");
        let span_type_id = schema.type_names["Span"];

        // Collect values of fieldless enums before generating any deserializers,
        // as deserializers which contain those enums need their offsets in `ENUM_PAYLOADS`
        let enum_payloads = FieldlessEnums::new(estree_derive_id, schema);

        let concat_target_vec_ids = get_concat_target_vec_ids(schema);

        let parent_types = get_parent_types(estree_derive_id, schema);

        Self {
            schema,
            estree_derive_id,
            span_type_id,
            enum_payloads,
            concat_target_vec_ids,
            parent_types,
        }
    }
}
