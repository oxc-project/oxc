//! Generator for `oxc_traverse` crate.
//!
//! Generates 3 files:
//! * `traverse.rs` - `Traverse` trait with `enter_*` / `exit_*` methods.
//! * `walk.rs` - Unsafe `walk_*` functions for AST traversal.
//! * `ancestor.rs` - Ancestor tracking types and offset constants.

pub(super) mod ancestor;
pub(super) mod walk;

use proc_macro2::TokenStream;
use quote::quote;

use crate::{
    Codegen, Generator, TRAVERSE_CRATE_PATH,
    output::{Output, output_path},
    schema::{Def, Schema, StructOrEnum},
};

use self::ancestor::is_visited_ast_type;

use super::define_generator;

pub struct TraverseGenerator;

define_generator!(TraverseGenerator);

impl Generator for TraverseGenerator {
    fn generate_many(&self, schema: &Schema, _codegen: &Codegen) -> Vec<Output> {
        let config = TraverseTraitConfig::traverse();
        let js_config = TraverseTraitConfig::traverse_js();
        vec![
            Output::Rust {
                path: output_path(TRAVERSE_CRATE_PATH, "traverse.rs"),
                tokens: generate_traverse_trait(schema, &config),
            },
            Output::Rust {
                path: output_path(TRAVERSE_CRATE_PATH, "traverse_js.rs"),
                tokens: generate_traverse_trait(schema, &js_config),
            },
            Output::Rust {
                path: output_path(TRAVERSE_CRATE_PATH, "walk.rs"),
                tokens: generate_walk_traverse(schema),
            },
            Output::Rust {
                path: output_path(TRAVERSE_CRATE_PATH, "walk_js.rs"),
                tokens: walk::generate_walk(schema, &walk::WalkConfig::traverse_js()),
            },
            Output::Rust {
                path: output_path(TRAVERSE_CRATE_PATH, "ancestor.rs"),
                tokens: ancestor::generate_ancestor(schema, false),
            },
        ]
    }
}

pub(super) fn generate_walk_traverse(schema: &Schema) -> TokenStream {
    walk::generate_walk(schema, &walk::WalkConfig::traverse())
}

pub(super) fn generate_walk_minifier(schema: &Schema) -> TokenStream {
    walk::generate_walk(schema, &walk::WalkConfig::minifier())
}

pub(super) fn generate_ancestor_minifier(schema: &Schema) -> TokenStream {
    ancestor::generate_ancestor(schema, true)
}

pub(super) struct TraverseTraitConfig {
    pub trait_ident: syn::Ident,
    pub trait_generics: TokenStream,
    pub ctx_ty: TokenStream,
    pub ctx_use: TokenStream,
    pub js_only: bool,
}

impl TraverseTraitConfig {
    pub fn traverse() -> Self {
        Self {
            trait_ident: quote::format_ident!("Traverse"),
            trait_generics: quote! { <'a, State> },
            ctx_ty: quote! { TraverseCtx<'a, State> },
            ctx_use: quote! { use crate::TraverseCtx; },
            js_only: false,
        }
    }

    pub fn traverse_js() -> Self {
        Self {
            trait_ident: quote::format_ident!("TraverseJs"),
            trait_generics: quote! { <'a, State> },
            ctx_ty: quote! { TraverseCtx<'a, State> },
            ctx_use: quote! { use crate::TraverseCtx; },
            js_only: true,
        }
    }

    pub fn minifier() -> Self {
        Self {
            trait_ident: quote::format_ident!("Traverse"),
            trait_generics: quote! { <'a> },
            ctx_ty: quote! { TraverseCtx<'a> },
            ctx_use: quote! { use crate::TraverseCtx; },
            js_only: true,
        }
    }
}

pub(super) fn generate_traverse_trait(
    schema: &Schema,
    config: &TraverseTraitConfig,
) -> TokenStream {
    let ctx_ty = &config.ctx_ty;
    let trait_ident = &config.trait_ident;
    let trait_generics = &config.trait_generics;
    let ctx_use = &config.ctx_use;
    let mut methods = quote!();

    for type_def in schema.structs_and_enums() {
        if !is_visited_ast_type(type_def, schema, config.js_only) {
            continue;
        }

        let (visitor_names, ty) = match type_def {
            StructOrEnum::Struct(s) => (s.visit.visitor_names.as_ref().unwrap(), s.ty(schema)),
            StructOrEnum::Enum(e) => (e.visit.visitor_names.as_ref().unwrap(), e.ty(schema)),
        };

        let snake_name = traverse_snake_name(visitor_names);
        let enter_ident = quote::format_ident!("enter_{snake_name}");
        let exit_ident = quote::format_ident!("exit_{snake_name}");

        methods.extend(quote! {
            ///@@line_break
            #[inline]
            fn #enter_ident(&mut self, node: &mut #ty, ctx: &mut #ctx_ty) {}
            #[inline]
            fn #exit_ident(&mut self, node: &mut #ty, ctx: &mut #ctx_ty) {}
        });
    }

    // Special "Statements" type: ArenaVec<'a, Statement<'a>>
    methods.extend(quote! {
        ///@@line_break
        #[inline]
        fn enter_statements(&mut self, node: &mut ArenaVec<'a, Statement<'a>>, ctx: &mut #ctx_ty) {}
        #[inline]
        fn exit_statements(&mut self, node: &mut ArenaVec<'a, Statement<'a>>, ctx: &mut #ctx_ty) {}
    });

    quote! {
        use oxc_allocator::ArenaVec;
        use oxc_ast::ast::*;

        ///@@line_break
        #ctx_use

        ///@@line_break
        #[expect(unused_variables)]
        pub trait #trait_ident #trait_generics {
            #methods
        }
    }
}

/// Extract snake_name from visitor names (strip `visit_` prefix).
///
/// e.g. `VisitorNames { visit: "visit_program", .. }` -> `"program"`.
pub(super) fn traverse_snake_name(
    visitor_names: &crate::schema::extensions::visit::VisitorNames,
) -> &str {
    visitor_names.visit.strip_prefix("visit_").unwrap()
}
