//! Which encoding the texts of a message have ([MS-OXMSG] 2.1.3).

use super::{ids, Properties};
use crate::cfb::{Container, EntryId};

/// `STORE_UNICODE_OK` in `PidTagStoreSupportMask`.
const UNICODE_OK: i32 = 0x0004_0000;
/// ISO 8859-15, for a message that names no code page.
const UNNAMED: u32 = 28605;

/// How a message stores its texts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StringEncoding {
    /// UTF-16.
    Unicode,
    /// A code page, which this library may not know.
    CodePage(u32),
}

impl StringEncoding {
    /// What the properties of a message say, or its class when they say nothing.
    pub fn of<B: AsRef<[u8]>>(file: &Container<B>, storage: EntryId, props: &Properties) -> Self {
        let unicode = match props.i32(ids::STORE_SUPPORT_MASK) {
            Some(mask) => mask & UNICODE_OK != 0,
            None => file.find(storage, "__substg1.0_001A001F").is_some(),
        };
        if unicode {
            return Self::Unicode;
        }
        Self::CodePage(props.i32(ids::MESSAGE_CODEPAGE).map_or(UNNAMED, |page| page as u32))
    }
}
