//! The compound file that holds a message ([MS-CFB]): a small file system inside one file.
//!
//! Opening reads the header and the directory. Streams are read when asked for. Nothing is copied
//! that lies in one piece, and no size in the file is believed before it has been compared with the
//! length of the file.

mod directory;
mod header;
mod stream;
mod tree;
mod write;

use crate::bytes::u32_at;
use crate::{Error, Limits, Result};
use alloc::vec::Vec;
pub use directory::{Entry, EntryKind};
use header::Header;
pub use write::{write, NewEntry};

/// Sector numbers from here on have a special meaning.
const MAX_REGULAR_SECTOR: u32 = 0xFFFF_FFFA;
const END_OF_CHAIN: u32 = 0xFFFF_FFFE;
const MINI_SECTOR: usize = 64;
/// How many times as long as the file all streams together may be.
const OVERLAP: u64 = 4;

/// The number of an [`Entry`] in its container.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntryId(pub(crate) u32);

impl EntryId {
    /// The root storage.
    pub const ROOT: Self = Self(0);

    /// Its place in the directory.
    pub fn number(self) -> u32 {
        self.0
    }
}

/// An opened compound file.
#[derive(Debug, Clone)]
pub struct Container<B> {
    bytes: B,
    header: Header,
    /// The sectors that hold the file allocation table.
    fat: Vec<u32>,
    /// The sectors that hold the table of the mini stream.
    mini_fat: Vec<u32>,
    /// The sectors that hold the mini stream.
    mini_stream: Vec<u32>,
    entries: Vec<Entry>,
}

impl<B: AsRef<[u8]>> Container<B> {
    /// Reads the header, the tables and the directory.
    ///
    /// # Errors
    /// When the bytes are no compound file, when it is damaged, or when it exceeds `limits`.
    pub fn open(bytes: B, limits: &Limits) -> Result<Self> {
        let header = Header::parse(bytes.as_ref())?;
        let fat = header.fat_sectors(bytes.as_ref())?;
        let empty = Vec::new();
        let mut it = Self {
            bytes,
            header,
            fat,
            mini_fat: empty.clone(),
            mini_stream: empty,
            entries: Vec::new(),
        };
        let directory = it.chain(it.header.first_directory_sector)?;
        it.entries = directory::read(&it, &directory, limits)?;
        it.refuse_shared_streams()?;
        it.mini_fat = it.chain(it.header.first_mini_fat_sector)?;
        // A root without a mini stream says so with a start sector that is no sector.
        let root = &it.entries[0];
        it.mini_stream = if root.size == 0 { Vec::new() } else { it.chain(root.start)? };
        Ok(it)
    }

    /// Streams do not share sectors, so together they are no longer than the file. Without this check
    /// a small file could claim the same megabytes for thousands of streams. Writers that round
    /// sizes up, and files that were cut, stay far below the limit.
    fn refuse_shared_streams(&self) -> Result<()> {
        let sizes = self.entries.iter().filter(|e| e.kind == EntryKind::Stream).map(|e| e.size);
        let sum = sizes.fold(0_u64, u64::saturating_add);
        if sum > (self.bytes().len() as u64).saturating_mul(OVERLAP) {
            return Err(Error::LimitExceeded("bytes in streams, which the file is too short for"));
        }
        Ok(())
    }

    /// The bytes of the whole file.
    pub fn bytes(&self) -> &[u8] {
        self.bytes.as_ref()
    }

    /// Every entry, the root first.
    pub fn entries(&self) -> impl Iterator<Item = (EntryId, &Entry)> {
        self.entries.iter().enumerate().map(|(i, e)| (EntryId(i as u32), e))
    }

    /// The entry at a place in the directory; `None` when the directory is shorter.
    pub fn entry_id(&self, number: u32) -> Option<EntryId> {
        ((number as usize) < self.entries.len()).then_some(EntryId(number))
    }

    /// One entry.
    ///
    /// # Panics
    /// When the number comes from another container with more entries.
    pub fn entry(&self, id: EntryId) -> &Entry {
        &self.entries[id.0 as usize]
    }

    /// The entry called `name` directly below `storage`. Capitals and small letters are equal.
    pub fn find(&self, storage: EntryId, name: &str) -> Option<EntryId> {
        let children = &self.entry(storage).children;
        let at =
            children.binary_search_by(|&c| directory::compare(&self.entry(c).name, name)).ok()?;
        Some(children[at])
    }

    /// The sector after `sector` in its chain.
    fn next(&self, table: &[u32], sector: u32) -> Result<u32> {
        let per_sector = self.header.sector_size / 4;
        let index = sector as usize;
        let table_sector = *table.get(index / per_sector).ok_or(Error::Truncated)?;
        let at = self.header.offset_of(table_sector)? + (index % per_sector) * 4;
        u32_at(self.bytes(), at).ok_or(Error::Truncated)
    }

    /// All sectors of the chain that starts at `first`.
    fn chain(&self, first: u32) -> Result<Vec<u32>> {
        let most = self.bytes().len() / self.header.sector_size + 1;
        let mut out = Vec::new();
        let mut sector = first;
        while sector < MAX_REGULAR_SECTOR {
            if out.len() >= most {
                return Err(Error::EndlessChain);
            }
            out.push(sector);
            sector = self.next(&self.fat, sector)?;
        }
        // Writers end a chain with END_OF_CHAIN; an empty one may also start with "free".
        if sector != END_OF_CHAIN && !out.is_empty() {
            return Err(Error::BadContainer("a chain ends in a sector that is not its own"));
        }
        Ok(out)
    }
}
