//! `#[cpu_multiversion]`: a function with a separate entry point for each CPU feature set.
//!
//! See the docs on [`cpu_multiversion`] for what the output looks like.
//! The examples in this file are the output for this function:
//!
//! ```ignore
//! /// Do some stuff.
//! #[cpu_multiversion]
//! #[inline(never)]
//! unsafe fn foo<'a, const N: usize, T>(mut arr: &'a [T; N], cpu: impl Cpu) -> bool {
//!     // ...
//! }
//! ```
//!
//! [`cpu_multiversion`]: crate::cpu_multiversion

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Error, Result};

use crate::{
    cpu::Cpu,
    func::{Func, Macro, Param, get_impl_cpu},
};

/// The function, with its `cpu: impl Cpu` or `cpu: impl CpuSimd` parameter split off.
/// Each generated function declares that parameter with a different type.
struct Multiversion<'a> {
    /// The function, without its CPU parameter.
    func: &'a Func,
    /// The last parameter, `cpu: impl Cpu` or `cpu: impl CpuSimd`. Removed from `func.params`.
    cpu_param: &'a Param,
    /// `true` if the CPU parameter is `cpu: impl CpuSimd`.
    ///
    /// Then the function is only called with `Avx2`, `Neon` or `Simd128`.
    /// It has no generic version, and can't be called with `Const`, which isn't a `CpuSimd`.
    is_simd_only: bool,
}

/// The expansion of `#[cpu_multiversion]` on a function.
///
/// `args` is the attribute's arguments, which must be empty. `item` is the function.
pub fn expand(args: TokenStream, item: TokenStream) -> Result<TokenStream> {
    if !args.is_empty() {
        return Err(Error::new_spanned(args, "`cpu_multiversion` takes no arguments"));
    }

    let mut func = Func::parse(item, Macro::Multiversion)?;

    let mut is_simd_only = false;
    let cpu_param = func
        .params
        .pop_if(|param| {
            if let Some(is_cpu_simd) = get_impl_cpu(&param.ty) {
                is_simd_only = is_cpu_simd;
                true
            } else {
                false
            }
        })
        .ok_or_else(|| {
            Error::new_spanned(
                &func.name,
                "the last parameter must be `cpu: impl Cpu` or `cpu: impl CpuSimd`",
            )
        })?;

    let versions = Multiversion { func: &func, cpu_param: &cpu_param, is_simd_only };

    Ok(if func.is_inline_always() {
        versions.with_runtime_check()
    } else if func.is_method {
        versions.expand_method()
    } else {
        versions.expand_fn()
    })
}

impl Multiversion<'_> {
    /// A function. Its entry points are functions inside it.
    ///
    /// ```ignore
    /// /// Do some stuff.
    /// #[inline(always)]
    /// unsafe fn foo<'a, const N: usize, T>(arr: &'a [T; N], cpu: impl Cpu) -> bool {
    ///     #[allow(clippy::inline_always)]
    ///     #[inline(always)]
    ///     unsafe fn __impl<'a, const N: usize, T>(mut arr: &'a [T; N], cpu: impl Cpu) -> bool {
    ///         // ... original function body ...
    ///     }
    ///
    ///     #[cfg_attr(target_arch = "x86_64", target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt"))]
    ///     #[allow(unreachable_code)]
    ///     #[inline(never)]
    ///     unsafe fn __avx2<'a, const N: usize, T>(arr: &'a [T; N], cpu: ::oxc_simd::Avx2) -> bool {
    ///         #[cfg(not(target_arch = "x86_64"))]
    ///         unreachable!();
    ///         __impl::<N, T>(arr, cpu)
    ///     }
    ///
    ///     #[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
    ///     #[allow(unreachable_code)]
    ///     #[inline(never)]
    ///     unsafe fn __neon<'a, const N: usize, T>(arr: &'a [T; N], cpu: ::oxc_simd::Neon) -> bool {
    ///         #[cfg(not(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon")))]
    ///         unreachable!();
    ///         __impl::<N, T>(arr, cpu)
    ///     }
    ///
    ///     #[cfg_attr(
    ///         all(target_arch = "wasm32", target_feature = "simd128"),
    ///         target_feature(enable = "simd128")
    ///     )]
    ///     #[allow(unreachable_code)]
    ///     #[inline(never)]
    ///     unsafe fn __simd128<'a, const N: usize, T>(arr: &'a [T; N], cpu: ::oxc_simd::Simd128) -> bool {
    ///         #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
    ///         unreachable!();
    ///         __impl::<N, T>(arr, cpu)
    ///     }
    ///
    ///     #[cfg_attr(target_feature = "sse2", target_feature(enable = "sse2"))]
    ///     #[cfg_attr(target_feature = "sign-ext", target_feature(enable = "sign-ext"))]
    ///     #[allow(unreachable_code)]
    ///     #[inline(never)]
    ///     unsafe fn __generic<'a, const N: usize, T>(arr: &'a [T; N], cpu: ::oxc_simd::Generic) -> bool {
    ///         #[cfg(any(
    ///             all(
    ///                 target_arch = "x86_64",
    ///                 target_feature = "avx2", target_feature = "bmi1", target_feature = "bmi2",
    ///                 target_feature = "lzcnt", target_feature = "popcnt"
    ///             ),
    ///             all(target_arch = "aarch64", target_endian = "little", target_feature = "neon"),
    ///             all(target_arch = "wasm32", target_feature = "simd128")
    ///         ))]
    ///         unreachable!();
    ///         __impl::<N, T>(arr, cpu)
    ///     }
    ///
    ///     match ::oxc_simd::DynCpu::from(cpu) {
    ///         ::oxc_simd::DynCpu::Avx2(cpu) => unsafe { __avx2::<N, T>(arr, cpu) },
    ///         ::oxc_simd::DynCpu::Neon(cpu) => unsafe { __neon::<N, T>(arr, cpu) },
    ///         ::oxc_simd::DynCpu::Simd128(cpu) => unsafe { __simd128::<N, T>(arr, cpu) },
    ///         ::oxc_simd::DynCpu::Generic(cpu) => unsafe { __generic::<N, T>(arr, cpu) },
    ///     }
    /// }
    /// ```
    fn expand_fn(&self) -> TokenStream {
        let outer_attrs = &*self.func.attrs.outer;
        let signature = self.signature();
        let impl_fn = self.impl_fn();
        let entry_points = self.entry_points();
        let (const_entry_point, const_early_return) = self.const_entry_point_and_early_return();
        let cpu_match = self.cpu_match();

        quote! {
            #(#outer_attrs)*
            #[inline(always)]
            #signature {
                #impl_fn
                #entry_points
                #const_entry_point
                #const_early_return
                #cpu_match
            }
        }
    }

    /// A method, or an associated function which uses `Self`.
    /// A nested function can't use `self` or `Self`, so its entry points are methods next to it.
    ///
    /// For the example function with a `&self` parameter:
    ///
    /// ```ignore
    /// /// Do some stuff.
    /// #[inline(always)]
    /// unsafe fn foo<'a, const N: usize, T>(&self, arr: &'a [T; N], cpu: impl Cpu) -> bool {
    ///     match ::oxc_simd::DynCpu::from(cpu) {
    ///         ::oxc_simd::DynCpu::Avx2(cpu) => unsafe { Self::__foo_avx2::<N, T>(self, arr, cpu) },
    ///         ::oxc_simd::DynCpu::Neon(cpu) => unsafe { Self::__foo_neon::<N, T>(self, arr, cpu) },
    ///         ::oxc_simd::DynCpu::Simd128(cpu) => unsafe {
    ///             Self::__foo_simd128::<N, T>(self, arr, cpu)
    ///         },
    ///         ::oxc_simd::DynCpu::Generic(cpu) => unsafe {
    ///             Self::__foo_generic::<N, T>(self, arr, cpu)
    ///         },
    ///     }
    /// }
    ///
    /// #[allow(clippy::inline_always)]
    /// #[inline(always)]
    /// unsafe fn __foo_impl<'a, const N: usize, T>(&self, mut arr: &'a [T; N], cpu: impl Cpu) -> bool {
    ///     // ... original function body ...
    /// }
    ///
    /// #[cfg_attr(target_arch = "x86_64", target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt"))]
    /// #[allow(unreachable_code)]
    /// #[inline(never)]
    /// unsafe fn __foo_avx2<'a, const N: usize, T>(&self, arr: &'a [T; N], cpu: ::oxc_simd::Avx2) -> bool {
    ///     #[cfg(not(target_arch = "x86_64"))]
    ///     unreachable!();
    ///     Self::__foo_impl::<N, T>(self, arr, cpu)
    /// }
    ///
    /// #[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
    /// #[allow(unreachable_code)]
    /// #[inline(never)]
    /// unsafe fn __foo_neon<'a, const N: usize, T>(&self, arr: &'a [T; N], cpu: ::oxc_simd::Neon) -> bool {
    ///     #[cfg(not(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon")))]
    ///     unreachable!();
    ///     Self::__foo_impl::<N, T>(self, arr, cpu)
    /// }
    ///
    /// #[cfg_attr(
    ///     all(target_arch = "wasm32", target_feature = "simd128"),
    ///     target_feature(enable = "simd128")
    /// )]
    /// #[allow(unreachable_code)]
    /// #[inline(never)]
    /// unsafe fn __foo_simd128<'a, const N: usize, T>(&self, arr: &'a [T; N], cpu: ::oxc_simd::Simd128) -> bool {
    ///     #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
    ///     unreachable!();
    ///     Self::__foo_impl::<N, T>(self, arr, cpu)
    /// }
    ///
    /// #[cfg_attr(target_feature = "sse2", target_feature(enable = "sse2"))]
    /// #[cfg_attr(target_feature = "sign-ext", target_feature(enable = "sign-ext"))]
    /// #[allow(unreachable_code)]
    /// #[inline(never)]
    /// unsafe fn __foo_generic<'a, const N: usize, T>(&self, arr: &'a [T; N], cpu: ::oxc_simd::Generic) -> bool {
    ///     #[cfg(any(
    ///         all(
    ///             target_arch = "x86_64",
    ///             target_feature = "avx2", target_feature = "bmi1", target_feature = "bmi2",
    ///             target_feature = "lzcnt", target_feature = "popcnt"
    ///         ),
    ///         all(target_arch = "aarch64", target_endian = "little", target_feature = "neon"),
    ///         all(target_arch = "wasm32", target_feature = "simd128")
    ///     ))]
    ///     unreachable!();
    ///     Self::__foo_impl::<N, T>(self, arr, cpu)
    /// }
    /// ```
    fn expand_method(&self) -> TokenStream {
        let outer_attrs = &*self.func.attrs.outer;
        let signature = self.signature();
        let (const_entry_point, const_early_return) = self.const_entry_point_and_early_return();
        let cpu_match = self.cpu_match();
        let impl_fn = self.impl_fn();
        let entry_points = self.entry_points();

        quote! {
            #(#outer_attrs)*
            #[inline(always)]
            #signature {
                #const_early_return
                #cpu_match
            }
            #impl_fn
            #entry_points
            #const_entry_point
        }
    }

    /// An `#[inline(always)]` function - the original function, with a check at the start of its
    /// body that it isn't compiled for runtime with `Const`. It's compiled as part of its callers'
    /// entry points, so it needs no entry points of its own.
    ///
    /// Only `#[inline(always)]` functions need the check, and it's only there with debug
    /// assertions. See `oxc_simd::__private::forbid_const_at_runtime` for why, and how it works.
    ///
    /// A function which takes `cpu: impl CpuSimd` can't be called with `Const`,
    /// so it's output unchanged.
    ///
    /// For the example function, if it was `#[inline(always)]`:
    ///
    /// ```ignore
    /// /// Do some stuff.
    /// #[inline(always)]
    /// unsafe fn foo<'a, const N: usize, T>(mut arr: &'a [T; N], cpu: impl Cpu) -> bool {
    ///     #[cfg(debug_assertions)]
    ///     if ::oxc_simd::__private::is_const(cpu) && ::oxc_simd::__private::opaque_false() {
    ///         ::oxc_simd::__private::forbid_const_at_runtime(cpu);
    ///     }
    ///     // ... original function body ...
    /// }
    /// ```
    fn with_runtime_check(&self) -> TokenStream {
        if self.is_simd_only {
            return self.func.original.clone();
        }

        let cpu_name = self.cpu_param.arg();
        let check = quote! {
            #[cfg(debug_assertions)]
            if ::oxc_simd::__private::is_const(#cpu_name)
                && ::oxc_simd::__private::opaque_false()
            {
                ::oxc_simd::__private::forbid_const_at_runtime(#cpu_name);
            }
        };
        self.func.with_body_prefix(Some(&check))
    }

    /// The outer function's signature. It replaces the original function,
    /// and calls the entry point for the CPU's feature set.
    ///
    /// ```ignore
    /// unsafe fn foo<'a, const N: usize, T>(arr: &'a [T; N], cpu: impl Cpu) -> bool
    /// ```
    fn signature(&self) -> TokenStream {
        let Func { vis, constness, unsafety, name, generics, return_type, .. } = self.func;
        let params = self.func.params();
        let cpu_name = self.cpu_param.arg();
        let cpu_ty = &self.cpu_param.ty;
        let where_clause = &generics.where_clause;

        quote! {
            #vis #constness #unsafety fn #name #generics (#params #cpu_name: #cpu_ty) #return_type
            #where_clause
        }
    }

    /// `__impl`: the original function, which is compiled as part of each entry point.
    /// Lint attributes go on it, as that's where the lints fire.
    ///
    /// It starts with the user's own `unsafe` and `fn`, so rustc and clippy treat it as the user's
    /// code. See [`Func`]. The macro adds its `#[inline(always)]`, so it allows the lint for that.
    ///
    /// ```ignore
    /// #[allow(clippy::inline_always)]
    /// #[inline(always)]
    /// unsafe fn __impl<'a, const N: usize, T>(mut arr: &'a [T; N], cpu: impl Cpu) -> bool {
    ///     // ... original function body ...
    /// }
    /// ```
    fn impl_fn(&self) -> TokenStream {
        let impl_attrs = &*self.func.attrs.impl_fn;
        let Func { fn_keywords, generics, return_type, body, .. } = self.func;
        let name = self.func.generated_name("impl");
        let params = self.func.params_with_mut();
        let Param { name: cpu_name, ty: cpu_ty, .. } = self.cpu_param;
        let where_clause = &generics.where_clause;

        quote! {
            #(#impl_attrs)*
            #[allow(clippy::inline_always)]
            #[inline(always)]
            #fn_keywords #name #generics (#params #cpu_name: #cpu_ty) #return_type
            #where_clause
            #body
        }
    }

    /// The entry points for all the feature sets: `__avx2`, `__neon`, `__simd128` and `__generic`.
    ///
    /// They all exist on every platform. `__avx2` only has AVX2's target features on x86_64,
    /// `__neon` only has Neon's on aarch64, and `__simd128` only has SIMD128's on wasm32 with
    /// SIMD128 enabled. See [`entry_point`] for what they do elsewhere.
    ///
    /// A function which takes `cpu: impl CpuSimd` has no `__generic`.
    /// `Generic` does not implement `CpuSimd`.
    ///
    /// [`entry_point`]: Self::entry_point
    fn entry_points(&self) -> TokenStream {
        Cpu::ALL
            .into_iter()
            .filter(|&cpu| !(self.is_simd_only && cpu == Cpu::Generic))
            .map(|cpu| self.entry_point(cpu))
            .collect()
    }

    /// An entry point: calls `__impl`, compiled with one feature set's target features.
    /// `#[inline]` and `#[cold]` go on it, as it's the function which gets called.
    ///
    /// On platforms where the feature set's type is uninhabited, it starts with `unreachable!()`,
    /// before calling `__impl`. It can never be called there. See the docs on `cpu_multiversion`
    /// for why. That's:
    ///
    /// - `__avx2` on platforms other than x86_64
    /// - `__neon` on platforms other than aarch64
    /// - `__neon` on big-endian aarch64
    /// - `__neon` on aarch64 with Neon disabled at compile time
    /// - `__simd128` on platforms other than wasm32, and on wasm32 without SIMD128
    /// - `__generic` where a SIMD feature set is enabled at compile time
    ///   (Neon on little-endian aarch64, SIMD128 on wasm32,
    ///   or AVX2, BMI1, BMI2, LZCNT and POPCNT on x86_64)
    ///
    /// ```ignore
    /// #[cfg_attr(target_arch = "x86_64", target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt"))]
    /// #[allow(unreachable_code)]
    /// #[inline(never)]
    /// unsafe fn __avx2<'a, const N: usize, T>(arr: &'a [T; N], cpu: ::oxc_simd::Avx2) -> bool {
    ///     #[cfg(not(target_arch = "x86_64"))]
    ///     unreachable!();
    ///     __impl::<N, T>(arr, cpu)
    /// }
    /// ```
    fn entry_point(&self, cpu: Cpu) -> TokenStream {
        let entry_attrs = &*self.func.attrs.entry_points;
        let Func { constness, unsafety, generics, return_type, .. } = self.func;
        let target_feature_attr = cpu.target_feature_attr();
        let name = self.func.generated_name(cpu.lower_name());
        let params = self.func.params();
        let cpu_name = self.cpu_param.arg();
        let cpu_ty = cpu.ty();
        let where_clause = &generics.where_clause;
        let uninhabited_cfg = cpu.uninhabited_cfg();
        let call = self.call("impl");

        quote! {
            #target_feature_attr
            #[allow(unreachable_code)]
            #(#entry_attrs)*
            #constness #unsafety fn #name #generics (#params #cpu_name: #cpu_ty) #return_type
            #where_clause
            {
                #[cfg(#uninhabited_cfg)]
                unreachable!();
                #call
            }
        }
    }

    /// `match` which calls the entry point for the CPU's feature set.
    ///
    /// `DynCpu` has a variant for each feature set on every platform, so the `match` has an arm
    /// for each. On a platform which doesn't have a SIMD feature set, that feature set's type
    /// is uninhabited, so its arm can never run.
    ///
    /// For a function which takes `cpu: impl CpuSimd`, it's a `match` on `DynCpu::from_simd(cpu)`.
    /// That's guaranteed never to return `DynCpu::Generic`, so the `Generic` arm is
    /// `unsafe { ::std::hint::unreachable_unchecked() }`. There's no `__generic` to call.
    /// `from_simd`'s `CpuSimd` bound also checks that the parameter really is
    /// `oxc_simd::CpuSimd`. The macro only sees the trait's name, which could be an alias
    /// for another trait.
    ///
    /// ```ignore
    /// match ::oxc_simd::DynCpu::from(cpu) {
    ///     ::oxc_simd::DynCpu::Avx2(cpu) => unsafe { __avx2::<N, T>(arr, cpu) },
    ///     ::oxc_simd::DynCpu::Neon(cpu) => unsafe { __neon::<N, T>(arr, cpu) },
    ///     ::oxc_simd::DynCpu::Simd128(cpu) => unsafe { __simd128::<N, T>(arr, cpu) },
    ///     ::oxc_simd::DynCpu::Generic(cpu) => unsafe { __generic::<N, T>(arr, cpu) },
    /// }
    /// ```
    fn cpu_match(&self) -> TokenStream {
        let from = if self.is_simd_only { quote!(from_simd) } else { quote!(from) };
        let cpu_name = self.cpu_param.arg();

        let arms = Cpu::ALL.into_iter().map(|cpu| {
            let variant = cpu.variant();

            if self.is_simd_only && cpu == Cpu::Generic {
                return quote! {
                    // SAFETY: `DynCpu::from_simd` never returns `DynCpu::Generic`. See its docs.
                    #variant(_) => unsafe { ::std::hint::unreachable_unchecked() },
                };
            }

            let call = self.call(cpu.lower_name());

            // SAFETY: `Avx2`, `Neon` and `Simd128` types guarantee the CPU supports the features
            // their entry points use. `__generic` only has `#[target_feature(enable = "sse2")]`
            // or `#[target_feature(enable = "sign-ext")]` when that feature is enabled
            // for the whole crate, so the CPU supports it.
            quote! {
                #variant(#cpu_name) => unsafe { #call },
            }
        });

        quote! {
            match ::oxc_simd::DynCpu::#from(#cpu_name) {
                #(#arms)*
            }
        }
    }

    /// For a `const fn` only - the entry point for `Const`, and the early return which calls it.
    ///
    /// Both `None` for any other function, and for one which takes `cpu: impl CpuSimd`,
    /// which can't be called with `Const`.
    ///
    /// `Const` isn't a CPU feature set, so it can't go through `DynCpu`. See `oxc_simd::Const`.
    ///
    /// The entry point `__const` calls `__impl`. `#[inline(never)]` stops the MIR inliner
    /// inlining `__impl` into the outer function through `__const`. That would make the outer
    /// function much bigger in its generic form, and change how the MIR inliner treats the code
    /// which calls it.
    ///
    /// It gets the same attributes as the other entry points (see [`Attrs`]),
    /// so e.g. with `#[track_caller]`, the caller's location passes through it to `__impl`.
    /// Exception is `#[inline]`, which would clash with `#[inline(never)]`.
    ///
    /// [`Attrs`]: crate::func::Attrs
    ///
    /// `__const` takes the outer function's CPU type, not `Const`, though it's only called with
    /// `Const`. If it took `Const`, every instance of the outer function would call `__impl` for
    /// `Const`, in the branch below, which never runs. A debug build compiles that branch for every
    /// CPU type, because it doesn't inline `is_const`. So `__impl` would be compiled for runtime
    /// with `Const`, and so would every `#[cpu_multiversion]` function which it calls with `Const`.
    /// They'd all fail to compile - an `#[inline(always)]` one because of [its check],
    /// and any other because it dispatches on the CPU type.
    ///
    /// ```ignore
    /// #[inline(never)]
    /// const unsafe fn __const<'a, const N: usize, T>(arr: &'a [T; N], cpu: impl Cpu) -> bool {
    ///     __impl::<N, T>(arr, cpu)
    /// }
    /// ```
    ///
    /// The early return goes at the start of the outer function, before the `match`.
    /// `is_const` folds to `false` for every other CPU type, so it generates no code for them.
    /// For a `Const`, the `match` is never reached. But it still has to compile, which it only does
    /// successfully in `const` code. See `Const`'s docs.
    ///
    /// ```ignore
    /// if ::oxc_simd::__private::is_const(cpu) {
    ///     return unsafe { __const::<N, T>(arr, cpu) };
    /// }
    /// ```
    ///
    /// [its check]: Self::with_runtime_check
    fn const_entry_point_and_early_return(&self) -> (Option<TokenStream>, Option<TokenStream>) {
        if self.func.constness.is_none() || self.is_simd_only {
            return (None, None);
        }

        let Func { constness, unsafety, generics, return_type, .. } = self.func;

        let name = self.func.generated_name("const");
        let params = self.func.params();
        let cpu_name = self.cpu_param.arg();
        let cpu_ty = &self.cpu_param.ty;
        let where_clause = &generics.where_clause;
        let impl_call = self.call("impl");
        let entry_attrs =
            self.func.attrs.entry_points.iter().filter(|attr| !attr.path().is_ident("inline"));
        let entry_point = quote! {
            #(#entry_attrs)*
            #[inline(never)]
            #constness #unsafety fn #name #generics (#params #cpu_name: #cpu_ty) #return_type
            #where_clause
            {
                #impl_call
            }
        };

        let mut const_call = self.call("const");
        if unsafety.is_some() {
            const_call = quote! {
                // SAFETY: `__const` has no target features. It's only unsafe if the original
                // function is, and then this function is too, so its caller upholds the contract.
                unsafe { #const_call }
            };
        }
        let early_return = quote! {
            if ::oxc_simd::__private::is_const(#cpu_name) {
                return #const_call;
            }
        };

        (Some(entry_point), Some(early_return))
    }

    /// A call to `__impl` or an entry point, which passes the parameters on.
    /// For a method, it's `Self::__foo_impl::<N, T>(self, arr, cpu)`.
    ///
    /// ```ignore
    /// __impl::<N, T>(arr, cpu)
    /// ```
    fn call(&self, suffix: &str) -> TokenStream {
        let path = self.func.generated_path(suffix);
        let turbofish = self.func.turbofish();
        let args = self.func.args();
        let cpu_name = self.cpu_param.arg();

        quote! {
            #path #turbofish (#args #cpu_name)
        }
    }
}
