//! Packing pixels for the page: each line as differences, then deflate.

use crate::flate::zlib;
use alloc::vec::Vec;

/// The stream for `/Predictor 15`: each line begins with the number of the filter that fits it best.
pub(crate) fn packed(pixels: &[u8], line: usize, step: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(pixels.len() + pixels.len() / line.max(1) + 1);
    let empty = alloc::vec![0u8; line];
    let mut above = &empty[..];
    let mut tries: [Vec<u8>; 3] = Default::default();
    for here in pixels.chunks_exact(line.max(1)) {
        tries.iter_mut().for_each(Vec::clear);
        for at in 0..line {
            let (left, corner) =
                if at >= step { (here[at - step], above[at - step]) } else { (0, 0) };
            tries[0].push(here[at]);
            tries[1].push(here[at].wrapping_sub(above[at]));
            tries[2].push(here[at].wrapping_sub(paeth(left, above[at], corner)));
        }
        let weight = |data: &Vec<u8>| {
            data.iter().map(|&byte| u32::from((byte as i8).unsigned_abs())).sum::<u32>()
        };
        let best = (0..3).min_by_key(|&at| weight(&tries[at])).unwrap_or(0);
        out.push([0, 2, 4][best]);
        out.extend_from_slice(&tries[best]);
        above = here;
    }
    zlib(&out)
}

/// Whichever of the three neighbours is nearest to left + up - corner.
pub(super) fn paeth(left: u8, up: u8, corner: u8) -> u8 {
    let guess = i16::from(left) + i16::from(up) - i16::from(corner);
    let far = |value: u8| (guess - i16::from(value)).abs();
    if far(left) <= far(up) && far(left) <= far(corner) {
        left
    } else if far(up) <= far(corner) {
        up
    } else {
        corner
    }
}
