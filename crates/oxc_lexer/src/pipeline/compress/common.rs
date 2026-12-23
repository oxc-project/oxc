use oxc_simd::VecData128;

/// For each 8-bit "keep" mask, the indexes of its set bits in ascending order, padded with `0x80`.
///
/// Used as a byte shuffle control, to squeeze 8 staged kinds down to the ones which survive.
/// `0x80` zeroes its lane on every CPU, and the next group's store lands on top of those lanes.
pub(super) static BCOMPACT: [VecData128; 256] = {
    let mut t = [VecData128::from_bytes([0x80; 16]); 256];
    let mut mask = 0usize;
    while mask < 256 {
        let (mut b, mut k) = (0usize, 0usize);
        while b < 8 {
            if mask & (1 << b) != 0 {
                t[mask].as_bytes_mut()[k] = b as u8;
                k += 1;
            }
            b += 1;
        }
        mask += 1;
    }
    t
};

/// For each 4-bit "keep" mask, the shuffle controls which gather the kept spans out of
/// a window of 4 spans: the first 2 kept spans, then the next 2.
///
/// A `Span` is 8 bytes, so span `k` of the window is bytes `8 * k` to `8 * k + 7`.
/// Unused lanes are `0x80`, which zeroes them on Neon and SIMD128, and the next group's store
/// lands on top of them.
pub(super) static SPAN_COMPACT: [[VecData128; 2]; 16] = {
    let mut t = [[VecData128::from_bytes([0x80; 16]); 2]; 16];
    let mut mask = 0usize;
    while mask < 16 {
        let (mut span, mut kept) = (0usize, 0usize);
        while span < 4 {
            if mask & (1 << span) != 0 {
                let mut byte = 0usize;
                while byte < 8 {
                    t[mask][kept / 2].as_bytes_mut()[(kept % 2) * 8 + byte] =
                        (span * 8 + byte) as u8;
                    byte += 1;
                }
                kept += 1;
            }
            span += 1;
        }
        mask += 1;
    }
    t
};
