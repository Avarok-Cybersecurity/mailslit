//! Named properties: which name stands behind a number from 0x8000 on ([MS-OXMSG] 2.2.3).

use super::value::Guid;
use crate::bytes::{array_at, u32_at};
use crate::cfb::{Container, EntryId};
use crate::{CodePage, Result};
use alloc::string::String;
use alloc::vec::Vec;

const STORAGE: &str = "__nameid_version1.0";
const GUIDS: &str = "__substg1.0_00020102";
const ENTRIES: &str = "__substg1.0_00030102";
const STRINGS: &str = "__substg1.0_00040102";
const FIRST_ID: usize = 0x8000;

const PS_MAPI: Guid = Guid::new(0x0002_0328, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);
const PS_PUBLIC_STRINGS: Guid = Guid::new(0x0002_0329, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]);

/// What tells one named property of a set from another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PropertyNameKind {
    /// A number.
    Number(u32),
    /// A text.
    Text(String),
}

/// The name of a property.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyName {
    /// The number under which the properties of this file know it.
    pub id: u16,
    /// The set it belongs to. `None` when the file names a set that it does not hold.
    pub set: Option<Guid>,
    /// Its name within the set.
    pub name: PropertyNameKind,
}

/// The names of a file, in the order of their numbers.
#[derive(Debug, Clone, Default)]
pub struct NamedProperties(Vec<PropertyName>);

impl NamedProperties {
    /// Reads them from a file; there are none when it has no storage for them.
    ///
    /// # Errors
    /// When one of the streams is damaged.
    pub fn read<B: AsRef<[u8]>>(file: &Container<B>) -> Result<Self> {
        let Some(storage) = file.find(EntryId::ROOT, STORAGE) else { return Ok(Self::default()) };
        let stream = |name| match file.find(storage, name) {
            Some(id) => file.stream(id),
            None => Ok(Default::default()),
        };
        let (guids, entries, strings) = (stream(GUIDS)?, stream(ENTRIES)?, stream(STRINGS)?);
        let name = |(index, raw): (usize, &[u8])| {
            let (which, info) = (u32_at(raw, 0)?, u32_at(raw, 4)?);
            let set = match (info >> 1 & 0x7FFF) as usize {
                0 => None,
                1 => Some(PS_MAPI),
                2 => Some(PS_PUBLIC_STRINGS),
                n => array_at(&guids, (n - 3) * 16).map(Guid),
            };
            let name = if info & 1 == 0 {
                PropertyNameKind::Number(which)
            } else {
                PropertyNameKind::Text(text_at(&strings, which as usize)?)
            };
            let id = u16::try_from(FIRST_ID + index).ok()?;
            Some(PropertyName { id, set, name })
        };
        Ok(Self(entries.chunks_exact(8).enumerate().filter_map(name).collect()))
    }

    /// Every name.
    pub fn iter(&self) -> core::slice::Iter<'_, PropertyName> {
        self.0.iter()
    }

    /// The name behind a number.
    pub fn name(&self, id: u16) -> Option<&PropertyName> {
        self.0.iter().find(|n| n.id == id)
    }

    /// The number of a name.
    pub fn id(&self, set: Guid, name: &PropertyNameKind) -> Option<u16> {
        self.0.iter().find(|n| n.set == Some(set) && n.name == *name).map(|n| n.id)
    }
}

fn text_at(strings: &[u8], at: usize) -> Option<String> {
    let len = u32_at(strings, at)? as usize;
    let start = at + 4;
    let raw = strings.get(start..start.checked_add(len)?)?;
    Some(CodePage::UTF_16.decode_lossy(raw).into_owned())
}
