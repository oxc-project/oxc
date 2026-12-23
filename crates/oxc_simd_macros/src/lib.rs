//! Proc macros for `oxc_simd`'s CPU feature sets.
//!
//! `oxc_simd` has a type for each CPU feature set which it has SIMD code for
//! (`Avx2`, `Neon` and `Simd128`), and `Generic` for none.
//! Holding one proves that the CPU supports that feature set. See the docs on its `cpu` module.
//!
//! These macros generate the code which compiles a function for each feature set:
//!
//! - [`cpu_multiversion`]: One function, compiled once for each feature set.
//! - [`cpu_version`]: One version of some code, for one feature set.
//!
//! And one for testing that code:
//!
//! - [`test_cpus`]: A test which runs with each feature set the CPU supports.
//!
//! Code chooses between versions with a `match` on `DynCpu::from(cpu)`.
//!
//! The macros are only for `oxc_simd`, and crates which use it.
//! Their output refers to its items by path, e.g. `::oxc_simd::Avx2`.

#![warn(clippy::missing_docs_in_private_items)]

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use syn::{Error, Result};

mod cpu;
mod func;
mod multiversion;
mod test_fn;
mod version;

/// Turns a function into one with a separate entry point for each CPU feature set.
///
/// Used for every function which is compiled for each CPU feature set.
/// Each entry point is compiled with its feature set's target features enabled,
/// so SIMD functions which the function calls can be inlined into it.
///
/// ```ignore
/// use oxc_simd::{Cpu, cpu_multiversion};
///
/// /// Compress tokens.
/// #[cpu_multiversion]
/// #[inline(never)]
/// pub unsafe fn compress(src: &[u8], n: usize, cpu: impl Cpu) -> usize {
///     // ...
/// }
/// ```
///
/// `compress` becomes a function which calls one of 4 entry points, depending on the type of `cpu`.
/// It's `#[inline(always)]`, so when called with a specific type (e.g. `Avx2`),
/// it compiles to a direct call to that entry point.
///
/// The entry points are functions defined inside `compress`:
///
/// - `__avx2`: Takes `cpu: Avx2`. Compiled with AVX2 enabled on x86_64.
/// - `__neon`: Takes `cpu: Neon`. Compiled with Neon enabled on aarch64.
/// - `__simd128`: Takes `cpu: Simd128`. Compiled with SIMD128 enabled on wasm32,
///   if the whole crate has SIMD128 enabled.
/// - `__generic`: Takes `cpu: Generic`.
///
/// All 4 exist on every platform. On a platform which doesn't have a SIMD feature set,
/// that feature set's type is uninhabited, so its entry point can never be called,
/// and the compiler removes it. Its target features only apply on the platform which has them,
/// so there are none there.
///
/// - `Generic` is uninhabited where a SIMD feature set is enabled at compile time
///   (Neon on little-endian aarch64, SIMD128 on wasm32,
///   or AVX2, BMI1, BMI2, LZCNT and POPCNT on x86_64),
///   so the same applies to `__generic` there.
/// - `Neon` is uninhabited on big-endian aarch64, and on aarch64 with Neon disabled at compile
///   time, so the same applies to `__neon` there, except that it keeps Neon's target feature.
/// - `Simd128` is uninhabited on wasm32 with SIMD128 disabled, so the same applies to `__simd128`
///   there, and it doesn't keep SIMD128's target feature.
///   WebAssembly has no runtime feature detection, and a module which contains a SIMD instruction
///   anywhere fails to load on an engine without SIMD support, so `__simd128` only gets SIMD128
///   where the whole crate has it.
///
/// Where the feature set's type is uninhabited, the entry point starts with `unreachable!()`,
/// before it calls `__impl`.
/// Without it, the copies of every function for that feature set (e.g. `__impl::<Neon>`
/// on x86_64) would be part of the call graph, even though they can never run. That changes how
/// rustc's MIR inliner treats other code, which changes the code it compiles to, e.g. in functions
/// which only have a generic version. rustc removes code after `unreachable!()` early enough
/// that this doesn't happen.
///
/// The call to `__impl` stays, so the entry point still uses its parameters. Without the call,
/// clippy would report lints on their types which don't apply, e.g. `ptr_arg` on a `&mut Vec`.
/// `#[allow(unreachable_code)]` silences rustc's warning that the call can't be reached.
/// On the platform which has the feature set, there's no `unreachable!()`, so it does nothing.
/// It can't affect the original code, which is in `__impl`, a separate function.
///
/// `__impl` is still compiled, type-checked and linted on every platform, because it's generic
/// over the CPU type, and rustc checks a generic function's body once, for all types.
/// Only the copy of it for that feature set isn't generated.
///
/// Each entry point calls `__impl`, an `#[inline(always)]` function containing the original
/// function body. So the body is compiled as part of each entry point, and the AVX2 functions
/// it calls can be inlined into the AVX2 entry point. They can't be inlined into a function
/// which doesn't have AVX2 enabled.
///
/// A function defined inside `compress` shadows a parameter with the same name in its body.
/// The names start with `__`, so they don't clash with any real parameter names.
///
/// Methods are supported too, with a `self`, `&self`, `&mut self`, `mut self` or `self: Type`
/// parameter, and so are associated functions which use `Self`. A function nested inside them
/// can't use `self` or `Self`, so their entry points are methods next to them in the same `impl`,
/// rather than functions inside them. Their names include the function's name, e.g. for a method
/// `pipeline`: `__pipeline_impl`, `__pipeline_generic`, `__pipeline_avx2`, `__pipeline_neon`
/// and `__pipeline_simd128`.
/// They're private, so they're only visible in the module which defines the method.
///
/// They aren't methods of a trait defined inside the method, because rustc gives trait methods
/// external linkage. That stops LLVM from inlining helpers into them, and from removing the
/// generic entry point on little-endian aarch64 with Neon, where it can never be called.
///
/// Attributes go on the generated function where they take effect:
///
/// - `#[inline]` and `#[cold]` go on the entry points. They're the functions which get called.
/// - Lint attributes (`#[expect]`, `#[allow]`, etc.) go on `__impl`, where the lints fire.
///   On a method, they wouldn't cover its sibling `__pipeline_impl`.
/// - `#[track_caller]` goes on all of them, so the caller's location passes through.
/// - All other attributes (doc comments, `#[must_use]`, etc.) go on `compress`.
///
/// `#[cfg]` and `#[cfg_attr]` are evaluated by rustc before the macro runs, wherever they are
/// in the list. `#[target_feature]` is an error, because the macro adds it.
///
/// `#[inline(never)]` keeps the entry points as separate functions.
/// Without it, they can be inlined into their callers in builds which enable AVX2 globally.
///
/// An `#[inline(always)]` function is output as it is, after the same checks as any other,
/// except for the check that it isn't used at runtime with `Const` (see below).
/// It's compiled for each CPU feature set as part of its callers' entry points, so it needs
/// none of its own. The macro only marks it as code which is compiled for each feature set.
/// It couldn't have entry points anyway, because `#[inline(always)]` can't be combined with
/// `#[target_feature]`.
///
/// `__generic` also gets a target feature which is enabled for the whole crate:
///
/// - `#[target_feature(enable = "sse2")]` where SSE2 is enabled.
///   That's the case on nearly all x86_64 and x86 targets.
/// - `#[target_feature(enable = "sign-ext")]` where `sign-ext` is enabled.
///   That's the case on all wasm32 targets except `wasm32v1-none`.
///
/// It doesn't change the code `__generic` compiles to, because the feature is enabled anyway.
/// It stops rustc's MIR inliner from inlining `__generic` into `compress`.
///
/// Without it, an `#[inline]` function would act as if it was `#[inline(always)]` in its
/// generic version. `__generic` only contains a call to `__impl`, so it's small enough for
/// the MIR inliner to inline it. `compress` and `__impl` are both `#[inline(always)]`,
/// so the whole body would then be inlined into every caller, which bloats the generic version
/// of the callers.
///
/// The MIR inliner doesn't inline a function with target features which its caller doesn't have,
/// and it ignores features which are enabled for the whole crate. `__avx2`, `__neon` and
/// `__simd128` are protected by their own target features in the same way, on the platforms
/// which have them.
///
/// Only `#[inline]` functions need this. The MIR inliner never inlines `#[inline(never)]`
/// functions, and only inlines functions without an inline attribute if they don't call
/// any other function.
///
/// The only x86_64 targets which don't enable SSE2 are these 2, and Oxc can't or won't run
/// on either:
///
/// - `x86_64-unknown-none`: Bare metal, e.g. operating system kernels.
///   It has no `std`, which Oxc requires.
/// - `x86_64-unknown-uefi`: UEFI firmware programs, which run before an operating system starts.
///   `std` only partly supports it.
///
/// SSE2 can also be disabled with `-C target-feature=-sse2`, but rustc warns that the x86_64 ABI
/// needs it, and that this will become a hard error.
///
/// Most 32-bit x86 targets enable SSE2 too. The exceptions are the `i586` targets, for CPUs from
/// the 1990s, and `i686-unknown-uefi`. 32-bit x86 has no AVX2 version, so there's only one
/// version of the code there.
///
/// Where neither feature is enabled (e.g. `i586` targets, `wasm32v1-none`, or other architectures),
/// `__generic` doesn't get the attribute. The code is still correct, only bigger.
///
/// The last parameter must be `cpu: impl Cpu` or `cpu: impl CpuSimd` (any name instead of `cpu`
/// is fine). The other parameters must be `name: Type` or `mut name: Type` (no other patterns),
/// and can't be called `__impl`, `__avx2`, etc.
/// `mut` only goes on `__impl`'s parameters. The other functions just pass the values on.
///
/// The function can be a `const fn`, `unsafe fn` or `const unsafe fn`,
/// and can have generic parameters of any kind, with bounds or a `where` clause.
///
/// A `const fn` can also be called with `Const`, the CPU type for `const` code. It gets one more
/// entry point, `__const`, which calls `__impl`. Before the `match`, the outer function calls
/// `__const` if the CPU type is `Const`, and returns. That generates no code for any other
/// CPU type. `__const` is `#[inline(never)]`, so the MIR inliner doesn't inline `__impl` into
/// the outer function through it.
///
/// In builds with debug assertions, an `#[inline(always)]` function starts with a check that
/// it isn't compiled for runtime with `Const`. Other functions dispatch on the CPU type,
/// which already fails to compile for `Const`.
///
/// See the docs on `oxc_simd::Const` for what `Const` is, and why it can only be used in
/// `const` code.
///
/// A function which takes `cpu: impl CpuSimd` is only called with `Avx2`, `Neon` or `Simd128`,
/// e.g. by code which has already picked between them and a generic version.
/// It has no `__generic` entry point. It dispatches with `DynCpu::from_simd`, which is guaranteed
/// never to return `DynCpu::Generic`, so the `match`'s arm for `DynCpu::Generic` is
/// `unsafe { ::std::hint::unreachable_unchecked() }`. `from_simd` only takes a `CpuSimd`,
/// so it also checks that the parameter's trait really is `oxc_simd::CpuSimd`, not another trait
/// with that name, e.g. an alias.
///
/// `Const` doesn't implement `CpuSimd`, so for function that take `impl CpuSimd`:
/// - a `const fn` gets no `__const`.
/// - an `#[inline(always)]` function gets no check for `Const`.
///
/// ## Expansion
///
/// The example above expands to:
///
/// ```ignore
/// /// Compress tokens.
/// #[inline(always)]
/// pub unsafe fn compress(src: &[u8], n: usize, cpu: impl Cpu) -> usize {
///     #[allow(clippy::inline_always)]
///     #[inline(always)]
///     unsafe fn __impl(src: &[u8], n: usize, cpu: impl Cpu) -> usize {
///         // ...
///     }
///
///     #[cfg_attr(target_arch = "x86_64", target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt"))]
///     #[allow(unreachable_code)]
///     #[inline(never)]
///     unsafe fn __avx2(src: &[u8], n: usize, cpu: Avx2) -> usize {
///         // `Avx2` is uninhabited on other platforms. See above.
///         #[cfg(not(target_arch = "x86_64"))]
///         unreachable!();
///         __impl(src, n, cpu)
///     }
///
///     #[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
///     #[allow(unreachable_code)]
///     #[inline(never)]
///     unsafe fn __neon(src: &[u8], n: usize, cpu: Neon) -> usize {
///         // `Neon` is uninhabited except on little-endian aarch64 with Neon enabled. See above.
///         #[cfg(not(all(target_arch = "aarch64", target_endian = "little", target_feature = "neon")))]
///         unreachable!();
///         __impl(src, n, cpu)
///     }
///
///     #[cfg_attr(
///         all(target_arch = "wasm32", target_feature = "simd128"),
///         target_feature(enable = "simd128")
///     )]
///     #[allow(unreachable_code)]
///     #[inline(never)]
///     unsafe fn __simd128(src: &[u8], n: usize, cpu: Simd128) -> usize {
///         // `Simd128` is uninhabited except on wasm32 with SIMD128 enabled. See above.
///         #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
///         unreachable!();
///         __impl(src, n, cpu)
///     }
///
///     // Stops the MIR inliner inlining `__generic` into this function. See the docs above.
///     #[cfg_attr(target_feature = "sse2", target_feature(enable = "sse2"))]
///     #[cfg_attr(target_feature = "sign-ext", target_feature(enable = "sign-ext"))]
///     #[allow(unreachable_code)]
///     #[inline(never)]
///     unsafe fn __generic(src: &[u8], n: usize, cpu: Generic) -> usize {
///         // `Generic` is uninhabited where a SIMD feature set is enabled. See above.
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
///         __impl(src, n, cpu)
///     }
///
///     match DynCpu::from(cpu) {
///         // SAFETY: `Avx2` type guarantees the CPU supports the features `__avx2` uses
///         DynCpu::Avx2(cpu) => unsafe { __avx2(src, n, cpu) },
///         // SAFETY: `Neon` type guarantees the CPU supports the features `__neon` uses
///         DynCpu::Neon(cpu) => unsafe { __neon(src, n, cpu) },
///         // SAFETY: `Simd128` type guarantees the CPU supports the features `__simd128` uses
///         DynCpu::Simd128(cpu) => unsafe { __simd128(src, n, cpu) },
///         // SAFETY: `__generic` only has `#[target_feature(enable = "sse2")]` or
///         // `#[target_feature(enable = "sign-ext")]` when that feature is enabled
///         // for the whole crate, so the CPU supports it
///         DynCpu::Generic(cpu) => unsafe { __generic(src, n, cpu) },
///     }
/// }
/// ```
///
/// For a method, the `match` is the whole body of the outer method,
/// and the other functions are methods next to it.
#[proc_macro_attribute]
pub fn cpu_multiversion(args: TokenStream, item: TokenStream) -> TokenStream {
    output(multiversion::expand(args.into(), item.into()))
}

/// Marks a function as the version of some code for one CPU feature set.
///
/// A `match` on `DynCpu::from(cpu)` picks between the versions.
///
/// Applied to a function with one of:
///
/// - `#[cpu_version(Avx2)]`
/// - `#[cpu_version(Neon)]`
/// - `#[cpu_version(Simd128)]`
/// - `#[cpu_version(Generic)]`
///
/// ```ignore
/// use oxc_simd::{Avx2, cpu_version};
///
/// #[cpu_version(Avx2)]
/// #[inline]
/// fn bm_any_avx2(bm: &[u64], _cpu: Avx2) -> bool {
///     // ...
/// }
/// ```
///
/// - `Avx2`:
///   A parameter must prove that the CPU supports AVX2.
///   Any parameter can do that, if its type is `Avx2`, `Vec128<Avx2>` or `Vec256<Avx2>`.
///   A vector can only exist if the CPU supports its feature set.
///   The type must be written with its `<Avx2>`, because the macro only sees the type's name.
///
///   The function is wrapped in another one (see below). Its body goes in `__impl`, which gets
///   `#[cfg_attr(target_arch = "x86_64", target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt"))]`,
///   unless it's `#[inline(always)]`, which can't be combined with `#[target_feature]`.
///   An `#[inline(always)]` function is compiled as part of its callers, with their features.
///
/// - `Neon`:
///   The same, with `Neon`, `Vec128<Neon>` or `Vec256<Neon>`,
///   and `#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]`.
///
/// - `Simd128`:
///   The same, with `Simd128`, `Vec128<Simd128>` or `Vec256<Simd128>`, and this attribute,
///   so it only gets SIMD128 where the whole crate has it (see [`cpu_multiversion`] for why):
///
///   ```ignore
///   #[cfg_attr(
///       all(target_arch = "wasm32", target_feature = "simd128"),
///       target_feature(enable = "simd128")
///   )]
///   ```
///
/// `Avx2`, `Neon` and `Simd128` versions exist on every platform, so they're compiled
/// and type-checked everywhere. Their target features only apply on the platform which has them
/// (for `Simd128`, only with SIMD128 enabled for the whole crate).
/// Elsewhere, the proof parameter's type is uninhabited, so the function can never be called.
///
/// - `Generic`:
///   No parameter can have a CPU type (`Avx2`, `Neon`, `Simd128`, `Generic`, `impl Cpu`
///   or `impl CpuSimd`), or be a `Vec128` or `Vec256`.
///   A generic version only runs where the CPU feature set is `BASELINE`'s,
///   so it uses `BASELINE` where it needs a CPU type. The function is output unchanged.
///
///   It's also the attribute for functions which only have a generic version, like the whole
///   cold path. It checks that nothing passes them a CPU type, which would compile a copy of
///   them for each one.
///
///   A `DynCpu` parameter is allowed. It's one type, so the function is still only compiled once,
///   and it can pass the `DynCpu` on to code which picks an implementation at runtime.
///
/// The parameters must be `name: Type` or `mut name: Type` (no other patterns).
///
/// ## Wrapper
///
/// Calling a function with `#[target_feature]` needs an `unsafe` block, unless the caller
/// has the same features. There's no reason for that when the function has to receive proof that
/// the CPU supports those features. So the function is wrapped in one which is safe to call.
///
/// An `unsafe fn` is wrapped too, and its wrapper is still an `unsafe fn`.
/// An `#[inline(always)]` function is wrapped so that it gets the `unreachable!()` described below.
/// Its `__impl` has no `#[target_feature]`, so the wrapper calls it without an `unsafe` block.
///
/// ```ignore
/// #[cpu_version(Avx2)]
/// #[inline(never)]
/// fn foo<const N: usize>(mut arr: [u64; N], cpu: Avx2) -> bool {
///     // ...
/// }
/// ```
///
/// expands to:
///
/// ```ignore
/// #[inline(always)]
/// fn foo<const N: usize>(arr: [u64; N], cpu: Avx2) -> bool {
///     #[cfg_attr(target_arch = "x86_64", target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt"))]
///     #[inline(never)]
///     fn __impl<const N: usize>(mut arr: [u64; N], cpu: Avx2) -> bool {
///         // ...
///     }
///
///     // `Avx2` is uninhabited except on x86_64. See below.
///     #[cfg(not(target_arch = "x86_64"))]
///     unreachable!();
///
///     #[allow(unreachable_code)]
///     let _: ::oxc_simd::Avx2 = cpu;
///
///     // SAFETY: The check above shows this parameter is a type which guarantees
///     // that the CPU supports the target features which `__impl` has
///     unsafe { __impl::<N>(arr, cpu) }
/// }
/// ```
///
/// Where the proof's type is uninhabited, the wrapper starts with `unreachable!()`, like
/// [`cpu_multiversion`]'s entry points, and for the same reason - otherwise `__impl` is part of
/// the call graph, and changes how rustc's MIR inliner treats the code which calls the wrapper,
/// even though it can never run. Without it, adding a SIMD128 version of a function which many
/// AVX2 functions inline changed their x86_64 code.
///
/// rustc only reports the first unreachable statement after it, so that statement (the `let _`)
/// has `#[allow(unreachable_code)]`. The lint still covers `__impl`, which holds the original body.
///
/// The wrapper's parameters have the macro's span, so rustc doesn't report them as unused after
/// `unreachable!()`. That's why the `unreachable!()` goes in the wrapper, not in `__impl`.
///
/// The `let _` is required for soundness. The macro only sees the type's name, so it can't tell
/// that a parameter's type `Avx2` is really `::oxc_simd::Avx2`. It might be a type alias or
/// a generic parameter with that name. The `let _` fails to compile if so, and generates no code.
///
/// Attributes go where [`cpu_multiversion`] puts them. `__impl` is the entry point here, so it
/// gets `#[inline]`, `#[cold]` and lint attributes. All other attributes go on `foo`, and `mut`
/// only goes on `__impl`'s parameters.
///
/// A nested function can't use `self` or `Self`, so for a method, or an associated function
/// which uses `Self`, `__impl` is a private method next to it, called `__foo_impl`. So it can't
/// be in a trait implementation.
///
/// A nested function can't use the generic parameters of an `impl` either.
/// So a wrapped associated function which doesn't use `Self` can't use them.
#[proc_macro_attribute]
pub fn cpu_version(args: TokenStream, item: TokenStream) -> TokenStream {
    output(version::expand(args.into(), item.into()))
}

/// Turns a function into a test which runs with each CPU feature set this CPU supports.
///
/// The function takes the feature set as one of:
///
/// - `cpu: impl Cpu`
/// - `cpu: DynCpu`
/// - `cpu: Avx2`
/// - `cpu: Neon`
/// - `cpu: Simd128`
///
/// The test passes `cpu` to the code it tests.
///
/// ```ignore
/// use oxc_simd::{Avx2, Cpu, DynCpu, test_cpus};
///
/// /// Check `kw_flush` sets each word's kind.
/// #[test_cpus]
/// fn test_kw_flush(cpu: impl Cpu) {
///     // ...
/// }
///
/// #[test_cpus]
/// fn vec128_movemask(cpu: Avx2) {
///     // ...
/// }
///
/// #[test_cpus]
/// fn test_dynamic(cpu: DynCpu) {
///     // ...
/// }
/// ```
///
/// expands to:
///
/// ```ignore
/// /// Check `kw_flush` sets each word's kind.
/// #[test]
/// fn test_kw_flush() {
///     #[::oxc_simd::cpu_multiversion]
///     fn test_kw_flush(cpu: impl Cpu) {
///         // ...
///     }
///
///     ::oxc_simd::DynCpu::for_each_supported(test_kw_flush);
/// }
///
/// #[test]
/// fn vec128_movemask() {
///     #[::oxc_simd::cpu_version(Avx2)]
///     fn vec128_movemask(cpu: Avx2) {
///         // ...
///     }
///
///     ::oxc_simd::DynCpu::for_each_supported(|cpu| {
///         if let ::oxc_simd::DynCpu::Avx2(cpu) = cpu {
///             vec128_movemask(cpu);
///         }
///     });
/// }
///
/// #[test]
/// fn test_dynamic() {
///     fn test_dynamic(cpu: DynCpu) {
///         // ...
///     }
///
///     ::oxc_simd::DynCpu::for_each_supported(test_dynamic);
/// }
/// ```
///
/// `DynCpu::for_each_supported` calls the inner function with the feature set
/// `DynCpu::detect` returns, then with the generic one, if it's different.
///
/// - On an x86_64 CPU with AVX2, that's AVX2, then generic.
/// - On little-endian aarch64, that's Neon only.
/// - On wasm32 with SIMD128 enabled, that's SIMD128 only.
/// - Elsewhere, that's generic only.
///
/// If the inner function panics, `for_each_supported` prints which feature set it panicked with,
/// so a test failure says which one failed.
///
/// [`cpu_multiversion`] gives the inner function an entry point for each feature set,
/// compiled with that feature set's target features. Given a `DynCpu`, it calls the entry point
/// for that feature set. So the code under test is called with a specific CPU type
/// (e.g. `Avx2`), as it is in the lexer, not with `DynCpu`.
/// And it's compiled the same way: `#[inline(always)]` code is compiled as part of the entry point,
/// with its target features, so e.g. AVX2 intrinsics are inlined into it.
///
/// A test helper which takes `cpu: impl Cpu` should be `#[cpu_multiversion]` too,
/// for the same reason.
///
/// A test which needs a `DynCpu` (e.g. to set a `Lexer`'s feature set) can take `cpu: DynCpu`
/// instead. Then the inner function is the original function, without `#[cpu_multiversion]`.
///
/// A test of code which only one SIMD feature set has (e.g. methods of `Vec128<Avx2>`) can take
/// `cpu: Avx2`, `cpu: Neon` or `cpu: Simd128`. It only runs with that feature set,
/// if this CPU supports it.
/// Otherwise it passes without checking anything. The inner function gets [`cpu_version`],
/// which compiles it with the feature set's target features, for the same reason as above.
///
/// The parameter can have any name, but the macro only recognises the types by name,
/// so they must be written `impl Cpu`, `DynCpu`, `Avx2`, `Neon`, or `Simd128`.
///
/// The test can't return a value. A test can return a `Result`, but ignoring it would let a test
/// which returns an `Err` pass.
///
/// The inner function shadows the test inside its body, so the call refers to it.
/// It has no `#[track_caller]`, so a failure points at the line in the test which failed.
///
/// All attributes (doc comments, `#[ignore]`, lint attributes, etc.) go on the test.
/// Lint attributes cover the inner function too, because it's nested inside the test.
/// The macro adds `#[test]`, so the function mustn't have it already.
#[proc_macro_attribute]
pub fn test_cpus(args: TokenStream, item: TokenStream) -> TokenStream {
    output(test_fn::expand(args.into(), item.into()))
}

/// The macro's output, or the error as a `compile_error!`.
fn output(result: Result<TokenStream2>) -> TokenStream {
    result.unwrap_or_else(Error::into_compile_error).into()
}
