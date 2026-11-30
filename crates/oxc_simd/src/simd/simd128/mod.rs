//! Extension of SIMD vector types for SIMD128 (WebAssembly).
//!
//! [`Vec128<Simd128>`] wraps a [`v128`], and [`Vec256<Simd128>`] wraps a pair of [`v128`]s.
//! WebAssembly SIMD registers are 128 bits, so a [`Vec256<Simd128>`] is a pair of SIMD registers.
//!
//! The methods which every CPU type has are in `simd`'s [`vec128`] and [`vec256`] modules.
//! This module implements [`CpuSimd`] and [`CpuSimdPrivate`] for [`Simd128`].
//!
//! [`vec128`]: super::vec128
//! [`vec256`]: super::vec256
//! [`Simd128`]: crate::cpu::Simd128
//! [`Vec128<Simd128>`]: super::Vec128
//! [`Vec256<Simd128>`]: super::Vec256
//! [`v128`]: https://doc.rust-lang.org/std/arch/wasm32/struct.v128.html

// These methods must be inlined to get the `target_feature`s of the functions calling them,
// otherwise the intrinsics also can't be inlined into them - 2 function calls for each method
#![expect(clippy::inline_always)]

#[cfg(target_arch = "wasm32")]
use std::arch::wasm32::v128;

use crate::cpu::Simd128;

use super::{CpuSimd, CpuSimdPrivate, Vec256Inner};

#[cfg_attr(target_arch = "wasm32", expect(unused_imports))]
use super::{VecData128, macros::unused};

#[cfg(test)]
mod tests;

impl CpuSimd for Simd128 {}

/// A [`Vec256<Simd128>`] stores a pair of [`v128`]s.
///
/// [`v128`] only exists on wasm32. On other platforms, [`Vec256<Simd128>`] stores a pair
/// of [`VecData128`]s instead, which is the same size and alignment (32 bytes, aligned on 16).
/// So [`Vec256<Simd128>`] has the same layout on every platform.
///
/// On wasm32, [`Vec256Inner`] is a pair of [`v128`]s too, so the conversions are no-ops.
/// On other platforms, a [`Vec256<Simd128>`] can never be created, so the conversion methods
/// are unreachable.
///
/// [`Vec256<Simd128>`]: super::Vec256
/// [`v128`]: https://doc.rust-lang.org/std/arch/wasm32/struct.v128.html
impl CpuSimdPrivate for Simd128 {
    type Vec256Storage = cfg_select! {
        target_arch = "wasm32" => [v128; 2],
        _ => [VecData128; 2],
    };

    #[inline(always)]
    fn vec256_storage(inner: Vec256Inner) -> Self::Vec256Storage {
        cfg_select! {
            target_arch = "wasm32" => inner,
            _ => unused!(inner),
        }
    }

    #[inline(always)]
    fn vec256_inner(storage: Self::Vec256Storage) -> Vec256Inner {
        cfg_select! {
            target_arch = "wasm32" => storage,
            _ => unused!(storage),
        }
    }
}
