//! The first 512 bytes ([MS-CFB] 2.2) and the list of table sectors that starts there (2.5).

use super::{END_OF_CHAIN, MAX_REGULAR_SECTOR};
use crate::bytes::{u16_at, u32_at};
use crate::{Error, Result};
use alloc::vec::Vec;

const SIGNATURE: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
const SIZE: usize = 512;
/// Where the header keeps the first 109 table sectors.
const TABLE_LIST: usize = 76;
const TABLE_LIST_LEN: usize = 109;

#[derive(Debug, Clone)]
pub(super) struct Header {
    pub sector_size: usize,
    file_len: usize,
    /// Only the lower half of a size counts in version 3 (2.6.1).
    pub wide_sizes: bool,
    pub first_directory_sector: u32,
    pub first_mini_fat_sector: u32,
    /// Streams below this size live in the mini stream.
    pub mini_cutoff: u64,
    fat_sector_count: usize,
    first_list_sector: u32,
}

impl Header {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if !bytes.starts_with(&SIGNATURE) {
            return Err(Error::NotACompoundFile);
        }
        if bytes.len() < SIZE {
            return Err(Error::Truncated);
        }
        let word = |at| u16_at(bytes, at).ok_or(Error::Truncated);
        let long = |at| u32_at(bytes, at).ok_or(Error::Truncated);
        let sector_size = match word(30)? {
            9 => 512,
            12 => 4096,
            _ => return Err(Error::BadContainer("sector size")),
        };
        if word(32)? != 6 {
            return Err(Error::BadContainer("mini sector size"));
        }
        Ok(Self {
            sector_size,
            file_len: bytes.len(),
            wide_sizes: word(26)? >= 4,
            first_directory_sector: long(48)?,
            first_mini_fat_sector: long(60)?,
            mini_cutoff: u64::from(long(56)?),
            fat_sector_count: long(44)? as usize,
            first_list_sector: long(68)?,
        })
    }

    /// Where a sector starts, which is always inside the file. The header takes the place of the sector before number 0.
    pub fn offset_of(&self, sector: u32) -> Result<usize> {
        if sector >= MAX_REGULAR_SECTOR {
            return Err(Error::BadContainer("sector number"));
        }
        (sector as usize)
            .checked_add(1)
            .and_then(|n| n.checked_mul(self.sector_size))
            .filter(|&at| at < self.file_len)
            .ok_or(Error::Truncated)
    }

    /// The sectors of the file allocation table, in order.
    pub fn fat_sectors(&self, bytes: &[u8]) -> Result<Vec<u32>> {
        let most = bytes.len() / self.sector_size + 1;
        if self.fat_sector_count > most {
            return Err(Error::Truncated);
        }
        let mut out = Vec::with_capacity(self.fat_sector_count);
        self.take_list(bytes, TABLE_LIST, TABLE_LIST_LEN, &mut out)?;
        let per_sector = self.sector_size / 4 - 1;
        let mut list = self.first_list_sector;
        let mut visited = 0;
        while list < MAX_REGULAR_SECTOR && out.len() < self.fat_sector_count {
            visited += 1;
            if visited > most {
                return Err(Error::EndlessChain);
            }
            let at = self.offset_of(list)?;
            self.take_list(bytes, at, per_sector, &mut out)?;
            list = u32_at(bytes, at + per_sector * 4).unwrap_or(END_OF_CHAIN);
        }
        Ok(out)
    }

    fn take_list(&self, bytes: &[u8], at: usize, len: usize, out: &mut Vec<u32>) -> Result<()> {
        for i in 0..len {
            if out.len() == self.fat_sector_count {
                break;
            }
            let sector = u32_at(bytes, at + i * 4).ok_or(Error::Truncated)?;
            if sector < MAX_REGULAR_SECTOR {
                out.push(sector);
            }
        }
        Ok(())
    }
}
