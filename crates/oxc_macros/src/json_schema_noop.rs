//! A stand-in for `#[derive(schemars::JsonSchema)]` that generates no schema code.
//!
//! `oxc_linter` only needs rule config JSON schemas when the `ruledocs` feature is
//! enabled (website / schema generation). Without it, `schemars::JsonSchema` resolves
//! to this derive instead, so the many `#[derive(JsonSchema)]` impls are not compiled.
//!
//! The derive still registers the `schemars` and `serde` helper attributes, and it
//! mentions the types, functions and fields that only the real derive would use, so
//! that they are not reported as dead code.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{
    Attribute, Data, DeriveInput, Expr, ExprLit, Fields, Lit, LitStr, Meta, Token,
    punctuated::Punctuated,
};

pub fn derive(input: &DeriveInput) -> TokenStream {
    let mut uses = Vec::new();

    collect_attr_refs(&input.attrs, &mut uses);
    let field_reads = match &input.data {
        Data::Struct(data) => {
            for field in &data.fields {
                collect_attr_refs(&field.attrs, &mut uses);
            }
            let members = data.fields.members();
            match &data.fields {
                Fields::Unit => None,
                _ => Some(quote! { #( let _ = &this.#members; )* }),
            }
        }
        Data::Enum(data) => {
            for variant in &data.variants {
                collect_attr_refs(&variant.attrs, &mut uses);
                for field in &variant.fields {
                    collect_attr_refs(&field.attrs, &mut uses);
                }
            }
            None
        }
        Data::Union(_) => None,
    };

    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let this = field_reads.map(|reads| quote! { let this: &Self = this; #reads });

    quote! {
        // Stub impl so that hand-written schemas referring to this type still type-check.
        // Its methods are `#[inline]`, so they are not code-generated unless called, which
        // only schema generation does (and that requires the `ruledocs` feature).
        #[automatically_derived]
        impl #impl_generics schemars::JsonSchema for #name #ty_generics #where_clause {
            #[inline]
            fn schema_name() -> ::std::string::String {
                ::core::unreachable!("JSON schemas require the `ruledocs` feature")
            }
            #[inline]
            fn json_schema(_: &mut schemars::r#gen::SchemaGenerator) -> schemars::schema::Schema {
                ::core::unreachable!("JSON schemas require the `ruledocs` feature")
            }
        }

        const _: () = {
            #[allow(dead_code, clippy::all, clippy::pedantic)]
            impl #impl_generics #name #ty_generics #where_clause {
                #[inline]
                fn __json_schema_noop_uses(this: &Self) {
                    #this
                    #( #uses )*
                }
            }
        };
    }
}

/// Collect references from `#[schemars(with = "Type", schema_with = "path", default = "path")]`,
/// `#[serde(default = "path")]` and `#[validate(regex = "path")]`.
fn collect_attr_refs(attrs: &[Attribute], uses: &mut Vec<TokenStream>) {
    for attr in attrs {
        let is_schemars = attr.path().is_ident("schemars");
        let is_validate = attr.path().is_ident("validate");
        if !is_schemars && !is_validate && !attr.path().is_ident("serde") {
            continue;
        }
        let Meta::List(list) = &attr.meta else { continue };
        let Ok(metas) = list.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
        else {
            continue;
        };
        for meta in metas {
            let Meta::NameValue(nv) = meta else { continue };
            let Expr::Lit(ExprLit { lit: Lit::Str(value), .. }) = &nv.value else { continue };
            let key = nv.path.get_ident().map(ToString::to_string);
            match key.as_deref() {
                Some("with") if is_schemars => {
                    if let Ok(ty) = value.parse::<syn::Type>() {
                        uses.push(quote! { let _: ::core::marker::PhantomData<#ty>; });
                    }
                }
                Some("schema_with" | "default") => push_path(value, uses),
                Some("regex") if is_validate => {
                    if let Ok(path) = value.parse::<syn::ExprPath>() {
                        uses.push(quote! { let _ = &#path; });
                    }
                }
                _ => {}
            }
        }
    }
}

fn push_path(value: &LitStr, uses: &mut Vec<TokenStream>) {
    if let Ok(path) = value.parse::<syn::ExprPath>() {
        uses.push(quote! { let _ = #path; });
    }
}
