//! Pictures: JPEG is passed on as it is; PNG, GIF and BMP are decoded and packed again.

mod allowance;
mod bmp;
mod gif;
mod jpeg;
mod pack;
mod png;

use crate::flate::MOST_OF_DEFLATE;
use alloc::vec::Vec;

pub use allowance::Allowance;
pub(crate) use pack::packed;

/// A picture that can be put on a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Picture {
    /// Pixels from left to right.
    pub(crate) width: u32,
    /// Pixels from top to bottom.
    pub(crate) height: u32,
    pub(crate) data: Data,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Data {
    /// The file itself, with the number of colours of a pixel and whether CMYK is stored inverted.
    Jpeg { file: Vec<u8>, colors: u8, inverted: bool },
    /// One byte for each colour; `alpha` is empty for a picture without holes.
    Pixels { colors: u8, pixels: Vec<u8>, alpha: Vec<u8> },
}

/// Why a file gives no picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refused {
    /// Not a picture that can be read.
    Unknown,
    /// It claims more pixels than are allowed, or than its data can hold.
    TooLarge,
}

impl Picture {
    /// Reads JPEG, PNG, GIF (its first frame) or BMP.
    pub(crate) fn read(file: &[u8], allowance: &mut Allowance) -> Result<Self, Refused> {
        let mut claim = Claim { file: file.len(), allowance, refused: false };
        let found = match file {
            [0xff, 0xd8, ..] => jpeg::read(file),
            [0x89, b'P', b'N', b'G', ..] => png::read(file, &mut claim),
            [b'G', b'I', b'F', b'8', ..] => gif::read(file, &mut claim),
            [b'B', b'M', ..] => bmp::read(file, &mut claim),
            _ => None,
        };
        found.ok_or(if claim.refused { Refused::TooLarge } else { Refused::Unknown })
    }

    /// From four bytes for each pixel: red, green, blue, and how much of the picture covers the page.
    pub(crate) fn from_rgba(width: u32, height: u32, mut rgba: Vec<u8>) -> Self {
        let gray = rgba.chunks_exact(4).all(|pixel| pixel[0] == pixel[1] && pixel[1] == pixel[2]);
        let solid = rgba.chunks_exact(4).all(|pixel| pixel[3] == 255);
        let colors = if gray { 1 } else { 3 };
        let alpha =
            if solid { Vec::new() } else { rgba.chunks_exact(4).map(|pixel| pixel[3]).collect() };
        // In place, because a second copy would be the largest thing in memory.
        let count = rgba.len() / 4;
        for at in 0..count {
            rgba.copy_within(at * 4..at * 4 + colors, at * colors);
        }
        rgba.truncate(count * colors);
        Picture { width, height, data: Data::Pixels { colors: colors as u8, pixels: rgba, alpha } }
    }
}

/// What a picture asks for before it is unpacked.
struct Claim<'a> {
    file: usize,
    allowance: &'a mut Allowance,
    refused: bool,
}

impl Claim<'_> {
    /// The number of pixels, if it is not 0 and all of them are allowed.
    fn pixels(&mut self, width: u32, height: u32) -> Option<usize> {
        if width == 0 || height == 0 {
            return None;
        }
        let count = self.allowance.take(width, height, self.file);
        self.refused |= count.is_none();
        count
    }

    /// Goes on only if that much can come out of the packed data.
    fn holds(&mut self, packed: usize, size: usize) -> Option<()> {
        self.refused |= packed.saturating_mul(MOST_OF_DEFLATE) < size;
        (!self.refused).then_some(())
    }
}

fn u16_le(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?))
}

fn u32_le(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?))
}

#[cfg(test)]
mod tests;
