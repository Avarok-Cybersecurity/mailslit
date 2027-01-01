//! The property stream of a storage ([MS-OXMSG] 2.4) and the streams beside it.

use super::value::{fixed, ptyp, width, Value};
use crate::bytes::{array_at, u32_at};
use crate::cfb::{Container, EntryId};
use crate::{CodePage, Result};
use alloc::borrow::Cow;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

const STREAM: &str = "__properties_version1.0";
const ENTRY: usize = 16;

/// One entry of a property stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Property {
    /// Which property.
    pub id: u16,
    /// Of which type ([MS-OXCDATA] 2.11.1).
    pub kind: u16,
    /// `PROPATTR_*`: required, readable, writable.
    pub flags: u32,
    /// The value, or for a longer one its size.
    pub raw: [u8; 8],
}

impl Property {
    fn parse(raw: &[u8]) -> Option<Self> {
        let tag = u32_at(raw, 0)?;
        let (id, kind) = ((tag >> 16) as u16, tag as u16);
        Some(Self { id, kind, flags: u32_at(raw, 4)?, raw: array_at(raw, 8)? })
    }

    /// The value, when it fits into the entry itself.
    pub fn fixed(&self) -> Option<Value> {
        if self.kind == ptyp::GUID {
            None
        } else {
            fixed(self.kind, &self.raw)
        }
    }
}

/// The properties of one storage.
#[derive(Debug, Clone)]
pub struct Properties {
    storage: EntryId,
    header: Vec<u8>,
    entries: Vec<Property>,
}

/// How long the header of the property stream is, by what the storage is.
#[derive(Debug, Clone, Copy)]
pub enum Owner {
    /// The message that the file is.
    TopLevel,
    /// A message attached to another.
    Embedded,
    /// Anything else.
    RecipientOrAttachment,
}

impl Properties {
    /// Reads them. `None` when the storage has no property stream.
    ///
    /// # Errors
    /// When the stream is damaged.
    pub fn read<B: AsRef<[u8]>>(
        file: &Container<B>,
        storage: EntryId,
        owner: Owner,
    ) -> Result<Option<Self>> {
        let Some(id) = file.find(storage, STREAM) else { return Ok(None) };
        let bytes = file.stream(id)?;
        let header = match owner {
            Owner::TopLevel => 32,
            Owner::Embedded => 24,
            Owner::RecipientOrAttachment => 8,
        };
        let (header, rest) = bytes.split_at(bytes.len().min(header));
        let entries = rest.chunks_exact(ENTRY).filter_map(Property::parse).collect();
        Ok(Some(Self { storage, header: header.to_vec(), entries }))
    }

    pub(super) fn empty(storage: EntryId) -> Self {
        Self { storage, header: Vec::new(), entries: Vec::new() }
    }

    /// The storage they belong to.
    pub fn storage(&self) -> EntryId {
        self.storage
    }

    /// What precedes the entries: reserved bytes, and for a message its counters.
    pub fn header(&self) -> &[u8] {
        &self.header
    }

    /// Every entry, in the order of the file.
    pub fn entries(&self) -> &[Property] {
        &self.entries
    }

    /// The first entry with this number, whatever its type.
    pub fn get(&self, id: u16) -> Option<&Property> {
        self.entries.iter().find(|p| p.id == id)
    }

    /// The value of a property that fits into its entry.
    pub fn fixed(&self, id: u16) -> Option<Value> {
        self.entries.iter().filter(|p| p.id == id).find_map(Property::fixed)
    }

    /// A 32-bit number.
    pub fn i32(&self, id: u16) -> Option<i32> {
        match self.fixed(id)? {
            Value::I32(n) => Some(n),
            _ => None,
        }
    }

    /// A yes or no.
    pub fn bool(&self, id: u16) -> Option<bool> {
        match self.fixed(id)? {
            Value::Bool(b) => Some(b),
            _ => None,
        }
    }

    /// A point in time.
    pub fn time(&self, id: u16) -> Option<super::FileTime> {
        match self.fixed(id)? {
            Value::Time(t) => Some(t),
            _ => None,
        }
    }

    /// The bytes of `PtypBinary`; the stream decides, whatever the entries say.
    ///
    /// # Errors
    /// When the stream is damaged.
    pub fn binary<'f, B: AsRef<[u8]>>(
        &self,
        file: &'f Container<B>,
        id: u16,
    ) -> Result<Option<Cow<'f, [u8]>>> {
        self.stream(file, id, ptyp::BINARY, None)
    }

    /// A text, as `PtypString` or `PtypString8`, whichever the message uses.
    ///
    /// # Errors
    /// When the stream is damaged.
    pub fn text<B: AsRef<[u8]>>(
        &self,
        file: &Container<B>,
        id: u16,
        page: CodePage,
    ) -> Result<Option<String>> {
        let kind = if page == CodePage::UTF_16 { ptyp::STRING } else { ptyp::STRING8 };
        Ok(self.stream(file, id, kind, None)?.map(|raw| page.decode_lossy(&raw).into_owned()))
    }

    /// The value of an entry, whatever its type. `None` for one without its stream, for embedded
    /// objects, and for types this library does not know.
    ///
    /// # Errors
    /// When a stream is damaged.
    pub fn value<B: AsRef<[u8]>>(
        &self,
        file: &Container<B>,
        property: &Property,
        page: CodePage,
    ) -> Result<Option<Value>> {
        let (id, kind) = (property.id, property.kind);
        if let Some(value) = property.fixed() {
            return Ok(Some(value));
        }
        if kind == ptyp::OBJECT {
            return Ok(None);
        }
        let Some(raw) = self.stream(file, id, kind, None)? else { return Ok(None) };
        let single = kind & !ptyp::MULTIPLE;
        if kind & ptyp::MULTIPLE == 0 {
            return Ok(variable(kind, &raw, page));
        }
        if let Some(width) = width(single) {
            let values = raw.chunks_exact(width).filter_map(|one| fixed(single, one)).collect();
            return Ok(Some(Value::Multiple(values)));
        }
        // The stream holds the lengths; how many there are is how many values there are.
        let count = raw.len() / if single == ptyp::BINARY { 8 } else { 4 };
        let mut values = Vec::new();
        for index in 0..count {
            let Some(one) = self.stream(file, id, kind, Some(index))? else { break };
            values.extend(variable(single, &one, page));
        }
        Ok(Some(Value::Multiple(values)))
    }

    fn stream<'f, B: AsRef<[u8]>>(
        &self,
        file: &'f Container<B>,
        id: u16,
        kind: u16,
        index: Option<usize>,
    ) -> Result<Option<Cow<'f, [u8]>>> {
        let name = match index {
            None => format!("__substg1.0_{id:04X}{kind:04X}"),
            Some(index) => format!("__substg1.0_{id:04X}{kind:04X}-{index:08X}"),
        };
        file.find(self.storage, &name).map(|id| file.stream(id)).transpose()
    }
}

fn variable(kind: u16, raw: &[u8], page: CodePage) -> Option<Value> {
    Some(match kind {
        ptyp::STRING => Value::Text(CodePage::UTF_16.decode_lossy(raw).into_owned()),
        ptyp::STRING8 => Value::Text(page.decode_lossy(raw).into_owned()),
        ptyp::BINARY => Value::Binary(raw.to_vec()),
        _ => return fixed(kind, raw),
    })
}
