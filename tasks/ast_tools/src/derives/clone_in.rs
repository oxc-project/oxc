//! Derive for `CloneIn` trait.

use proc_macro2::TokenStream;
use quote::quote;
use syn::Ident;

use crate::{
    Result,
    schema::{Def, EnumDef, FieldDef, Schema, StructDef, TypeDef},
    utils::create_ident,
};

use super::{
    AttrLocation, AttrPart, AttrPositions, Derive, StructOrEnum, attr_positions, define_derive,
};

/// Derive for `CloneIn` trait.
pub struct DeriveCloneIn;

define_derive!(DeriveCloneIn);

impl Derive for DeriveCloneIn {
    fn trait_name(&self) -> &'static str {
        "CloneIn"
    }

    fn trait_has_lifetime(&self) -> bool {
        true
    }

    fn crate_name(&self) -> &'static str {
        "oxc_allocator"
    }

    /// Register that accept `#[clone_in]` attr on structs, enums, or struct fields.
    /// Allow attr on structs and enums which don't derive this trait.
    fn attrs(&self) -> &[(&'static str, AttrPositions)] {
        &[("clone_in", attr_positions!(StructMaybeDerived | EnumMaybeDerived | StructField))]
    }

    /// Parse `#[clone_in(default)]` on struct, enum, or struct field,
    /// or `#[clone_in(semantic_id)]` on struct.
    fn parse_attr(&self, _attr_name: &str, location: AttrLocation, part: AttrPart) -> Result<()> {
        // No need to check attr name is `clone_in`, because that's the only attribute this derive handles.
        match part {
            AttrPart::Tag("default") => match location {
                AttrLocation::Struct(struct_def) => struct_def.clone_in.is_default = true,
                AttrLocation::Enum(enum_def) => enum_def.clone_in.is_default = true,
                AttrLocation::StructField(struct_def, field_index) => {
                    struct_def.fields[field_index].clone_in.is_default = true;
                }
                _ => return Err(()),
            },
            AttrPart::Tag("semantic_id") => match location {
                AttrLocation::Struct(struct_def) => struct_def.clone_in.is_semantic_id = true,
                _ => return Err(()),
            },
            _ => return Err(()),
        }

        Ok(())
    }

    fn prelude(&self) -> TokenStream {
        quote! {
            #![allow(
                unused_imports,
                unused_variables,
                clippy::default_trait_access,
                clippy::inline_always,
                clippy::match_same_arms
            )]

            ///@@line_break
            use std::cell::Cell;

            ///@@line_break
            use oxc_allocator::{Allocator, CloneIn, CloneInOptions, CloneInSize};
        }
    }

    fn derive(&self, type_def: StructOrEnum, schema: &Schema) -> TokenStream {
        match type_def {
            StructOrEnum::Struct(struct_def) => derive_struct(struct_def, schema),
            StructOrEnum::Enum(enum_def) => derive_enum(enum_def, schema),
        }
    }
}

fn derive_struct(struct_def: &StructDef, schema: &Schema) -> TokenStream {
    let type_ident = struct_def.ident();

    let (body, body_uses_options, size_body) = if struct_def.clone_in.is_default {
        (quote!(Default::default()), false, None)
    } else if struct_def.is_bitflags {
        // `bitflags!` types' field is private, so can't clone it.
        // We assume `bitflags!` types are `Copy`.
        (quote!(*self), false, None)
    } else if struct_def.fields.is_empty() {
        (quote!( #type_ident ), false, None)
    } else {
        let fields = struct_def.fields.iter().map(|field| {
            let field_ident = field.ident();
            if struct_field_is_default(field, schema) {
                // Fields (or fields whose type is) marked `#[clone_in(default)]` always reset to their default
                quote!( #field_ident: Default::default() )
            } else if struct_field_is_semantic_id_cell_option(field, schema) {
                // `Cell<Option<Id>>` semantic ID fields (`scope_id`, `symbol_id`, `reference_id`, `label_id`)
                // clone via `SemanticId::clone_cell_option_id`, which keeps the ID or resets it to `None`,
                // depending on `with_semantic_ids`.
                //
                // The generic `Option<T>` / `Cell<T>` `CloneIn` impls can't produce that reset -
                // `Option<T>`'s impl maps over `Some`, which would reset `Some(id)` to `Some(dummy)`, not `None`.
                //
                // `SemanticId` lives in `oxc_syntax`, so it's named by its full path here rather than
                // imported in the prelude (which is shared with crates that don't depend on `oxc_syntax`).
                quote!( #field_ident: oxc_syntax::semantic_id::SemanticId::clone_cell_option_id(&self.#field_ident, options.semantic_ids) )
            } else {
                quote!( #field_ident: CloneIn::clone_in_impl(&self.#field_ident, options, allocator) )
            }
        });
        // Defaults and semantic IDs allocate nothing
        let sizes = struct_def
            .fields
            .iter()
            .filter(|field| {
                !struct_field_is_default(field, schema)
                    && !struct_field_is_semantic_id_cell_option(field, schema)
            })
            .map(|field| {
                let field_ident = field.ident();
                quote!( CloneInSize::clone_in_size_impl(&self.#field_ident, options) )
            })
            .collect::<Vec<_>>();
        let size_body = if sizes.is_empty() { None } else { Some(quote!( #(#sizes)+* )) };
        (quote!( #type_ident { #(#fields),* } ), true, size_body)
    };

    // Add `#[inline(always)]` to methods for `bitflags!` types, because they're no-ops
    let inline_always = struct_def.is_bitflags;

    generate_impl(
        &type_ident,
        &body,
        size_body.as_ref(),
        struct_def.has_lifetime,
        inline_always,
        body_uses_options,
    )
}

/// Get if a struct field should be filled with default value when cloning.
///
/// This is that case if either:
/// 1. Struct field has `#[clone_in(default)]` attr. or
/// 2. The field's type has `#[clone_in(default)]` attr.
fn struct_field_is_default(field: &FieldDef, schema: &Schema) -> bool {
    if field.clone_in.is_default {
        true
    } else {
        let innermost_type = field.type_def(schema).innermost_type(schema);
        match innermost_type {
            TypeDef::Struct(struct_def) => struct_def.clone_in.is_default,
            TypeDef::Enum(enum_def) => enum_def.clone_in.is_default,
            _ => false,
        }
    }
}

/// Get if a struct field is a `Cell<Option<Id>>`, where `Id` is a semantic ID type
/// (marked `#[clone_in(semantic_id)]`).
///
/// Such fields are cloned with `SemanticId::clone_cell_option_id`.
fn struct_field_is_semantic_id_cell_option(field: &FieldDef, schema: &Schema) -> bool {
    let TypeDef::Cell(cell_def) = field.type_def(schema) else { return false };
    let TypeDef::Option(option_def) = cell_def.inner_type(schema) else { return false };
    let TypeDef::Struct(struct_def) = option_def.inner_type(schema) else { return false };
    struct_def.clone_in.is_semantic_id
}

fn derive_enum(enum_def: &EnumDef, schema: &Schema) -> TokenStream {
    let type_ident = enum_def.ident();

    let (body, body_uses_options, size_body) = if enum_def.clone_in.is_default {
        (quote!(Default::default()), false, None)
    } else if enum_def.is_fieldless() {
        // Fieldless enums are always `Copy`
        (quote!(*self), false, None)
    } else {
        let (body, size_body) = derive_enum_body(enum_def, &type_ident, schema);
        (body, true, Some(size_body))
    };

    // Add `#[inline(always)]` to methods for fieldless enums, because they're no-ops
    let inline_always = enum_def.is_fieldless();

    generate_impl(
        &type_ident,
        &body,
        size_body.as_ref(),
        enum_def.has_lifetime,
        inline_always,
        body_uses_options,
    )
}

/// Generate the `match` body for an enum's `clone_in_impl` method.
///
/// Own variants are cloned arm-by-arm. Variants inherited via `INHERIT` are *not* expanded individually.
/// Instead they are delegated to the inherited enum's own `CloneIn` impl, using `to_*` reference cast
/// (narrow `&Self` to `&Inherited`), and the generated `From` impl (widen the clone back to `Self`).
/// Both casts are zero-cost because the inherited variants share discriminants and layout with the parent enum.
///
/// This avoids re-emitting the parent enum's variant arms (e.g. all of `Expression`'s ~30 variants)
/// in every inheriting enum (`Argument`, `PropertyKey`, ...), which is a large source of binary bloat.
///
/// `options` is threaded through as a runtime value so a single traversal serves
/// `clone_in`, `clone_in_with_semantic_ids` and `clone_in_with_options`.
///
/// Returns the `match` bodies of `clone_in_impl` and `clone_in_size_impl`.
fn derive_enum_body(
    enum_def: &EnumDef,
    type_ident: &Ident,
    schema: &Schema,
) -> (TokenStream, TokenStream) {
    let own_arms = enum_def.variants.iter().map(|variant| {
        let ident = variant.ident();
        if variant.is_fieldless() {
            quote!( Self::#ident => #type_ident::#ident )
        } else {
            quote!( Self::#ident(it) => #type_ident::#ident(CloneIn::clone_in_impl(it, options, allocator)) )
        }
    });

    let own_size_arms = enum_def.variants.iter().map(|variant| {
        let ident = variant.ident();
        if variant.is_fieldless() {
            quote!( Self::#ident => 0 )
        } else {
            quote!( Self::#ident(it) => CloneInSize::clone_in_size_impl(it, options) )
        }
    });

    let mut inherited_arms = vec![];
    let mut inherited_size_arms = vec![];
    for &inherits_id in &enum_def.inherits {
        let inherited = schema.enum_def(inherits_id);

        let patterns = inherited
            .all_variants(schema)
            .map(|variant| {
                let ident = variant.ident();
                if variant.is_fieldless() {
                    quote!( Self::#ident )
                } else {
                    quote!( Self::#ident(_) )
                }
            })
            .collect::<Vec<_>>();

        let to_inherited = create_ident(&format!("to_{}", inherited.snake_name()));
        inherited_arms.push(quote! {
            #(#patterns)|* => {
                #type_ident::from(CloneIn::clone_in_impl(self.#to_inherited(), options, allocator))
            }
        });
        inherited_size_arms.push(quote! {
            #(#patterns)|* => CloneInSize::clone_in_size_impl(self.#to_inherited(), options)
        });
    }

    let body = quote! {
        match self {
            #(#own_arms,)*
            #(#inherited_arms,)*
        }
    };
    let size_body = quote! {
        match self {
            #(#own_size_arms,)*
            #(#inherited_size_arms,)*
        }
    };
    (body, size_body)
}

fn generate_impl(
    type_ident: &Ident,
    clone_in_impl_body: &TokenStream,
    clone_in_size_body: Option<&TokenStream>,
    has_lifetime: bool,
    inline_always: bool,
    body_uses_options: bool,
) -> TokenStream {
    let (from_lifetime, to_lifetime) =
        if has_lifetime { (quote!( <'_> ), quote!( <'new_alloc> )) } else { (quote!(), quote!()) };

    let inline = if inline_always { quote!( #[inline(always)] ) } else { quote!() };

    // A single `clone_in_impl` traversal serves all public methods. Name `options` `_`-prefixed when
    // the body ignores it (default structs, empty structs, fieldless enums) to avoid an unused warning.
    let options_param = if body_uses_options { quote!(options) } else { quote!(_options) };

    // Types which allocate nothing when cloned have size `0`
    let (size_options_param, size_body) = match clone_in_size_body {
        Some(body) => (quote!(options), body.clone()),
        None => (quote!(_options), quote!(0)),
    };

    quote! {
        impl<'new_alloc> CloneIn<'new_alloc> for #type_ident #from_lifetime {
            type Cloned = #type_ident #to_lifetime;

            ///@@line_break
            #inline
            fn clone_in_impl(
                &self,
                #options_param: &CloneInOptions<'new_alloc>,
                allocator: &'new_alloc Allocator,
            ) -> Self::Cloned {
                #clone_in_impl_body
            }
        }

        ///@@line_break
        impl CloneInSize for #type_ident #from_lifetime {
            #inline
            fn clone_in_size_impl(&self, #size_options_param: &CloneInOptions<'_>) -> usize {
                #size_body
            }
        }
    }
}
