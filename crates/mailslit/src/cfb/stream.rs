//! Reading the bytes of a stream ([MS-CFB] 2.4 and 2.7).

use super::{Container, EntryId, EntryKind, MAX_REGULAR_SECTOR, MINI_SECTOR};
use crate::{Error, Result};
use alloc::borrow::Cow;
use alloc::vec::Vec;

impl<B: AsRef<[u8]>> Container<B> {
    /// The bytes of a stream; borrowed from the file when they lie there in one piece.
    ///
    /// # Errors
    /// When `id` is no stream, or when its chain of sectors is damaged or too short for its size.
    pub fn stream(&self, id: EntryId) -> Result<Cow<'_, [u8]>> {
        let entry = self.entry(id);
        if entry.kind != EntryKind::Stream {
            return Err(Error::BadContainer("a storage where a stream is expected"));
        }
        if entry.size > self.bytes().len() as u64 {
            return Err(Error::Truncated);
        }
        let size = entry.size as usize;
        if size == 0 {
            return Ok(Cow::Borrowed(&[]));
        }
        if entry.size < self.header.mini_cutoff {
            self.gather(entry.start, size, MINI_SECTOR, &self.mini_fat, |s| self.mini_offset(s))
        } else {
            let sector = self.header.sector_size;
            self.gather(entry.start, size, sector, &self.fat, |s| self.header.offset_of(s))
        }
    }

    /// Where a mini sector lies in the file: inside one of the sectors of the mini stream.
    fn mini_offset(&self, sector: u32) -> Result<usize> {
        let per_sector = self.header.sector_size / MINI_SECTOR;
        let index = sector as usize;
        let host = *self.mini_stream.get(index / per_sector).ok_or(Error::Truncated)?;
        Ok(self.header.offset_of(host)? + (index % per_sector) * MINI_SECTOR)
    }

    /// Collects `size` bytes along a chain. Sectors that follow each other are taken as one piece.
    fn gather(
        &self,
        first: u32,
        size: usize,
        unit: usize,
        table: &[u32],
        offset: impl Fn(u32) -> Result<usize>,
    ) -> Result<Cow<'_, [u8]>> {
        let mut out = Vec::new();
        let mut sector = first;
        let mut left = size;
        loop {
            if sector >= MAX_REGULAR_SECTOR {
                return Err(Error::Truncated);
            }
            let start = offset(sector)?;
            let mut len = left.min(unit);
            while len < left {
                sector = self.next(table, sector)?;
                if sector >= MAX_REGULAR_SECTOR || offset(sector)? != start + len {
                    break;
                }
                len += (left - len).min(unit);
            }
            let piece = self.bytes().get(start..start + len).ok_or(Error::Truncated)?;
            left -= len;
            if left == 0 && out.is_empty() {
                return Ok(Cow::Borrowed(piece));
            }
            if out.is_empty() {
                out.reserve_exact(size);
            }
            out.extend_from_slice(piece);
            if left == 0 {
                return Ok(Cow::Owned(out));
            }
        }
    }
}
