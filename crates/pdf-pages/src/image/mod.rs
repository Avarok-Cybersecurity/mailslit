//! Pictures: JPEG is passed on as it is; PNG, GIF and BMP are decoded and packed again.

mod bmp;
mod gif;
mod jpeg;
mod pack;
mod png;

use alloc::vec::Vec;

pub(crate) use pack::packed;

/// Larger pictures are refused: a small file can claim to hold any number of pixels.
const MOST_PIXELS: usize = 40_000_000;

/// A picture that can be put on a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    /// Pixels from left to right.
    pub width: u32,
    /// Pixels from top to bottom.
    pub height: u32,
    pub(crate) data: Data,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Data {
    /// The file itself, with the number of colours of a pixel and whether CMYK is stored inverted.
    Jpeg { file: Vec<u8>, colors: u8, inverted: bool },
    /// One byte for each colour; `alpha` is empty for a picture without holes.
    Pixels { colors: u8, pixels: Vec<u8>, alpha: Vec<u8> },
}

impl Picture {
    /// Reads JPEG, PNG, GIF (its first frame) or BMP. `None` for everything else, for damaged files
    /// and for more than 40 million pixels.
    pub fn read(file: &[u8]) -> Option<Self> {
        match file {
            [0xff, 0xd8, ..] => jpeg::read(file),
            [0x89, b'P', b'N', b'G', ..] => png::read(file),
            [b'G', b'I', b'F', b'8', ..] => gif::read(file),
            [b'B', b'M', ..] => bmp::read(file),
            _ => None,
        }
    }

    /// From four bytes for each pixel: red, green, blue, and how much of the picture covers the page.
    pub(crate) fn from_rgba(width: u32, height: u32, rgba: &[u8]) -> Self {
        let gray = rgba.chunks_exact(4).all(|pixel| pixel[0] == pixel[1] && pixel[1] == pixel[2]);
        let solid = rgba.chunks_exact(4).all(|pixel| pixel[3] == 255);
        let colors = if gray { 1 } else { 3 };
        let pixels = rgba.chunks_exact(4).flat_map(|pixel| &pixel[..colors]).copied().collect();
        let alpha =
            if solid { Vec::new() } else { rgba.chunks_exact(4).map(|pixel| pixel[3]).collect() };
        Picture { width, height, data: Data::Pixels { colors: colors as u8, pixels, alpha } }
    }
}

/// The number of pixels, if it is neither 0 nor too large.
fn pixels(width: u32, height: u32) -> Option<usize> {
    let count = (width as usize).checked_mul(height as usize)?;
    (1..=MOST_PIXELS).contains(&count).then_some(count)
}

fn u16_le(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?))
}

fn u32_le(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?))
}

#[cfg(test)]
mod tests;
