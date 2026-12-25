use oxc_simd::{Neon, Simd128, Vec128, VecData128, cpu_version};

/// Compare every byte of chunk `x` against `b`.
///
/// Returns a `u64` where each of the 8 bytes is `0x80`
/// where the byte in `x` equals `b`, and `0x00` where it does not.
///
/// If `x` was loaded as little-endian, `trailing_zeros() >> 3` gives the offset of the first match.
/// This is the SWAR counterpart of `Vec256::eq_u8` followed by `Vec256::movemask`.
#[cpu_version(Generic)]
#[inline(always)]
pub fn eqm(x: u64, b: u8) -> u64 {
    let lo = 0x0101_0101_0101_0101u64;
    let low7 = 0x7F7F_7F7F_7F7F_7F7Fu64;
    let y = x ^ lo.wrapping_mul(b as u64);
    !((y & low7).wrapping_add(low7) | y | low7)
}

/// One bit per lane, which [`mm32`] and [`mm64`] sum into place.
///
/// The pattern repeats every 8 bytes, because each 8 lanes sum into 1 byte of the result.
pub(super) const LANE_BITS: VecData128 =
    VecData128::from_bytes([1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128]);

/// Gather the top bit of each byte of `a` then `b` into a 32-bit mask.
///
/// Every lane must be `0xFF` or `0x00`, or the lanes' sums carry into each other.
///
/// Neon has no `movemask`, so each lane is masked with its bit value,
/// and pairwise adds fold the lanes together until one `u32` holds the whole mask.
#[cpu_version(Neon)]
#[inline(always)]
pub fn mm32(a: Vec128<Neon>, b: Vec128<Neon>) -> u32 {
    let m = LANE_BITS.read(a.cpu());
    let s = (a & m).pairwise_add_u8(b & m);
    let s = s.pairwise_add_u8(s);
    s.pairwise_add_u8(s).get_u64::<0>() as u32
}

/// Gather the top bit of each byte of `a`, `b`, `c` then `d` into a 64-bit mask.
///
/// Every lane must be `0xFF` or `0x00`. See [`mm32`].
#[cpu_version(Neon)]
#[inline(always)]
pub fn mm64(a: Vec128<Neon>, b: Vec128<Neon>, c: Vec128<Neon>, d: Vec128<Neon>) -> u64 {
    let m = LANE_BITS.read(a.cpu());
    let ab = (a & m).pairwise_add_u8(b & m);
    let cd = (c & m).pairwise_add_u8(d & m);
    let s = ab.pairwise_add_u8(cd);
    s.pairwise_add_u8(s).get_u64::<0>()
}

/// The top bit of each byte of `a`, `b`, `c` then `d` as a 64-bit mask, like `mm64` on Neon.
#[cpu_version(Simd128)]
#[inline(always)]
pub fn movemask64(
    a: Vec128<Simd128>,
    b: Vec128<Simd128>,
    c: Vec128<Simd128>,
    d: Vec128<Simd128>,
) -> u64 {
    let (a, b) = (u64::from(a.movemask()), u64::from(b.movemask()));
    let (c, d) = (u64::from(c.movemask()), u64::from(d.movemask()));
    a | (b << 16) | (c << 32) | (d << 48)
}
