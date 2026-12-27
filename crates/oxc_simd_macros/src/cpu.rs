//! The CPU feature sets which the macros generate code for.

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::Ident;

/// A CPU feature set.
///
/// `oxc_simd`'s `cpu` module has a type with the same name for each,
/// and a `DynCpu` variant which holds it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Cpu {
    /// x86_64 with AVX2, BMI1, BMI2, LZCNT and POPCNT
    Avx2,
    /// Little-endian aarch64 with Neon
    Neon,
    /// wasm32 with SIMD128
    Simd128,
    /// No SIMD
    Generic,
}

impl Cpu {
    /// All the feature sets.
    ///
    /// The macros generate code for each feature set in this order,
    /// e.g. `#[cpu_multiversion]`'s entry points and the arms of its `match`.
    pub const ALL: [Cpu; 4] = [Cpu::Avx2, Cpu::Neon, Cpu::Simd128, Cpu::Generic];

    /// The feature set called `ident`, e.g. the `Avx2` in `#[cpu_version(Avx2)]`.
    pub fn from_ident(ident: &Ident) -> Option<Cpu> {
        let name = ident.to_string();
        Cpu::ALL.into_iter().find(|cpu| cpu.name() == name)
    }

    /// Name of the type, and of the `DynCpu` variant.
    pub fn name(self) -> &'static str {
        match self {
            Cpu::Avx2 => "Avx2",
            Cpu::Neon => "Neon",
            Cpu::Simd128 => "Simd128",
            Cpu::Generic => "Generic",
        }
    }

    /// Name in lower case, for the names of generated functions, e.g. `__avx2`.
    pub fn lower_name(self) -> &'static str {
        match self {
            Cpu::Avx2 => "avx2",
            Cpu::Neon => "neon",
            Cpu::Simd128 => "simd128",
            Cpu::Generic => "generic",
        }
    }

    /// Name of the type, as an identifier.
    pub fn ident(self) -> Ident {
        Ident::new(self.name(), Span::call_site())
    }

    /// The type, with its path, e.g. `::oxc_simd::Avx2`.
    pub fn ty(self) -> TokenStream {
        let name = self.ident();
        quote!(::oxc_simd::#name)
    }

    /// The `DynCpu` variant which holds the type, e.g. `::oxc_simd::DynCpu::Avx2`.
    pub fn variant(self) -> TokenStream {
        let name = self.ident();
        quote!(::oxc_simd::DynCpu::#name)
    }

    /// `cfg` predicate for the platforms where the feature set's type is uninhabited,
    /// so no value of it can exist.
    ///
    /// Must match the `cfg_select!` in the type's definition in `oxc_simd`'s `cpu` module.
    pub fn uninhabited_cfg(self) -> TokenStream {
        match self {
            Cpu::Avx2 => quote!(not(target_arch = "x86_64")),
            Cpu::Neon => quote! {
                not(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon"))
            },
            Cpu::Simd128 => quote!(not(all(target_arch = "wasm32", target_feature = "simd128"))),
            Cpu::Generic => quote! {
                any(
                    all(
                        target_arch = "x86_64",
                        target_feature = "avx2", target_feature = "bmi1", target_feature = "bmi2",
                        target_feature = "lzcnt", target_feature = "popcnt"
                    ),
                    all(target_arch = "aarch64", target_endian = "little", target_feature = "neon"),
                    all(target_arch = "wasm32", target_feature = "simd128")
                )
            },
        }
    }

    /// Attribute which compiles a function with the feature set's target features,
    /// on the platform which supports the feature set.
    ///
    /// Other platforms don't have those target features, so there the attribute does nothing.
    ///
    /// For `Simd128`, it also does nothing on wasm32 without SIMD128 enabled for the whole crate.
    /// See the comment below.
    pub fn target_feature_attr(self) -> TokenStream {
        match self {
            Cpu::Avx2 => quote! {
                #[cfg_attr(
                    target_arch = "x86_64",
                    target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")
                )]
            },
            Cpu::Neon => quote! {
                #[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
            },
            // Only where SIMD128 is enabled for the whole crate - a WASM module which contains
            // a SIMD instruction anywhere fails to load on an engine without SIMD support
            Cpu::Simd128 => quote! {
                #[cfg_attr(
                    all(target_arch = "wasm32", target_feature = "simd128"),
                    target_feature(enable = "simd128")
                )]
            },
            // Generic code has no target features of its own. A feature which is enabled for
            // the whole crate (SSE2 on x86, `sign-ext` on wasm32) stops the MIR inliner inlining
            // a generic entry point into the function which calls it.
            // See the docs on `cpu_multiversion`.
            Cpu::Generic => quote! {
                #[cfg_attr(target_feature = "sse2", target_feature(enable = "sse2"))]
                #[cfg_attr(target_feature = "sign-ext", target_feature(enable = "sign-ext"))]
            },
        }
    }
}
