//! Messages: what [MS-OXMSG] puts into the container.

pub mod compose;
mod encoding;
pub mod header;
pub mod ids;
mod message;
mod named;
mod parts;
mod properties;
mod value;

pub use encoding::StringEncoding;
pub use message::Message;
pub use named::{NamedProperties, PropertyName, PropertyNameKind};
pub use parts::{Attachment, Recipient, Role};
pub use properties::{Owner, Properties, Property};
pub use value::{FileTime, Guid, Value};

use crate::cfb::{Container, EntryId};
use crate::{Limits, Result};

/// An open `.msg` file.
///
/// `B` is whatever holds the bytes: a `Vec<u8>`, a `&[u8]`, a memory map.
#[derive(Debug)]
pub struct MessageFile<B> {
    container: Container<B>,
    limits: Limits,
}

impl<B: AsRef<[u8]>> MessageFile<B> {
    /// Opens a file that is already in memory. Reads the directory, and nothing else yet.
    ///
    /// # Errors
    /// When the bytes are no compound file, or a damaged one.
    pub fn open(bytes: B, limits: &Limits) -> Result<Self> {
        Ok(Self { container: Container::open(bytes, limits)?, limits: *limits })
    }

    /// The message that the file is.
    ///
    /// # Errors
    /// When the compound file holds something else.
    pub fn message(&self) -> Result<Message<'_, B>> {
        Message::read(self, EntryId::ROOT, 0)
    }

    /// The names of the properties with numbers from 0x8000 on.
    ///
    /// # Errors
    /// When one of their streams is damaged.
    pub fn named_properties(&self) -> Result<NamedProperties> {
        NamedProperties::read(&self.container)
    }

    /// The compound file underneath.
    pub fn container(&self) -> &Container<B> {
        &self.container
    }
}
