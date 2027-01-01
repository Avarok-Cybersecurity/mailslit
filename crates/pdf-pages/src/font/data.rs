//! Numbers in font files: the highest byte first, and nothing behind the end.

/// A part of a file.
#[derive(Clone, Copy, Default)]
pub(super) struct Bytes<'a>(pub &'a [u8]);

impl<'a> Bytes<'a> {
    pub fn u8(self, at: usize) -> Option<u8> {
        self.0.get(at).copied()
    }

    pub fn u16(self, at: usize) -> Option<u16> {
        Some(u16::from_be_bytes(self.0.get(at..at.checked_add(2)?)?.try_into().ok()?))
    }

    pub fn i16(self, at: usize) -> Option<i16> {
        self.u16(at).map(|value| value as i16)
    }

    pub fn u32(self, at: usize) -> Option<u32> {
        Some(u32::from_be_bytes(self.0.get(at..at.checked_add(4)?)?.try_into().ok()?))
    }

    /// An offset of four bytes.
    pub fn offset(self, at: usize) -> Option<usize> {
        self.u32(at).map(|value| value as usize)
    }

    pub fn from(self, start: usize) -> Option<Bytes<'a>> {
        self.0.get(start..).map(Bytes)
    }

    pub fn part(self, start: usize, length: usize) -> Option<Bytes<'a>> {
        self.0.get(start..start.checked_add(length)?).map(Bytes)
    }
}
