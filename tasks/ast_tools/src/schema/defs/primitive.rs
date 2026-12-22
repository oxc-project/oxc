use proc_macro2::TokenStream;
use quote::quote;

use super::{Containers, Def, Derives, Schema, TypeDef, TypeId, extensions::layout::Layout};

/// Type definition for a primitive type.
///
/// Includes:
/// * Built-ins e.g. `u8`, `&str`.
/// * Special Oxc types e.g. `ScopeId`, `Str`.
#[derive(Debug)]
pub struct PrimitiveDef {
    pub id: TypeId,
    pub name: &'static str,
    pub containers: Containers,
    pub layout: Layout,
}

impl PrimitiveDef {
    /// Create new [`PrimitiveDef`].
    pub fn new(name: &'static str) -> Self {
        Self {
            id: TypeId::DUMMY,
            name,
            containers: Containers::default(),
            layout: Layout::default(),
        }
    }
}

impl Def for PrimitiveDef {
    /// Get [`TypeId`] for type.
    fn id(&self) -> TypeId {
        self.id
    }

    /// Get type name.
    fn name(&self) -> &str {
        self.name
    }

    /// Get all traits which have derives generated for this type.
    ///
    /// Primitives never have any generated derives.
    fn generated_derives(&self) -> Derives {
        Derives::none()
    }

    /// Get if type has a lifetime.
    #[expect(unused_variables)]
    fn has_lifetime(&self, schema: &Schema) -> bool {
        matches!(self.name(), "&str" | "Str" | "Ident" | "JSStr" | "NodeIdCounter")
    }

    /// Get type signature (including lifetimes).
    /// Lifetime is anonymous (`'_`) if `anon` is true.
    #[expect(unused_variables)]
    fn ty_with_lifetime(&self, schema: &Schema, anon: bool) -> TokenStream {
        match self.name() {
            "&str" => {
                if anon {
                    quote!(&str)
                } else {
                    quote!(&'a str)
                }
            }
            "Str" => {
                if anon {
                    quote!(Str<'_>)
                } else {
                    quote!(Str<'a>)
                }
            }
            "Ident" => {
                if anon {
                    quote!(Ident<'_>)
                } else {
                    quote!(Ident<'a>)
                }
            }
            "JSStr" => {
                if anon {
                    quote!(JSStr<'_>)
                } else {
                    quote!(JSStr<'a>)
                }
            }
            "NodeIdCounter" => {
                if anon {
                    quote!(NodeIdCounter<'_>)
                } else {
                    quote!(NodeIdCounter<'a>)
                }
            }
            _ => {
                let ident = self.ident();
                quote!( #ident )
            }
        }
    }

    /// Get inner type, if type has one.
    ///
    /// Primitives don't have an inner type, so returns `None`.
    #[expect(unused_variables)]
    fn maybe_inner_type<'s>(&self, schema: &'s Schema) -> Option<&'s TypeDef> {
        None
    }
}
