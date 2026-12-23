//! Derive for `GetNodeId` trait.

use proc_macro2::TokenStream;
use quote::quote;

use crate::schema::{Def, Schema};

use super::{Derive, StructOrEnum, define_derive};

/// Derive for `GetNodeId` trait.
pub struct DeriveGetNodeId;

define_derive!(DeriveGetNodeId);

impl Derive for DeriveGetNodeId {
    fn trait_name(&self) -> &'static str {
        "GetNodeId"
    }

    fn crate_name(&self) -> &'static str {
        "oxc_syntax"
    }

    fn prelude(&self) -> TokenStream {
        quote! {
            use oxc_syntax::{GetNodeId, node::NodeId};
        }
    }

    fn derive(&self, type_def: StructOrEnum, schema: &Schema) -> TokenStream {
        let ty = type_def.ty_anon(schema);

        let contextual = if let StructOrEnum::Enum(def) = type_def
            && def.all_variants(schema).any(|variant| variant.field_type(schema).unwrap().is_row())
        {
            // Several inherited variants may share a payload (e.g. static
            // and computed string keys). Emit one arm per payload type.
            let mut groups = std::collections::BTreeMap::new();
            for variant in def.all_variants(schema) {
                let field = variant.field_type(schema).unwrap();
                groups
                    .entry((field.id(), field.is_row()))
                    .or_insert_with(Vec::new)
                    .push(variant.ident());
            }
            let cases = groups.into_iter().map(|((_, is_row), names)| {
                if is_row {
                    quote!(#(Self::#names(row))|* => rows.read(row).node_id())
                } else {
                    quote!(#(Self::#names(node))|* => node.node_id())
                }
            });
            quote! {
                #[inline]
                fn node_id_in(&self, rows: oxc_allocator::RowContext<'_>) -> NodeId {
                    match self { #(#cases),* }
                }
            }
        } else {
            quote!()
        };

        quote! {
            impl GetNodeId for #ty {
                #[inline]
                fn node_id(&self) -> NodeId {
                    self.node_id()
                }
                #contextual
            }
        }
    }
}
