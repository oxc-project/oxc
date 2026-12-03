//! Extension of SIMD vector types for SIMD128 (WebAssembly).
//!
//! [`Vec128<Simd128>`] wraps a [`v128`], and [`Vec256<Simd128>`] wraps a pair of [`v128`]s.
//! WebAssembly SIMD registers are 128 bits, so a [`Vec256<Simd128>`] is a pair of SIMD registers.
//!
//! The methods which every CPU type has are in `simd`'s [`vec128`] and [`vec256`] modules.
//! This module implements [`CpuSimd`] and [`CpuSimdPrivate`] for [`Simd128`],
//! and implements the vector methods which are exclusive to SIMD128.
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
use std::arch::wasm32::*;

use crate::cpu::Simd128;

use super::{
    CpuSimd, CpuSimdPrivate, Vec128, Vec256, Vec256Inner,
    macros::{cpu_select, unused},
    operand::Operand128,
};

#[cfg_attr(target_arch = "wasm32", expect(unused_imports))]
use super::VecData128;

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

/// [`Vec128`] methods which are specific to SIMD128.
impl Vec128<Simd128> {
    /// Gather the top bit of each byte of this [`Vec128`] into a 16-bit mask.
    ///
    /// Bit N of the result is the top bit of byte N. Bits 16-31 of the result are zero.
    #[inline(always)]
    pub fn movemask(self) -> u32 {
        cpu_select!(self.cpu(), {
            Simd128 => {
                u32::from(u8x16_bitmask(self.inner()))
            }
            _ => unused!(self)
        })
    }

    /// Shift each of the 16 bytes of this [`Vec128`] left by `BITS` bits.
    ///
    /// `BITS` must be between 1 and 7 (inclusive).
    #[inline(always)]
    pub fn shl_u8<const BITS: i32>(self) -> Self {
        // SIMD128 allows any count, but takes it modulo 8, so 8 or more gives the wrong result.
        // 0 is pointless (no-op). So only allow 1 to 7.
        const { assert!(BITS >= 1 && BITS <= 7, "`BITS` must be 1 to 7") };

        cpu_select!(self.cpu(), {
            Simd128 => {
                Self::new(u8x16_shl(self.inner(), BITS.cast_unsigned()), self.cpu())
            }
            _ => unused!(self)
        })
    }

    /// Shift each of the 16 bytes of this [`Vec128`] right by `BITS` bits.
    ///
    /// `BITS` must be between 1 and 7 (inclusive).
    #[inline(always)]
    pub fn shr_u8<const BITS: i32>(self) -> Self {
        // SIMD128 allows any count, but takes it modulo 8, so 8 or more gives the wrong result.
        // 0 is pointless (no-op). So only allow 1 to 7.
        const { assert!(BITS >= 1 && BITS <= 7, "`BITS` must be 1 to 7") };

        cpu_select!(self.cpu(), {
            Simd128 => {
                Self::new(u8x16_shr(self.inner(), BITS.cast_unsigned()), self.cpu())
            }
            _ => unused!(self)
        })
    }

    /// Check every byte of this [`Vec128`] against either another [`Vec128`] or a `u8`.
    ///
    /// Each byte of the result is `0xFF` if the bytes share any set bits, otherwise `0x00`.
    #[inline(always)]
    pub fn test_u8(self, other: impl Operand128<u8, Simd128>) -> Self {
        cpu_select!(self.cpu(), {
            Simd128 => {
                let other = other.into_vec128(self.cpu());
                let shared = v128_and(self.inner(), other.inner());
                Self::new(u8x16_ne(shared, u8x16_splat(0)), self.cpu())
            }
            _ => unused!(self, other)
        })
    }

    /// Compare every byte of this [`Vec128`] to `other`, as unsigned integers.
    /// `other` is either a `u8`, or another [`Vec128`] to compare byte by byte.
    ///
    /// Each byte of the result is `0xFF` if the byte in `self` is greater, otherwise `0x00`.
    #[inline(always)]
    pub fn gt_u8(self, other: impl Operand128<u8, Simd128>) -> Self {
        cpu_select!(self.cpu(), {
            Simd128 => {
                let other = other.into_vec128(self.cpu());
                Self::new(u8x16_gt(self.inner(), other.inner()), self.cpu())
            }
            _ => unused!(self, other)
        })
    }

    /// Compare every byte of this [`Vec128`] to `other`, as unsigned integers.
    /// `other` is either a `u8`, or another [`Vec128`] to compare byte by byte.
    ///
    /// Each byte of the result is `0xFF` if the byte in `self` is less, otherwise `0x00`.
    #[inline(always)]
    pub fn lt_u8(self, other: impl Operand128<u8, Simd128>) -> Self {
        other.into_vec128(self.cpu()).gt_u8(self)
    }
}

/// [`Vec256`] methods which are specific to SIMD128.
impl Vec256<Simd128> {
    /// Gather the top bit of each byte of this [`Vec256`] into a 32-bit mask.
    ///
    /// Bit N of the result is the top bit of byte N.
    #[inline(always)]
    pub fn movemask(self) -> u32 {
        let (low, high) = self.into_halves();
        low.movemask() | (high.movemask() << 16)
    }

    /// Rearrange the bytes of this [`Vec256`] into a [`Vec128`].
    ///
    /// For each byte `i`:
    ///
    /// - If `control[i]` is 32 or more, `result[i]` is 0.
    /// - Otherwise, `result[i]` is `self[control[i]]`.
    ///
    /// Often used as a 32-entry lookup table, with `self` as the table.
    /// The same as Neon's [`Vec256::shuffle_u8s`], in 2 lookups instead of 1.
    #[inline(always)]
    pub fn shuffle_u8s(self, control: Vec128<Simd128>) -> Vec128<Simd128> {
        cpu_select!(self.cpu(), {
            Simd128 => {
                let [low, high] = self.inner();
                let control = control.inner();
                // A control byte under 16 wraps round to 240 or more, which looks up 0 in `high`
                let from_high = u8x16_swizzle(high, u8x16_sub(control, u8x16_splat(16)));
                let inner = v128_or(u8x16_swizzle(low, control), from_high);
                Vec128::new(inner, self.cpu())
            }
            _ => unused!(self, control)
        })
    }
}
