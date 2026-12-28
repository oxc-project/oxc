//! Functions which the output of [`#[cpu_multiversion]`] calls. Not public API.
//!
//! Re-exported as `oxc_simd::__private`, which is hidden from the docs.
//!
//! [`#[cpu_multiversion]`]: macro@crate::cpu_multiversion

use super::Cpu;

/// `true` if `C` is [`Const`].
///
/// [`#[cpu_multiversion]`] uses this in a `const fn`, to call the original function directly
/// when it's called with a `Const`, instead of dispatching with [`DynCpu::from`], which would
/// fail to compile. It's a `const fn`, so it folds to `false` for every other CPU type.
///
/// [`Const`]: super::Const
/// [`DynCpu::from`]: super::DynCpu::from
/// [`#[cpu_multiversion]`]: macro@crate::cpu_multiversion
#[expect(clippy::inline_always, reason = "folds to a constant")]
#[inline(always)]
pub const fn is_const<C: Cpu>(cpu: C) -> bool {
    let _ = cpu;
    C::IS_CONST
}

/// Fails to compile if it's compiled for [`Const`], which only happens when a function which
/// calls it is compiled for runtime with [`Const`].
///
/// [`#[cpu_multiversion]`] puts a call to this at the start of each `#[inline(always)]` function,
/// in a branch which never runs, in builds with debug assertions:
///
/// ```ignore
/// #[cfg(debug_assertions)]
/// if ::oxc_simd::__private::is_const(cpu) && ::oxc_simd::__private::opaque_false() {
///     ::oxc_simd::__private::forbid_const_at_runtime(cpu);
/// }
/// ```
///
/// Other `#[cpu_multiversion]` functions don't need it. They dispatch on the CPU type with
/// [`DynCpu::from`], which already fails to compile for [`Const`].
///
/// - `const` code only evaluates code which runs, so it never evaluates the `const` block here.
///   It would, if `const` code called this function.
/// - Code compiled for runtime compiles every function it calls in a branch which is still
///   there after rustc's MIR optimizations, even if the branch never runs. Neither rustc nor
///   LLVM can see that [`opaque_false`] returns `false`, so the branch is still there.
/// - For every type except [`Const`], [`is_const`] is `false` once the function is compiled for
///   that type, so the branch isn't compiled, and doesn't call [`opaque_false`] at runtime.
///
/// The check is only there with debug assertions. Even though the branch is never compiled for
/// a real CPU type, it's in the generic MIR of every function which calls the `#[inline(always)]`
/// function, and that changes what rustc's MIR inliner inlines into it. That changes the code
/// generated for many functions slightly. A debug build, e.g. for tests, still catches any use
/// of [`Const`] at runtime.
///
/// It's `#[inline(never)]`, so it's always a separate function. Then the compiler error says
/// "while instantiating `fn forbid_const_at_runtime::<Const>`", pointing at the function
/// which was compiled for runtime with [`Const`].
///
/// [`Const`]: super::Const
/// [`DynCpu::from`]: super::DynCpu::from
/// [`#[cpu_multiversion]`]: macro@crate::cpu_multiversion
#[inline(never)]
pub const fn forbid_const_at_runtime<C: Cpu>(cpu: C) {
    let _ = cpu;
    const {
        assert!(
            !C::IS_CONST,
            "`Const` can only be used in `const` code. The function which calls this was \
            compiled for runtime with `Const` (see the note below). Find what calls it \
            with `Const` at runtime, directly, or through a `const fn`."
        );
    }
}

/// Always `false`. For [`forbid_const_at_runtime`].
///
/// rustc can't see that it's `false`, because it's `#[inline(never)]`, so it doesn't remove
/// the branch which calls [`forbid_const_at_runtime`]. It's never called at runtime.
/// See [`forbid_const_at_runtime`].
#[inline(never)]
pub const fn opaque_false() -> bool {
    false
}
