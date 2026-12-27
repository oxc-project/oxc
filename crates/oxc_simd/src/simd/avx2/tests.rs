//! Tests for the methods of `Vec128<Avx2>` and `Vec256<Avx2>`
//! which only AVX2 has, or which behave differently on AVX2.
//!
//! `simd::tests` has the tests which apply to every CPU type.
//!
//! Each test only runs if the CPU supports AVX2. Otherwise it passes without checking anything.

use std::array;

use crate::{
    cpu::Avx2,
    simd::{
        Vec128, Vec256,
        tests::{pattern, to_bytes128, to_bytes256, to_u32s256},
    },
    test_cpus,
};

/// Get the scalar equivalent of `movemask`.
fn top_bits(bytes: &[u8]) -> u32 {
    bytes.iter().enumerate().fold(0, |mask, (i, byte)| mask | (u32::from(byte >> 7) << i))
}

/// Get the scalar equivalent of `shuffle_u8s` on 16 bytes.
fn shuffle(bytes: &[u8], control: &[u8]) -> Vec<u8> {
    let select = |&c: &u8| if c & 0x80 == 0 { bytes[(c & 0x0F) as usize] } else { 0 };
    control.iter().map(select).collect()
}

#[test_cpus]
fn vec128_movemask(cpu: Avx2) {
    let (a, b): ([u8; 16], [u8; 16]) = (pattern(37, 11), pattern(101, 200));
    let (va, vb) = (Vec128::read_unaligned(&a, cpu), Vec128::read_unaligned(&b, cpu));

    assert_eq!(va.movemask(), top_bits(&a));
    assert_eq!(vb.movemask(), top_bits(&b));
}

#[test_cpus]
fn vec128_shuffle_u8s(cpu: Avx2) {
    let bytes: [u8; 16] = pattern(37, 11);
    let v = Vec128::read_unaligned(&bytes, cpu);

    let control: [u8; 16] = pattern(23, 5);
    assert!(control.iter().any(|c| c & 0x80 != 0) && control.iter().any(|c| c & 0x80 == 0));
    let shuffled = to_bytes128(v.shuffle_u8s(Vec128::read_unaligned(&control, cpu)));
    assert_eq!(shuffled[..], shuffle(&bytes, &control));
}

#[test_cpus]
fn vec128_blend(cpu: Avx2) {
    let (a, b, mask) = (pattern(37, 11), pattern(101, 200), pattern(23, 5));
    let v = Vec128::read_unaligned(&a, cpu)
        .blend(Vec128::read_unaligned(&b, cpu), Vec128::read_unaligned(&mask, cpu));
    let expected: [u8; 16] = array::from_fn(|i| if mask[i] & 0x80 != 0 { b[i] } else { a[i] });
    assert_eq!(to_bytes128(v), expected);

    let v = Vec128::read_unaligned(&a, cpu).blend(0x85, Vec128::read_unaligned(&mask, cpu));
    let expected: [u8; 16] = array::from_fn(|i| if mask[i] & 0x80 != 0 { 0x85 } else { a[i] });
    assert_eq!(to_bytes128(v), expected);
}

#[test_cpus]
fn vec256_movemask(cpu: Avx2) {
    let (a, b): ([u8; 32], [u8; 32]) = (pattern(37, 11), pattern(101, 200));
    let (va, vb) = (Vec256::read_unaligned(&a, cpu), Vec256::read_unaligned(&b, cpu));

    assert_eq!(va.movemask(), top_bits(&a));
    assert_eq!(vb.movemask(), top_bits(&b));
}

#[test_cpus]
fn vec256_zero_u64s(cpu: Avx2) {
    // A single set bit anywhere in a `u64` makes it nonzero
    let v = Vec256::read_unaligned(&[0u64, 1, 0, 1 << 63], cpu);
    assert_eq!(v.zero_u64s(), 0b0101);
    let v = Vec256::read_unaligned(&[1u64 << 31, 0, 1 << 32, u64::MAX], cpu);
    assert_eq!(v.zero_u64s(), 0b0010);
    assert_eq!(Vec256::zero(cpu).zero_u64s(), 0b1111);
}

#[test_cpus]
fn vec256_sum_u8s(cpu: Avx2) {
    let mut bytes = pattern(37, 11);
    bytes[8..16].fill(0xFF);
    let sums = to_u32s256(Vec256::read_unaligned(&bytes, cpu).sum_u8s());
    for (i, chunk) in bytes.as_chunks::<8>().0.iter().enumerate() {
        assert_eq!(sums[i * 2], chunk.iter().map(|&b| u32::from(b)).sum::<u32>());
        assert_eq!(sums[i * 2 + 1], 0);
    }
}

#[test_cpus]
fn vec256_add_u64(cpu: Avx2) {
    let a = [1u64, u64::MAX, 0xFFFF_FFFF, 1 << 63];
    let b = [2u64, 1, 1, (1 << 63) + 5];
    let sums = Vec256::read_unaligned(&a, cpu).add_u64(Vec256::read_unaligned(&b, cpu));
    // Carries go into the upper half, but not into the next `u64`
    assert_eq!(to_u32s256(sums), [3, 0, 0, 0, 0, 1, 5, 0]);
}

#[test_cpus]
fn vec256_shl_u64(cpu: Avx2) {
    let a = [1u64, u64::MAX, 0x0123_4567_89AB_CDEF, 1 << 63];
    let v = Vec256::read_unaligned(&a, cpu);
    assert_eq!(v.shl_u64::<1>().to_u64s(), a.map(|x| x << 1));
    assert_eq!(v.shl_u64::<32>().to_u64s(), a.map(|x| x << 32));
}

#[test_cpus]
fn vec256_mul_add_u8s(cpu: Avx2) {
    let (mut a, mut b): ([u8; 32], [u8; 32]) = (pattern(37, 11), pattern(101, 200));
    // Too much for an `i16`, both ways
    (a[0], a[1], b[0], b[1]) = (255, 255, 127, 127);
    (a[2], a[3], b[2], b[3]) = (255, 255, 0x80, 0x80);
    let sums =
        to_bytes256(Vec256::read_unaligned(&a, cpu).mul_add_u8s(Vec256::read_unaligned(&b, cpu)));
    for i in 0..16 {
        let product = |i: usize| i32::from(a[i]) * i32::from(b[i].cast_signed());
        let sum = product(i * 2) + product(i * 2 + 1);
        let expected = sum.clamp(i32::from(i16::MIN), i32::from(i16::MAX));
        assert_eq!(i32::from(i16::from_le_bytes([sums[i * 2], sums[i * 2 + 1]])), expected);
    }
}

#[test_cpus]
fn vec256_mul_add_i16s(cpu: Avx2) {
    let (a, b): ([u8; 32], [u8; 32]) = (pattern(37, 11), pattern(101, 200));
    let sums =
        to_u32s256(Vec256::read_unaligned(&a, cpu).mul_add_i16s(Vec256::read_unaligned(&b, cpu)));
    let product = |i: usize| {
        let get = |v: &[u8; 32]| i32::from(i16::from_le_bytes([v[i * 2], v[i * 2 + 1]]));
        get(&a) * get(&b)
    };
    for (i, sum) in sums.into_iter().enumerate() {
        assert_eq!(sum.cast_signed(), product(i * 2) + product(i * 2 + 1));
    }
}

#[test_cpus]
fn vec256_shuffle_u8s(cpu: Avx2) {
    let bytes = pattern(37, 11);
    let control: [u8; 32] = pattern(23, 5);
    assert!(control.iter().any(|c| c & 0x80 != 0) && control.iter().any(|c| c & 0x80 == 0));

    let v = Vec256::read_unaligned(&bytes, cpu);
    let shuffled = to_bytes256(v.shuffle_u8s(Vec256::read_unaligned(&control, cpu)));
    assert_eq!(shuffled[..16], shuffle(&bytes[..16], &control[..16]));
    assert_eq!(shuffled[16..], shuffle(&bytes[16..], &control[16..]));
}

#[test_cpus]
fn vec256_blend(cpu: Avx2) {
    let (a, b, mask) = (pattern(37, 11), pattern(101, 200), pattern(23, 5));
    let v = Vec256::read_unaligned(&a, cpu)
        .blend(Vec256::read_unaligned(&b, cpu), Vec256::read_unaligned(&mask, cpu));
    let expected: [u8; 32] = array::from_fn(|i| if mask[i] & 0x80 != 0 { b[i] } else { a[i] });
    assert_eq!(to_bytes256(v), expected);

    let v = Vec256::read_unaligned(&a, cpu).blend(0x85, Vec256::read_unaligned(&mask, cpu));
    let expected: [u8; 32] = array::from_fn(|i| if mask[i] & 0x80 != 0 { 0x85 } else { a[i] });
    assert_eq!(to_bytes256(v), expected);
}

#[test_cpus]
fn vec256_shuffle_u32s(cpu: Avx2) {
    let s = Vec256::read_unaligned(&[0u32, 1, 2, 3, 4, 5, 6, 7], cpu);

    // Only bottom 3 bits of indices are used
    let indices = Vec256::read_unaligned(&[7u32, 0, 3, 3, 8 + 1, 2, 6, 4], cpu);
    assert_eq!(to_u32s256(s.shuffle_u32s(indices)), [7, 0, 3, 3, 1, 2, 6, 4]);
}
