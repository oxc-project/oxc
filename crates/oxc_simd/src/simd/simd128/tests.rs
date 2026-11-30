//! Tests for the methods of `Vec128<Simd128>` and `Vec256<Simd128>`
//! which behave differently on SIMD128 than on AVX2.
//!
//! `simd::tests` has the tests which apply to every CPU type.
//!
//! Each test only runs if the CPU supports SIMD128. Otherwise it passes without checking anything.

use std::array;

use crate::{
    cpu::Simd128,
    simd::{
        Vec128, Vec256,
        tests::{pattern, to_bytes128, to_bytes256},
    },
    test_cpus,
};

#[test_cpus]
fn vec128_shuffle_u8s(cpu: Simd128) {
    let bytes: [u8; 16] = pattern(37, 11);
    let v = Vec128::read_unaligned(&bytes, cpu);

    // Include 16, 0x1F and 0x7F, which AVX2 would treat as in range
    let control: [u8; 16] = [15, 0, 16, 0x1F, 0x7F, 0x80, 0xFF, 7, 8, 1, 2, 3, 14, 13, 0x8F, 9];
    let shuffled = to_bytes128(v.shuffle_u8s(Vec128::read_unaligned(&control, cpu)));
    assert_eq!(shuffled, control.map(|c| if c < 16 { bytes[c as usize] } else { 0 }));
}

#[test_cpus]
fn vec128_blend(cpu: Simd128) {
    let (a, b, mask) = (pattern(37, 11), pattern(101, 200), pattern(23, 5));
    let v = Vec128::read_unaligned(&a, cpu)
        .blend(Vec128::read_unaligned(&b, cpu), Vec128::read_unaligned(&mask, cpu));
    let expected: [u8; 16] = array::from_fn(|i| (a[i] & !mask[i]) | (b[i] & mask[i]));
    assert_eq!(to_bytes128(v), expected);

    let v = Vec128::read_unaligned(&a, cpu).blend(0x85, Vec128::read_unaligned(&mask, cpu));
    let expected: [u8; 16] = array::from_fn(|i| (a[i] & !mask[i]) | (0x85 & mask[i]));
    assert_eq!(to_bytes128(v), expected);
}

#[test_cpus]
fn vec256_blend(cpu: Simd128) {
    let (a, b, mask) = (pattern(37, 11), pattern(101, 200), pattern(23, 5));
    let v = Vec256::read_unaligned(&a, cpu)
        .blend(Vec256::read_unaligned(&b, cpu), Vec256::read_unaligned(&mask, cpu));
    let expected: [u8; 32] = array::from_fn(|i| (a[i] & !mask[i]) | (b[i] & mask[i]));
    assert_eq!(to_bytes256(v), expected);

    let v = Vec256::read_unaligned(&a, cpu).blend(0x85, Vec256::read_unaligned(&mask, cpu));
    let expected: [u8; 32] = array::from_fn(|i| (a[i] & !mask[i]) | (0x85 & mask[i]));
    assert_eq!(to_bytes256(v), expected);
}
