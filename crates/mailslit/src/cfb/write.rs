//! Writing a compound file of version 3: sectors of 512 bytes, short streams in the mini stream.

use super::tree::{compare, link, Node};
use super::{END_OF_CHAIN, MINI_SECTOR};
use crate::{Error, Result};
use alloc::vec::Vec;

const SECTOR: usize = 512;
const PER_SECTOR: usize = SECTOR / 4;
const MINI_CUTOFF: usize = 4096;
const FREE: u32 = 0xFFFF_FFFF;
const FAT_SECTOR: u32 = 0xFFFF_FFFD;
const LIST_SECTOR: u32 = 0xFFFF_FFFC;
/// Table sectors that the header has room for.
const IN_HEADER: usize = 109;
/// Files of version 3 end before 2 GiB ([MS-CFB] 2.6.1 and 2.9).
const MOST_BYTES: usize = 0x7FFF_0000;
const MOST_UNITS: usize = 31;

/// An entry of the file to be written.
#[derive(Debug, Clone, Default)]
pub struct NewEntry<'a> {
    /// Its name, at most 31 UTF-16 units, without `/`, `\`, `:` and `!`. The root has its own.
    pub name: &'a str,
    /// The place of its storage in the list. The storage comes first; the first of all is the root.
    pub parent: usize,
    /// The bytes of a stream; `None` for a storage.
    pub data: Option<&'a [u8]>,
    /// The class of the object that a storage holds.
    pub class_id: [u8; 16],
    /// Bits whose meaning belongs to the program that reads the file.
    pub state_bits: u32,
    /// When a storage was made, in steps of 100 ns since 1601; 0 for unknown.
    pub created: u64,
    /// When it was changed last.
    pub modified: u64,
}

/// The sectors after the header, and the table that links them.
#[derive(Default)]
struct Sectors {
    bytes: Vec<u8>,
    table: Vec<u32>,
}

impl Sectors {
    /// Adds a stream and returns its first sector.
    fn add(&mut self, data: &[u8], size: usize) -> u32 {
        if data.is_empty() {
            return END_OF_CHAIN;
        }
        let first = self.table.len() as u32;
        self.bytes.extend_from_slice(data);
        self.bytes.resize(self.bytes.len().next_multiple_of(size), 0);
        let last = (self.bytes.len() / size) as u32;
        self.table.extend(first + 1..last);
        self.table.push(END_OF_CHAIN);
        first
    }
}

/// The bytes of a compound file with these entries, of which the first is the root.
///
/// # Errors
/// When a name is not allowed or there twice, when an entry is in no storage that comes before it, or
/// when the file would have 2 GiB or more.
pub fn write(entries: &[NewEntry<'_>]) -> Result<Vec<u8>> {
    let sum = entries
        .iter()
        .filter_map(|e| e.data)
        .fold(0_usize, |sum, data| sum.saturating_add(data.len()).saturating_add(SECTOR));
    if sum.saturating_add(entries.len().saturating_mul(2 * SECTOR)) > MOST_BYTES {
        return Err(Error::LimitExceeded("bytes for one compound file"));
    }
    let names: Vec<Vec<u16>> = entries.iter().map(|e| e.name.encode_utf16().collect()).collect();
    let nodes = tree(entries, &names)?;

    let (mut large, mut mini) = (Sectors::default(), Sectors::default());
    let starts: Vec<u32> = entries
        .iter()
        .map(|entry| match entry.data {
            None => 0,
            Some(data) if data.len() < MINI_CUTOFF => mini.add(data, MINI_SECTOR),
            Some(data) => large.add(data, SECTOR),
        })
        .collect();
    let mini_start = large.add(&mini.bytes, SECTOR);
    let mut directory = Vec::with_capacity(entries.len() * 128);
    for (i, entry) in entries.iter().enumerate() {
        let size = entry.data.map_or(0, <[u8]>::len);
        let (start, size) = if i == 0 { (mini_start, mini.bytes.len()) } else { (starts[i], size) };
        push_entry(&mut directory, &names[i], entry, i == 0, nodes[i], start, size);
    }
    while directory.len() % SECTOR != 0 {
        // An entry that is not in use has no name and no links.
        directory.extend([0; 68]);
        directory.extend([0xFF; 12]);
        directory.extend([0; 48]);
    }
    let directory = large.add(&directory, SECTOR);
    let mini_table_len = mini.table.len().div_ceil(PER_SECTOR);
    mini.table.resize(mini_table_len * PER_SECTOR, FREE);
    let mini_table: Vec<u8> = mini.table.iter().flat_map(|n| n.to_le_bytes()).collect();
    let mini_table = large.add(&mini_table, SECTOR);
    Ok(finish(large, directory, mini_table, mini_table_len as u32))
}

/// Checks names and places, and links the children of every storage.
fn tree(entries: &[NewEntry<'_>], names: &[Vec<u16>]) -> Result<Vec<Node>> {
    if entries.first().is_none_or(|root| root.data.is_some()) {
        return Err(Error::BadContainer("no root entry"));
    }
    let mut order: Vec<u32> = (1..entries.len() as u32).collect();
    for &at in &order {
        let at = at as usize;
        let parent = entries[at].parent;
        if parent >= at || entries[parent].data.is_some() {
            return Err(Error::BadContainer("an entry in no storage"));
        }
        if !(1..=MOST_UNITS).contains(&names[at].len())
            || entries[at].name.contains(['/', '\\', ':', '!', '\0'])
        {
            return Err(Error::BadContainer("a name that is not allowed"));
        }
    }
    let in_order = |a: u32, b: u32| {
        let (a, b) = (a as usize, b as usize);
        entries[a].parent.cmp(&entries[b].parent).then_with(|| compare(&names[a], &names[b]))
    };
    order.sort_unstable_by(|&a, &b| in_order(a, b));
    if order.windows(2).any(|pair| in_order(pair[0], pair[1]).is_eq()) {
        return Err(Error::BadContainer("a name that is there twice"));
    }
    let mut nodes = alloc::vec![Node::ALONE; entries.len()];
    for children in
        order.chunk_by(|&a, &b| entries[a as usize].parent == entries[b as usize].parent)
    {
        let top = link(children, &mut nodes);
        nodes[entries[children[0] as usize].parent].child = top;
    }
    Ok(nodes)
}

fn push_entry(
    out: &mut Vec<u8>,
    name: &[u16],
    entry: &NewEntry<'_>,
    root: bool,
    node: Node,
    start: u32,
    size: usize,
) {
    let root_name: Vec<u16> = "Root Entry".encode_utf16().collect();
    let name = if root { &root_name } else { name };
    let from = out.len();
    out.extend(name.iter().flat_map(|unit| unit.to_le_bytes()));
    out.resize(from + 64, 0);
    out.extend((name.len() as u16 * 2 + 2).to_le_bytes());
    out.push(if root { 5 } else { 1 + u8::from(entry.data.is_some()) });
    out.push(u8::from(node.black));
    for link in [node.left, node.right, node.child] {
        out.extend(link.to_le_bytes());
    }
    out.extend(entry.class_id);
    out.extend(entry.state_bits.to_le_bytes());
    out.extend(entry.created.to_le_bytes());
    out.extend(entry.modified.to_le_bytes());
    out.extend(start.to_le_bytes());
    out.extend((size as u64).to_le_bytes());
}

/// Puts the allocation table behind the sectors and the header before them.
fn finish(mut sectors: Sectors, directory: u32, mini_table: u32, mini_table_len: u32) -> Vec<u8> {
    let used = sectors.table.len();
    let (mut tables, mut lists) = (0, 0);
    // The table has to describe its own sectors too, so its length settles after a few rounds.
    loop {
        let needed = (used + tables + lists).div_ceil(PER_SECTOR);
        let list = needed.saturating_sub(IN_HEADER).div_ceil(PER_SECTOR - 1);
        if (needed, list) == (tables, lists) {
            break;
        }
        (tables, lists) = (needed, list);
    }
    let first_list = (used + tables) as u32;
    sectors.table.resize(used + tables, FAT_SECTOR);
    sectors.table.resize(used + tables + lists, LIST_SECTOR);
    sectors.table.resize(tables * PER_SECTOR, FREE);

    let mut list: Vec<u32> = (used as u32..first_list).collect();
    list.resize(IN_HEADER + lists * (PER_SECTOR - 1), FREE);
    let (in_header, further) = list.split_at(IN_HEADER);

    let mut out = Vec::with_capacity(SECTOR * (1 + used + tables + lists));
    out.extend([0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]);
    out.extend([0; 16]);
    for short in [0x3E_u16, 3, 0xFFFE, 9, 6, 0, 0, 0] {
        out.extend(short.to_le_bytes());
    }
    let first_list_or_none = if lists == 0 { END_OF_CHAIN } else { first_list };
    for long in [0, tables as u32, directory, 0, MINI_CUTOFF as u32, mini_table, mini_table_len] {
        out.extend(long.to_le_bytes());
    }
    for long in [first_list_or_none, lists as u32].iter().chain(in_header) {
        out.extend(long.to_le_bytes());
    }
    out.append(&mut sectors.bytes);
    out.extend(sectors.table.iter().flat_map(|n| n.to_le_bytes()));
    for (i, part) in further.chunks(PER_SECTOR - 1).enumerate() {
        out.extend(part.iter().flat_map(|n| n.to_le_bytes()));
        let next = if i + 1 == lists { END_OF_CHAIN } else { first_list + i as u32 + 1 };
        out.extend(next.to_le_bytes());
    }
    out
}
