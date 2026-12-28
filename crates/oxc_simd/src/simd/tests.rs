//! Tests for [`Vec128`] and [`Vec256`] which apply to every CPU type,
//! and helper functions for them and for the AVX2, Neon and SIMD128 tests.
//!
//! Each test runs on this platform's CPU type with SIMD vectors (AVX2 on x86_64, Neon on aarch64,
//! SIMD128 on wasm32), and returns early without checking anything if the CPU doesn't support it.
//!
//! The `avx2`, `neon` and `simd128` modules test the methods which only some CPU types have,
//! or which behave differently on different CPU types.

use std::{array, mem::transmute};

use crate::cpu::{Avx2, DynCpu, Neon, Simd128};

use super::{CpuSimd, Vec128, Vec256, VecData128, VecData256, operand::Operand128};

/// Get this platform's CPU type with SIMD vectors, if the CPU supports it.
pub(super) fn simd_cpu() -> Option<
    cfg_select! {
        target_arch = "x86_64" => Avx2,
        target_arch = "aarch64" => Neon,
        target_arch = "wasm32" => Simd128,
        _ => Avx2,
    },
> {
    match DynCpu::detect() {
        #[cfg(target_arch = "x86_64")]
        DynCpu::Avx2(cpu) => Some(cpu),
        #[cfg(target_arch = "aarch64")]
        DynCpu::Neon(cpu) => Some(cpu),
        #[cfg(target_arch = "wasm32")]
        DynCpu::Simd128(cpu) => Some(cpu),
        _ => None,
    }
}

/// Get the bytes of a [`Vec128`].
pub(super) fn to_bytes128<C: CpuSimd>(v: Vec128<C>) -> [u8; 16] {
    let mut out = [0; 16];
    // SAFETY: `out` is valid for writing 16 bytes
    unsafe { v.store_unaligned(out.as_mut_ptr()) };
    out
}

/// Get the bytes of a [`Vec256`].
pub(super) fn to_bytes256<C: CpuSimd>(v: Vec256<C>) -> [u8; 32] {
    let mut out = [0; 32];
    // SAFETY: `out` is valid for writing 32 bytes
    unsafe { v.store_unaligned(out.as_mut_ptr()) };
    out
}

/// Get the `u16`s of a [`Vec128`].
fn to_u16s128<C: CpuSimd>(v: Vec128<C>) -> [u16; 8] {
    let mut out = [0; 8];
    // SAFETY: `out` is valid for writing 16 bytes
    unsafe { v.store_unaligned(out.as_mut_ptr().cast::<u8>()) };
    out
}

/// Get the `u16`s of a [`Vec256`].
fn to_u16s256<C: CpuSimd>(v: Vec256<C>) -> [u16; 16] {
    let mut out = [0; 16];
    // SAFETY: `out` is valid for writing 32 bytes
    unsafe { v.store_unaligned(out.as_mut_ptr().cast::<u8>()) };
    out
}

/// Get the `u32`s of a [`Vec128`].
pub(super) fn to_u32s128<C: CpuSimd>(v: Vec128<C>) -> [u32; 4] {
    let mut out = [0; 4];
    // SAFETY: `out` is valid for writing 16 bytes
    unsafe { v.store_unaligned(out.as_mut_ptr().cast::<u8>()) };
    out
}

/// Get the `u32`s of a [`Vec256`].
pub(super) fn to_u32s256<C: CpuSimd>(v: Vec256<C>) -> [u32; 8] {
    let mut out = [0; 8];
    // SAFETY: `out` is valid for writing 32 bytes
    unsafe { v.store_unaligned(out.as_mut_ptr().cast::<u8>()) };
    out
}

/// Get `N` bytes which cover a spread of values, with and without the top bit set.
pub(super) fn pattern<const N: usize>(multiplier: u8, offset: u8) -> [u8; N] {
    array::from_fn(|i| u8::try_from(i).unwrap().wrapping_mul(multiplier).wrapping_add(offset))
}

/// Combine 2 arrays byte by byte.
pub(super) fn map2<const N: usize>(a: [u8; N], b: [u8; N], f: impl Fn(u8, u8) -> u8) -> [u8; N] {
    array::from_fn(|i| f(a[i], b[i]))
}

/// Transform an array of bytes as if it was an array of `u16`s.
pub(super) fn map_u16<const N: usize>(bytes: [u8; N], f: impl Fn(u16) -> u16) -> [u8; N] {
    let mut out = [0; N];
    for i in (0..N).step_by(2) {
        let value = f(u16::from_le_bytes([bytes[i], bytes[i + 1]]));
        out[i..i + 2].copy_from_slice(&value.to_le_bytes());
    }
    out
}

/// Each CPU type's vectors have the same size and alignment on every platform.
#[test]
fn size_and_alignment() {
    assert_eq!((size_of::<Vec128<Avx2>>(), align_of::<Vec128<Avx2>>()), (16, 16));
    assert_eq!((size_of::<Vec256<Avx2>>(), align_of::<Vec256<Avx2>>()), (32, 32));
    assert_eq!((size_of::<Vec128<Neon>>(), align_of::<Vec128<Neon>>()), (16, 16));
    assert_eq!((size_of::<Vec256<Neon>>(), align_of::<Vec256<Neon>>()), (32, 16));
    assert_eq!((size_of::<Vec128<Simd128>>(), align_of::<Vec128<Simd128>>()), (16, 16));
    assert_eq!((size_of::<Vec256<Simd128>>(), align_of::<Vec256<Simd128>>()), (32, 16));
}

#[test]
fn vec128_create() {
    let Some(cpu) = simd_cpu() else { return };

    assert_eq!(to_bytes128(Vec128::zero(cpu)), [0; 16]);
    assert_eq!(to_bytes128(Vec128::splat(0x85, cpu)), [0x85; 16]);

    assert_eq!(to_u32s128(Vec128::splat_u16(0x8234, cpu)), [0x8234_8234; 4]);
    assert_eq!(to_u32s128(0x8234u16.into_vec128(cpu)), [0x8234_8234; 4]);

    assert_eq!(to_u32s128(Vec128::splat_u32(0x8234_5678, cpu)), [0x8234_5678; 4]);
    assert_eq!(to_u32s128(0x8234_5678u32.into_vec128(cpu)), [0x8234_5678; 4]);

    let bytes = pattern(37, 11);
    assert_eq!(to_bytes128(Vec128::read_unaligned(&bytes, cpu)), bytes);

    let bytes: [u8; 8] = pattern(37, 11);
    let v = to_bytes128(Vec128::read_low_unaligned(&bytes, cpu));
    assert_eq!(v[..8], bytes);
    assert_eq!(v[8..], [0; 8]);
}

#[test]
fn vec128_load_store() {
    let Some(cpu) = simd_cpu() else { return };

    let src = VecData128::from_bytes(pattern(37, 11));
    let mut dest = VecData128::from_bytes([0; 16]);
    // SAFETY: `src` and `dest` are 16 bytes and aligned on 16
    unsafe { Vec128::load(src.as_ptr(), cpu).store(dest.as_mut_ptr()) };
    assert_eq!(*dest.as_bytes(), *src.as_bytes());

    let mut dest = VecData128::from_bytes([0; 16]);
    Vec128::read(&src, cpu).write(&mut dest);
    assert_eq!(*dest.as_bytes(), *src.as_bytes());
    assert_eq!(to_bytes128(src.read(cpu)), *src.as_bytes());

    let src = pattern::<18>(37, 11);
    let mut dest = [0; 18];
    // SAFETY: `src` and `dest` are valid for 16 bytes starting at offset 1
    unsafe {
        let v = Vec128::load_unaligned(src.as_ptr().add(1), cpu);
        v.store_unaligned(dest.as_mut_ptr().add(1));
    }
    assert_eq!(dest[1..17], src[1..17]);
    assert_eq!((dest[0], dest[17]), (0, 0));

    let src = pattern::<10>(37, 11);
    // SAFETY: `src` is valid for reading 8 bytes starting at offset 1
    let v = unsafe { Vec128::load_low_unaligned(src.as_ptr().add(1), cpu) };
    let bytes = to_bytes128(v);
    assert_eq!(bytes[..8], src[1..9]);
    assert_eq!(bytes[8..], [0; 8]);

    let mut dest = [0; 10];
    // SAFETY: `dest` is valid for writing 8 bytes starting at offset 1
    unsafe { Vec128::splat(0x85, cpu).store_low_unaligned(dest.as_mut_ptr().add(1)) };
    assert_eq!(dest[1..9], [0x85; 8]);
    assert_eq!((dest[0], dest[9]), (0, 0));

    let values: [u64; 2] = [0x0102_0304_0506_0708, 1 << 63];
    let bytes = to_bytes128(Vec128::read_unaligned(&values, cpu));
    assert_eq!(bytes[..], *values.map(u64::to_le_bytes).as_flattened());
}

#[test]
fn vec128_read_unaligned() {
    let Some(cpu) = simd_cpu() else { return };

    let bytes: [u8; 16] = pattern(37, 11);
    // SAFETY: These types are all 16 bytes, and all bit patterns are valid for them
    let vectors = unsafe {
        [
            Vec128::read_unaligned(&bytes, cpu),
            Vec128::read_unaligned(&transmute::<[u8; 16], [i8; 16]>(bytes), cpu),
            Vec128::read_unaligned(&transmute::<[u8; 16], [u16; 8]>(bytes), cpu),
            Vec128::read_unaligned(&transmute::<[u8; 16], [i16; 8]>(bytes), cpu),
            Vec128::read_unaligned(&transmute::<[u8; 16], [u32; 4]>(bytes), cpu),
            Vec128::read_unaligned(&transmute::<[u8; 16], [i32; 4]>(bytes), cpu),
            Vec128::read_unaligned(&transmute::<[u8; 16], [u64; 2]>(bytes), cpu),
            Vec128::read_unaligned(&transmute::<[u8; 16], [i64; 2]>(bytes), cpu),
            Vec128::read_unaligned(&transmute::<[u8; 16], [u128; 1]>(bytes), cpu),
            Vec128::read_unaligned(&transmute::<[u8; 16], [i128; 1]>(bytes), cpu),
        ]
    };
    for v in vectors {
        assert_eq!(to_bytes128(v), bytes);
    }
}

#[test]
fn vec128_read_low_unaligned() {
    let Some(cpu) = simd_cpu() else { return };

    let bytes: [u8; 8] = pattern(37, 11);
    // SAFETY: These types are all 8 bytes, and all bit patterns are valid for them
    let vectors = unsafe {
        [
            Vec128::read_low_unaligned(&bytes, cpu),
            Vec128::read_low_unaligned(&transmute::<[u8; 8], [i8; 8]>(bytes), cpu),
            Vec128::read_low_unaligned(&transmute::<[u8; 8], [u16; 4]>(bytes), cpu),
            Vec128::read_low_unaligned(&transmute::<[u8; 8], [i16; 4]>(bytes), cpu),
            Vec128::read_low_unaligned(&transmute::<[u8; 8], [u32; 2]>(bytes), cpu),
            Vec128::read_low_unaligned(&transmute::<[u8; 8], [i32; 2]>(bytes), cpu),
            Vec128::read_low_unaligned(&transmute::<[u8; 8], [u64; 1]>(bytes), cpu),
            Vec128::read_low_unaligned(&transmute::<[u8; 8], [i64; 1]>(bytes), cpu),
        ]
    };
    for v in vectors {
        let result = to_bytes128(v);
        assert_eq!(result[..8], bytes);
        assert_eq!(result[8..], [0; 8]);
    }
}

#[test]
fn vec128_is_zero() {
    let Some(cpu) = simd_cpu() else { return };

    assert!(Vec128::zero(cpu).is_zero());
    assert!(!Vec128::splat(0xFF, cpu).is_zero());

    // Check every byte, with only the lowest or highest bit set
    for i in 0..16 {
        for bit in [0x01, 0x80] {
            let mut bytes = [0u8; 16];
            bytes[i] = bit;
            assert!(!Vec128::read_unaligned(&bytes, cpu).is_zero());
        }
    }
}

#[test]
fn vec128_bitwise() {
    let Some(cpu) = simd_cpu() else { return };

    let (a, b) = (pattern(37, 11), pattern(101, 200));
    let (va, vb) = (Vec128::read_unaligned(&a, cpu), Vec128::read_unaligned(&b, cpu));

    assert_eq!(to_bytes128(va & vb), map2(a, b, |x, y| x & y));
    assert_eq!(to_bytes128(va | vb), map2(a, b, |x, y| x | y));
    assert_eq!(to_bytes128(va ^ vb), map2(a, b, |x, y| x ^ y));
    assert_eq!(to_bytes128(!va), a.map(|x| !x));
    assert_eq!(to_bytes128(va & 0x3C), a.map(|x| x & 0x3C));
    assert_eq!(to_bytes128(va | 0x3C), a.map(|x| x | 0x3C));
    assert_eq!(to_bytes128(va ^ 0x3C), a.map(|x| x ^ 0x3C));

    let mut v = va;
    v &= vb;
    assert_eq!(to_bytes128(v), map2(a, b, |x, y| x & y));

    let mut v = va;
    v |= vb;
    assert_eq!(to_bytes128(v), map2(a, b, |x, y| x | y));

    let mut v = va;
    v ^= vb;
    assert_eq!(to_bytes128(v), map2(a, b, |x, y| x ^ y));

    let mut v = va;
    v &= 0x3C;
    assert_eq!(to_bytes128(v), a.map(|x| x & 0x3C));

    let mut v = va;
    v |= 0x3C;
    assert_eq!(to_bytes128(v), a.map(|x| x | 0x3C));

    let mut v = va;
    v ^= 0x3C;
    assert_eq!(to_bytes128(v), a.map(|x| x ^ 0x3C));
}

#[test]
fn vec128_shift() {
    let Some(cpu) = simd_cpu() else { return };

    let bytes: [u8; 16] = pattern(37, 11);
    let v = Vec128::read_unaligned(&bytes, cpu);
    assert_eq!(to_bytes128(v.shl_u16::<3>()), map_u16(bytes, |x| x << 3));
    assert_eq!(to_bytes128(v.shr_u16::<4>()), map_u16(bytes, |x| x >> 4));
    // The ends of the allowed range
    assert_eq!(to_bytes128(v.shl_u16::<1>()), map_u16(bytes, |x| x << 1));
    assert_eq!(to_bytes128(v.shr_u16::<15>()), map_u16(bytes, |x| x >> 15));
}

#[test]
fn vec128_add_sub() {
    let Some(cpu) = simd_cpu() else { return };

    let (a, b) = (pattern(37, 11), pattern(101, 200));
    let (va, vb) = (Vec128::read_unaligned(&a, cpu), Vec128::read_unaligned(&b, cpu));

    assert_eq!(to_bytes128(va.add_u8(vb)), map2(a, b, u8::wrapping_add));
    assert_eq!(to_bytes128(va.saturating_add_u8(vb)), map2(a, b, u8::saturating_add));
    assert_eq!(to_bytes128(va.sub_u8(vb)), map2(a, b, u8::wrapping_sub));
    assert_eq!(to_bytes128(va.saturating_sub_u8(vb)), map2(a, b, u8::saturating_sub));
    assert_eq!(to_bytes128(va.max_u8(vb)), map2(a, b, u8::max));

    assert_eq!(to_bytes128(va.add_u8(0x90)), a.map(|x| x.wrapping_add(0x90)));
    assert_eq!(to_bytes128(va.saturating_add_u8(0x90)), a.map(|x| x.saturating_add(0x90)));
    assert_eq!(to_bytes128(va.sub_u8(0x90)), a.map(|x| x.wrapping_sub(0x90)));
    assert_eq!(to_bytes128(va.saturating_sub_u8(0x90)), a.map(|x| x.saturating_sub(0x90)));
}

#[test]
fn vec128_add_u16() {
    let Some(cpu) = simd_cpu() else { return };

    // `a[4]` is the low half of a `u32`, whose high half must not change if it wraps around
    let a: [u16; 8] = [1, 2, 3, 4, u16::MAX, 6, 7, u16::MAX];
    let b: [u16; 8] = [10, 20, 0x100, 40, 2, 60, 70, 3];
    let sum = Vec128::read_unaligned(&a, cpu).add_u16(Vec128::read_unaligned(&b, cpu));
    assert_eq!(to_u16s128(sum), [11, 22, 0x103, 44, 1, 66, 77, 2]);

    let sum = Vec128::read_unaligned(&a, cpu).add_u16(16);
    assert_eq!(to_u16s128(sum), [17, 18, 19, 20, 15, 22, 23, 15]);
}

#[test]
fn vec128_add_u32() {
    let Some(cpu) = simd_cpu() else { return };

    let a: [u32; 4] = [1, 2, 3, u32::MAX];
    let b: [u32; 4] = [10, 20, 0x1_0000, 2];
    let sum = Vec128::read_unaligned(&a, cpu).add_u32(Vec128::read_unaligned(&b, cpu));
    assert_eq!(to_u32s128(sum), [11, 22, 0x1_0003, 1]);

    let sum = Vec128::read_unaligned(&a, cpu).add_u32(16);
    assert_eq!(to_u32s128(sum), [17, 18, 19, 15]);
}

#[test]
fn vec128_add_u64() {
    let Some(cpu) = simd_cpu() else { return };

    let a: [u64; 2] = [u64::from(u32::MAX), u64::MAX];
    let sum = Vec128::read_unaligned(&a, cpu).add_u64(Vec128::read_unaligned(&[1_u64, 2], cpu));
    assert_eq!((sum.get_u64::<0>(), sum.get_u64::<1>()), (1 << 32, 1));
}

#[test]
fn vec128_compare() {
    let Some(cpu) = simd_cpu() else { return };

    let (a, mut b): ([u8; 16], [u8; 16]) = (pattern(37, 11), pattern(101, 200));
    b[3] = a[3];
    let (va, vb) = (Vec128::read_unaligned(&a, cpu), Vec128::read_unaligned(&b, cpu));

    let eq = to_bytes128(va.eq_u8(vb));
    assert_eq!(eq, map2(a, b, |x, y| if x == y { 0xFF } else { 0 }));
    assert_eq!(eq[3], 0xFF);

    let eq = to_bytes128(va.eq_u8(a[5]));
    assert_eq!(eq, a.map(|x| if x == a[5] { 0xFF } else { 0 }));

    let gt = to_bytes128(va.gt_i8(vb));
    assert_eq!(gt, map2(a, b, |x, y| if x.cast_signed() > y.cast_signed() { 0xFF } else { 0 }));
    let lt = to_bytes128(va.lt_i8(vb));
    assert_eq!(lt, map2(a, b, |x, y| if x.cast_signed() < y.cast_signed() { 0xFF } else { 0 }));

    // Include values either side of the thresholds
    let c: [u8; 16] = array::from_fn(|i| [0, 1, 0x1F, 0x20, 0x21, 0x7F, 0x80, 0xFF][i % 8]);
    let vc = Vec128::read_unaligned(&c, cpu);
    for n in [0, 0x20] {
        let gt = to_bytes128(vc.gt_i8(n));
        assert_eq!(gt, c.map(|x| if x.cast_signed() > n { 0xFF } else { 0 }));
        let lt = to_bytes128(vc.lt_i8(n));
        assert_eq!(lt, c.map(|x| if x.cast_signed() < n { 0xFF } else { 0 }));
    }
}

#[test]
fn vec128_all_eq_u8() {
    let Some(cpu) = simd_cpu() else { return };

    let a: [u8; 16] = pattern(37, 11);
    let va = Vec128::read_unaligned(&a, cpu);
    assert!(va.all_eq_u8(va));
    assert!(!va.all_eq_u8(a[0]));
    assert!(Vec128::splat(0x85, cpu).all_eq_u8(0x85));
    assert!(!Vec128::splat(0x85, cpu).all_eq_u8(0x84));

    // Check every byte, with a difference of only the lowest or highest bit
    for i in 0..16 {
        for bit in [0x01, 0x80] {
            let mut b = a;
            b[i] ^= bit;
            assert!(!va.all_eq_u8(Vec128::read_unaligned(&b, cpu)));
        }
    }
}

#[test]
fn vec128_rearrange_bytes() {
    let Some(cpu) = simd_cpu() else { return };

    let bytes: [u8; 16] = pattern(37, 11);
    let v = Vec128::read_unaligned(&bytes, cpu);

    let shifted = to_bytes128(v.shr_bytes::<3>());
    assert_eq!(shifted[..13], bytes[3..]);
    assert_eq!(shifted[13..], [0; 3]);
    let shifted = to_bytes128(v.shr_bytes::<8>());
    assert_eq!(shifted[..8], bytes[8..]);
    assert_eq!(shifted[8..], [0; 8]);
    let shifted = to_bytes128(v.shr_bytes::<1>());
    assert_eq!(shifted[..15], bytes[1..]);
    assert_eq!(shifted[15], 0);
    let shifted = to_bytes128(v.shr_bytes::<15>());
    assert_eq!(shifted[0], bytes[15]);
    assert_eq!(shifted[1..], [0; 15]);

    // Only control bytes which every CPU treats the same: less than 16, or with the top bit set
    let control: [u8; 16] = [15, 0, 0x80, 7, 0xFF, 8, 1, 0x8F, 2, 3, 14, 0x90, 13, 9, 0xC5, 4];
    let shuffled = to_bytes128(v.shuffle_u8s(Vec128::read_unaligned(&control, cpu)));
    assert_eq!(shuffled, control.map(|c| if c < 16 { bytes[c as usize] } else { 0 }));
}

#[test]
fn vec128_blend() {
    let Some(cpu) = simd_cpu() else { return };

    // Only mask bytes which every CPU treats the same: `0x00` or `0xFF`
    let (a, b): ([u8; 16], [u8; 16]) = (pattern(37, 11), pattern(101, 200));
    let mask: [u8; 16] = pattern::<16>(23, 5).map(|x| if x & 0x80 != 0 { 0xFF } else { 0 });
    assert!(mask.contains(&0xFF) && mask.contains(&0));
    let (va, vb, vmask) = (
        Vec128::read_unaligned(&a, cpu),
        Vec128::read_unaligned(&b, cpu),
        Vec128::read_unaligned(&mask, cpu),
    );

    let expected: [u8; 16] = array::from_fn(|i| if mask[i] == 0xFF { b[i] } else { a[i] });
    assert_eq!(to_bytes128(va.blend(vb, vmask)), expected);

    let expected: [u8; 16] = array::from_fn(|i| if mask[i] == 0xFF { 0x85 } else { a[i] });
    assert_eq!(to_bytes128(va.blend(0x85, vmask)), expected);
}

#[test]
fn vec128_rearrange_u32s() {
    let Some(cpu) = simd_cpu() else { return };

    let s = Vec128::read_unaligned(&[0u32, 1, 2, 3], cpu);
    let o = Vec128::read_unaligned(&[10u32, 11, 12, 13], cpu);

    assert_eq!(to_u32s128(s.unpack_lo_u32(o)), [0, 10, 1, 11]);
    assert_eq!(to_u32s128(s.unpack_hi_u32(o)), [2, 12, 3, 13]);
}

#[test]
fn vec128_get_u64() {
    let Some(cpu) = simd_cpu() else { return };

    let values: [u64; 2] = [0x0102_0304_0506_0708, 1 << 63];
    let v = Vec128::read_unaligned(&values, cpu);
    assert_eq!(v.get_u64::<0>(), values[0]);
    assert_eq!(v.get_u64::<1>(), values[1]);
}

#[test]
fn vec128_opaque() {
    let Some(cpu) = simd_cpu() else { return };

    let bytes: [u8; 16] = pattern(37, 11);
    let v = Vec128::read_unaligned(&bytes, cpu);
    assert_eq!(to_bytes128(v.opaque()), bytes);
}

#[test]
fn vec256_create() {
    let Some(cpu) = simd_cpu() else { return };

    assert_eq!(to_bytes256(Vec256::zero(cpu)), [0; 32]);
    assert_eq!(to_bytes256(Vec256::zero(Vec256::zero(cpu).cpu())), [0; 32]);
    assert_eq!(to_bytes256(Vec256::splat(0x85, cpu)), [0x85; 32]);
    assert_eq!(to_bytes256(Vec256::splat(0x85, cpu).eq_u8(0x85)), [0xFF; 32]);
    assert_eq!(to_u32s256(Vec256::splat_u16(0x8234, cpu)), [0x8234_8234; 8]);
    assert_eq!(to_u32s256(Vec256::splat_u32(0x8234_5678, cpu)), [0x8234_5678; 8]);

    let bytes = pattern(37, 11);
    assert_eq!(to_bytes256(Vec256::read_unaligned(&bytes, cpu)), bytes);

    let values = [1, 2, 3, 0x8000_0000, 5, 6, 7, u32::MAX];
    assert_eq!(to_u32s256(Vec256::read_unaligned(&values, cpu)), values);
}

#[test]
fn vec256_from_vec128() {
    let Some(cpu) = simd_cpu() else { return };

    let bytes: [u8; 16] = pattern(37, 11);
    let v = Vec128::read_unaligned(&bytes, cpu);

    let splatted = to_bytes256(Vec256::splat_v128(v));
    assert_eq!(splatted[..16], bytes);
    assert_eq!(splatted[16..], bytes);

    // All of these are in range or have the top bit set, so every CPU gives the same result
    let mut control: [u8; 32] = array::from_fn(|i| u8::try_from((i * 7 + 3) % 16).unwrap());
    control[5] = 0x80;
    control[21] = 0xFF;
    let shuffled = Vec256::shuffle_v128(v, Vec256::read_unaligned(&control, cpu));
    let expected = control.map(|c| if c < 16 { bytes[c as usize] } else { 0 });
    assert_eq!(to_bytes256(shuffled), expected);

    assert_eq!(to_u16s256(Vec256::widen_u8_to_u16(v)), bytes.map(u16::from));

    let expected: [u32; 8] = array::from_fn(|i| u32::from(bytes[i]));
    assert_eq!(to_u32s256(Vec256::widen_u8_to_u32(v)), expected);
}

#[test]
fn vec256_load_store() {
    let Some(cpu) = simd_cpu() else { return };

    let src = VecData256::from_bytes(pattern(37, 11));
    let mut dest = VecData256::from_bytes([0; 32]);
    // SAFETY: `src` and `dest` are 32 bytes and aligned on 32
    unsafe { Vec256::load(src.as_ptr(), cpu).store(dest.as_mut_ptr()) };
    assert_eq!(*dest.as_bytes(), *src.as_bytes());

    let mut dest = VecData256::from_bytes([0; 32]);
    Vec256::read(&src, cpu).write(&mut dest);
    assert_eq!(*dest.as_bytes(), *src.as_bytes());
    assert_eq!(to_bytes256(src.read(cpu)), *src.as_bytes());

    let src = pattern::<34>(37, 11);
    let mut dest = [0; 34];
    // SAFETY: `src` and `dest` are valid for 32 bytes starting at offset 1
    unsafe {
        let v = Vec256::load_unaligned(src.as_ptr().add(1), cpu);
        v.store_unaligned(dest.as_mut_ptr().add(1));
    }
    assert_eq!(dest[1..33], src[1..33]);
    assert_eq!((dest[0], dest[33]), (0, 0));

    let values = [1, u64::MAX, 0x0102_0304_0506_0708, 1 << 63];
    let bytes = to_bytes256(Vec256::read_unaligned(&values, cpu));
    assert_eq!(bytes[..], *values.map(u64::to_le_bytes).as_flattened());
}

#[test]
fn vec256_read_unaligned() {
    let Some(cpu) = simd_cpu() else { return };

    let bytes: [u8; 32] = pattern(37, 11);
    // SAFETY: These types are all 32 bytes, and all bit patterns are valid for them
    let vectors = unsafe {
        [
            Vec256::read_unaligned(&bytes, cpu),
            Vec256::read_unaligned(&transmute::<[u8; 32], [i8; 32]>(bytes), cpu),
            Vec256::read_unaligned(&transmute::<[u8; 32], [u16; 16]>(bytes), cpu),
            Vec256::read_unaligned(&transmute::<[u8; 32], [i16; 16]>(bytes), cpu),
            Vec256::read_unaligned(&transmute::<[u8; 32], [u32; 8]>(bytes), cpu),
            Vec256::read_unaligned(&transmute::<[u8; 32], [i32; 8]>(bytes), cpu),
            Vec256::read_unaligned(&transmute::<[u8; 32], [u64; 4]>(bytes), cpu),
            Vec256::read_unaligned(&transmute::<[u8; 32], [i64; 4]>(bytes), cpu),
            Vec256::read_unaligned(&transmute::<[u8; 32], [u128; 2]>(bytes), cpu),
            Vec256::read_unaligned(&transmute::<[u8; 32], [i128; 2]>(bytes), cpu),
        ]
    };
    for v in vectors {
        assert_eq!(to_bytes256(v), bytes);
    }
}

#[test]
fn vec256_is_zero() {
    let Some(cpu) = simd_cpu() else { return };

    assert!(Vec256::zero(cpu).is_zero());
    assert!(!Vec256::splat(0xFF, cpu).is_zero());

    // Check every byte, with only the lowest or highest bit set
    for i in 0..32 {
        for bit in [0x01, 0x80] {
            let mut bytes = [0u8; 32];
            bytes[i] = bit;
            assert!(!Vec256::read_unaligned(&bytes, cpu).is_zero());
        }
    }
}

#[test]
fn vec256_bitwise() {
    let Some(cpu) = simd_cpu() else { return };

    let (a, b) = (pattern(37, 11), pattern(101, 200));
    let (va, vb) = (Vec256::read_unaligned(&a, cpu), Vec256::read_unaligned(&b, cpu));

    assert_eq!(to_bytes256(va & vb), map2(a, b, |x, y| x & y));
    assert_eq!(to_bytes256(va | vb), map2(a, b, |x, y| x | y));
    assert_eq!(to_bytes256(va ^ vb), map2(a, b, |x, y| x ^ y));
    assert_eq!(to_bytes256(!va), a.map(|x| !x));
    assert_eq!(to_bytes256(va & 0x3C), a.map(|x| x & 0x3C));
    assert_eq!(to_bytes256(va | 0x3C), a.map(|x| x | 0x3C));
    assert_eq!(to_bytes256(va ^ 0x3C), a.map(|x| x ^ 0x3C));

    let mut v = va;
    v &= vb;
    assert_eq!(to_bytes256(v), map2(a, b, |x, y| x & y));

    let mut v = va;
    v |= vb;
    assert_eq!(to_bytes256(v), map2(a, b, |x, y| x | y));

    let mut v = va;
    v ^= vb;
    assert_eq!(to_bytes256(v), map2(a, b, |x, y| x ^ y));

    let mut v = va;
    v &= 0x3C;
    assert_eq!(to_bytes256(v), a.map(|x| x & 0x3C));

    let mut v = va;
    v |= 0x3C;
    assert_eq!(to_bytes256(v), a.map(|x| x | 0x3C));

    let mut v = va;
    v ^= 0x3C;
    assert_eq!(to_bytes256(v), a.map(|x| x ^ 0x3C));
}

#[test]
fn vec256_shift() {
    let Some(cpu) = simd_cpu() else { return };

    let bytes = pattern(37, 11);
    let v = Vec256::read_unaligned(&bytes, cpu);
    assert_eq!(to_bytes256(v.shl_u16::<3>()), map_u16(bytes, |x| x << 3));
    assert_eq!(to_bytes256(v.shr_u16::<4>()), map_u16(bytes, |x| x >> 4));
}

#[test]
fn vec256_add_sub() {
    let Some(cpu) = simd_cpu() else { return };

    let (a, b) = (pattern(37, 11), pattern(101, 200));
    let (va, vb) = (Vec256::read_unaligned(&a, cpu), Vec256::read_unaligned(&b, cpu));

    assert_eq!(to_bytes256(va.add_u8(vb)), map2(a, b, u8::wrapping_add));
    assert_eq!(to_bytes256(va.saturating_add_u8(vb)), map2(a, b, u8::saturating_add));
    assert_eq!(to_bytes256(va.sub_u8(vb)), map2(a, b, u8::wrapping_sub));
    assert_eq!(to_bytes256(va.saturating_sub_u8(vb)), map2(a, b, u8::saturating_sub));
    assert_eq!(to_bytes256(va.max_u8(vb)), map2(a, b, u8::max));

    assert_eq!(to_bytes256(va.add_u8(0x90)), a.map(|x| x.wrapping_add(0x90)));
    assert_eq!(to_bytes256(va.saturating_add_u8(0x90)), a.map(|x| x.saturating_add(0x90)));
    assert_eq!(to_bytes256(va.sub_u8(0x90)), a.map(|x| x.wrapping_sub(0x90)));
    assert_eq!(to_bytes256(va.saturating_sub_u8(0x90)), a.map(|x| x.saturating_sub(0x90)));
}

#[test]
fn vec256_add_u16() {
    let Some(cpu) = simd_cpu() else { return };

    let a: [u16; 16] = array::from_fn(|i| u16::try_from(i * 0x1111).unwrap());
    let b: [u16; 16] = array::from_fn(|i| u16::try_from(0xFFFF - i * 0x0333).unwrap());
    let sum = Vec256::read_unaligned(&a, cpu).add_u16(Vec256::read_unaligned(&b, cpu));
    assert_eq!(to_u16s256(sum), array::from_fn(|i| a[i].wrapping_add(b[i])));

    let sum = Vec256::read_unaligned(&a, cpu).add_u16(0x1234);
    assert_eq!(to_u16s256(sum), a.map(|x| x.wrapping_add(0x1234)));
}

#[test]
fn vec256_add_u32() {
    let Some(cpu) = simd_cpu() else { return };

    let a: [u32; 8] = [1, 2, 3, 4, 5, 6, 7, u32::MAX];
    let b: [u32; 8] = [10, 20, 30, 0x1_0000, 50, 60, 70, 2];
    let sum = Vec256::read_unaligned(&a, cpu).add_u32(Vec256::read_unaligned(&b, cpu));
    assert_eq!(to_u32s256(sum), [11, 22, 33, 0x1_0004, 55, 66, 77, 1]);

    let sum = Vec256::read_unaligned(&a, cpu).add_u32(16);
    assert_eq!(to_u32s256(sum), [17, 18, 19, 20, 21, 22, 23, 15]);
}

#[test]
fn vec256_compare() {
    let Some(cpu) = simd_cpu() else { return };

    let (a, mut b): ([u8; 32], [u8; 32]) = (pattern(37, 11), pattern(101, 200));
    b[3] = a[3];
    b[30] = a[30];
    let (va, vb) = (Vec256::read_unaligned(&a, cpu), Vec256::read_unaligned(&b, cpu));

    let eq = to_bytes256(va.eq_u8(vb));
    assert_eq!(eq, map2(a, b, |x, y| if x == y { 0xFF } else { 0 }));
    assert_eq!(eq.iter().filter(|&&x| x != 0).count(), 2);

    let eq = to_bytes256(va.eq_u8(a[5]));
    assert_eq!(eq, a.map(|x| if x == a[5] { 0xFF } else { 0 }));

    // `0xFF` is -1, so less than 1 as a signed integer
    let gt = to_bytes256(va.gt_i8(vb));
    assert_eq!(gt, map2(a, b, |x, y| if x.cast_signed() > y.cast_signed() { 0xFF } else { 0 }));
    let lt = to_bytes256(va.lt_i8(vb));
    assert_eq!(lt, map2(a, b, |x, y| if x.cast_signed() < y.cast_signed() { 0xFF } else { 0 }));

    // Include values either side of the thresholds
    let c: [u8; 32] = array::from_fn(|i| [0, 1, 0x1F, 0x20, 0x21, 0x7F, 0x80, 0xFF][i % 8]);
    let vc = Vec256::read_unaligned(&c, cpu);
    for n in [0, 0x20] {
        let gt = to_bytes256(vc.gt_i8(n));
        assert_eq!(gt, c.map(|x| if x.cast_signed() > n { 0xFF } else { 0 }));
        let lt = to_bytes256(vc.lt_i8(n));
        assert_eq!(lt, c.map(|x| if x.cast_signed() < n { 0xFF } else { 0 }));
    }
}

#[test]
fn vec256_all_eq_u8() {
    let Some(cpu) = simd_cpu() else { return };

    let a: [u8; 32] = pattern(37, 11);
    let va = Vec256::read_unaligned(&a, cpu);
    assert!(va.all_eq_u8(va));
    assert!(!va.all_eq_u8(a[0]));
    assert!(Vec256::splat(0x85, cpu).all_eq_u8(0x85));
    assert!(!Vec256::splat(0x85, cpu).all_eq_u8(0x84));

    // Check every byte, with a difference of only the lowest or highest bit
    for i in 0..32 {
        for bit in [0x01, 0x80] {
            let mut b = a;
            b[i] ^= bit;
            assert!(!va.all_eq_u8(Vec256::read_unaligned(&b, cpu)));
        }
    }
}

#[test]
fn vec256_blend() {
    let Some(cpu) = simd_cpu() else { return };

    // Only mask bytes which every CPU treats the same: `0x00` or `0xFF`
    let (a, b): ([u8; 32], [u8; 32]) = (pattern(37, 11), pattern(101, 200));
    let mask: [u8; 32] = pattern::<32>(23, 5).map(|x| if x & 0x80 != 0 { 0xFF } else { 0 });
    assert!(mask.contains(&0xFF) && mask.contains(&0));
    let (va, vb, vmask) = (
        Vec256::read_unaligned(&a, cpu),
        Vec256::read_unaligned(&b, cpu),
        Vec256::read_unaligned(&mask, cpu),
    );

    let expected: [u8; 32] = array::from_fn(|i| if mask[i] == 0xFF { b[i] } else { a[i] });
    assert_eq!(to_bytes256(va.blend(vb, vmask)), expected);

    let expected: [u8; 32] = array::from_fn(|i| if mask[i] == 0xFF { 0x85 } else { a[i] });
    assert_eq!(to_bytes256(va.blend(0x85, vmask)), expected);
}

#[test]
fn vec256_rearrange_u32s() {
    let Some(cpu) = simd_cpu() else { return };

    let s = Vec256::read_unaligned(&[0u32, 1, 2, 3, 4, 5, 6, 7], cpu);
    let o = Vec256::read_unaligned(&[10u32, 11, 12, 13, 14, 15, 16, 17], cpu);

    assert_eq!(to_u32s256(s.unpack_lo_u32(o)), [0, 10, 1, 11, 4, 14, 5, 15]);
    assert_eq!(to_u32s256(s.unpack_hi_u32(o)), [2, 12, 3, 13, 6, 16, 7, 17]);
    assert_eq!(to_u32s256(s.join_lo_halves(o)), [0, 1, 2, 3, 10, 11, 12, 13]);
    assert_eq!(to_u32s256(s.join_hi_halves(o)), [4, 5, 6, 7, 14, 15, 16, 17]);
}

#[test]
fn vec256_halves() {
    let Some(cpu) = simd_cpu() else { return };

    let (low, high): ([u8; 16], [u8; 16]) = (pattern(37, 11), pattern(101, 200));
    let (vlow, vhigh) = (Vec128::read_unaligned(&low, cpu), Vec128::read_unaligned(&high, cpu));

    let v = Vec256::from_halves(vlow, vhigh);
    assert_eq!(to_bytes256(v)[..16], low);
    assert_eq!(to_bytes256(v)[16..], high);

    let (out_low, out_high) = v.into_halves();
    assert_eq!(to_bytes128(out_low), low);
    assert_eq!(to_bytes128(out_high), high);
}

#[test]
fn vec256_opaque() {
    let Some(cpu) = simd_cpu() else { return };

    let bytes: [u8; 32] = pattern(37, 11);
    let v = Vec256::read_unaligned(&bytes, cpu);
    assert_eq!(to_bytes256(v.opaque()), bytes);
}
