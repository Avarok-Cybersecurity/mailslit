//! The directory ([MS-CFB] 2.6): 128 bytes per entry, children linked as a binary tree.

use super::{Container, EntryId};
use crate::bytes::{u16_at, u32_at, u64_at};
use crate::{Error, Limits, Result};
use alloc::string::String;
use alloc::vec::Vec;
use core::cmp::Ordering;

const ENTRY_SIZE: usize = 128;
const NAME_SIZE: usize = 64;
/// "No entry here" in the links of the tree.
const NONE: u32 = 0xFFFF_FFFF;

/// What an entry of the directory is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    /// Not in use.
    Free,
    /// A folder.
    Storage,
    /// A file.
    Stream,
    /// The folder that holds everything.
    Root,
}

/// An entry of the directory.
#[derive(Debug, Clone)]
pub struct Entry {
    /// Its name, at most 31 UTF-16 units.
    pub name: String,
    /// What it is.
    pub kind: EntryKind,
    /// How many bytes a stream has, as the directory claims.
    pub size: u64,
    /// What lies directly in this storage, sorted by name.
    pub children: Vec<EntryId>,
    /// The class of the object that a storage holds.
    pub class_id: [u8; 16],
    /// Bits whose meaning belongs to the program that wrote the file.
    pub state_bits: u32,
    /// When a storage was made, in steps of 100 ns since 1601; 0 for unknown.
    pub created: u64,
    /// When it was changed last.
    pub modified: u64,
    pub(super) start: u32,
}

struct Links {
    left: u32,
    right: u32,
    child: u32,
}

/// The order in which children are kept: letters compare without regard to case.
pub(super) fn compare(a: &str, b: &str) -> Ordering {
    a.bytes().map(|c| c.to_ascii_uppercase()).cmp(b.bytes().map(|c| c.to_ascii_uppercase()))
}

pub(super) fn read<B: AsRef<[u8]>>(
    file: &Container<B>,
    sectors: &[u32],
    limits: &Limits,
) -> Result<Vec<Entry>> {
    let per_sector = file.header.sector_size / ENTRY_SIZE;
    if sectors.len().saturating_mul(per_sector) > limits.entries {
        return Err(Error::LimitExceeded("entries in the directory"));
    }
    let mut entries = Vec::with_capacity(sectors.len() * per_sector);
    let mut links = Vec::with_capacity(entries.capacity());
    for &sector in sectors {
        let at = file.header.offset_of(sector)?;
        for i in 0..per_sector {
            let Some(raw) = file.bytes().get(at + i * ENTRY_SIZE..at + (i + 1) * ENTRY_SIZE) else {
                break;
            };
            let (entry, link) = parse(raw, file.header.wide_sizes)?;
            entries.push(entry);
            links.push(link);
        }
    }
    match entries.first() {
        Some(root) if root.kind == EntryKind::Root => {}
        _ => return Err(Error::BadContainer("no root entry")),
    }
    attach_children(&mut entries, &links)?;
    Ok(entries)
}

fn parse(raw: &[u8], wide: bool) -> Result<(Entry, Links)> {
    let long = |at| u32_at(raw, at).ok_or(Error::Truncated);
    let kind = match raw[66] {
        1 => EntryKind::Storage,
        2 => EntryKind::Stream,
        5 => EntryKind::Root,
        _ => EntryKind::Free,
    };
    // The length counts the closing zero and is in bytes.
    let units = usize::from(u16_at(raw, NAME_SIZE).ok_or(Error::Truncated)?).min(NAME_SIZE) / 2;
    let name = if kind == EntryKind::Free {
        String::new()
    } else {
        let units = (0..units).filter_map(|i| u16_at(raw, i * 2)).take_while(|&u| u != 0);
        char::decode_utf16(units).map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER)).collect()
    };
    let size = u64_at(raw, 120).ok_or(Error::Truncated)?;
    let entry = Entry {
        name,
        kind,
        size: if wide { size } else { size & 0xFFFF_FFFF },
        children: Vec::new(),
        class_id: raw[80..96].try_into().map_err(|_| Error::Truncated)?,
        state_bits: long(96)?,
        created: u64_at(raw, 100).ok_or(Error::Truncated)?,
        modified: u64_at(raw, 108).ok_or(Error::Truncated)?,
        start: long(116)?,
    };
    Ok((entry, Links { left: long(68)?, right: long(72)?, child: long(76)? }))
}

/// Walks the tree of every storage once. An entry that turns up twice means a loop.
fn attach_children(entries: &mut [Entry], links: &[Links]) -> Result<()> {
    let mut seen = alloc::vec![false; entries.len()];
    seen[0] = true;
    let mut todo = Vec::new();
    let mut storages = alloc::vec![0_usize];
    while let Some(storage) = storages.pop() {
        let mut children = Vec::new();
        todo.push(links[storage].child);
        while let Some(at) = todo.pop() {
            if at == NONE {
                continue;
            }
            let index = at as usize;
            match seen.get_mut(index) {
                Some(seen) if !*seen => *seen = true,
                Some(_) => return Err(Error::BadContainer("the directory has a loop")),
                None => return Err(Error::BadContainer("a link out of the directory")),
            }
            todo.push(links[index].left);
            todo.push(links[index].right);
            match entries[index].kind {
                EntryKind::Storage => storages.push(index),
                EntryKind::Stream => {}
                EntryKind::Free | EntryKind::Root => continue,
            }
            children.push(EntryId(at));
        }
        children.sort_unstable_by(|a, b| {
            compare(&entries[a.0 as usize].name, &entries[b.0 as usize].name)
        });
        entries[storage].children = children;
    }
    Ok(())
}
