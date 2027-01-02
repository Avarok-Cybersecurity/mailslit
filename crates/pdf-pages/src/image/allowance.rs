//! How many pixels may be unpacked, all pictures together.

/// Larger pictures are refused: a small file can claim to hold any number of pixels.
const MOST_IN_ONE: u64 = 40_000_000;

/// What the pictures of a document, or of several documents together, may still unpack.
///
/// A picture is counted before any work is done for it, by the size that it claims, and stays counted if it
/// turns out to be damaged. JPEG files are passed on as they are and cost nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Allowance {
    /// Pixels in all.
    pub pixels: u64,
    /// Pixels beyond [`Allowance::PER_BYTE`] for each byte of a file.
    pub beyond: u64,
}

impl Allowance {
    /// Pixels for each byte of a file that count only against [`Allowance::pixels`]. Photographs have about one,
    /// screenshots up to sixty.
    pub const PER_BYTE: u64 = 64;

    /// Enough for fifty screenshots of 4K, and for a hundred flat drawings that are packed unusually well.
    pub const fn for_a_mail() -> Self {
        Allowance { pixels: 512_000_000, beyond: 80_000_000 }
    }

    /// For the glyphs of a document that are pictures: more than all emoji of a font.
    pub(crate) const fn for_glyphs() -> Self {
        Allowance { pixels: 128_000_000, beyond: 4_000_000 }
    }

    /// Takes the pixels of a picture away. `None` if so many are not left; then nothing is taken.
    pub(super) fn take(&mut self, width: u32, height: u32, file: usize) -> Option<usize> {
        let count = u64::from(width).checked_mul(height.into())?;
        let beyond = count.saturating_sub((file as u64).saturating_mul(Self::PER_BYTE));
        let (pixels, rest) = (self.pixels.checked_sub(count), self.beyond.checked_sub(beyond));
        if count > MOST_IN_ONE {
            return None;
        }
        *self = Allowance { pixels: pixels?, beyond: rest? };
        usize::try_from(count).ok()
    }
}
