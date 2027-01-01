//! What hangs on a message: recipients and attachments.

use super::properties::Owner;
use super::{ids, Message, MessageFile, Properties};
use crate::cfb::{Container, EntryId, EntryKind};
use crate::{CodePage, Result};
use alloc::borrow::Cow;
use alloc::string::String;
use core::fmt;

/// `3701` as an object: an attached message, or data of another program.
const OBJECT: &str = "__substg1.0_3701000D";
const EMBEDDED_MESSAGE: i32 = 5;

/// Why somebody is a recipient.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// The sender.
    Originator,
    /// To
    To,
    /// Cc
    Cc,
    /// Bcc
    Bcc,
}

/// A recipient of a message.
#[derive(Debug, Clone)]
pub struct Recipient {
    /// The name shown for them.
    pub name: Option<String>,
    /// The internet address if there is one, else the one of their own mail system.
    pub address: Option<String>,
    /// `PidTagRecipientType`, with its flags.
    pub kind: i32,
    /// Everything else the file says about them.
    pub properties: Properties,
}

impl Recipient {
    pub(super) fn read<B: AsRef<[u8]>>(message: &Message<'_, B>, storage: EntryId) -> Result<Self> {
        let file = &message.file.container;
        let properties = read(file, storage)?;
        let text = |id| properties.text(file, id, message.code_page());
        let filled = |text: Option<String>| text.filter(|t| !t.is_empty());
        let address = match filled(text(ids::SMTP_ADDRESS)?) {
            Some(address) => Some(address),
            None => filled(text(ids::EMAIL_ADDRESS)?),
        };
        let name = text(ids::DISPLAY_NAME)?;
        let kind = properties.i32(ids::RECIPIENT_TYPE).unwrap_or(0);
        Ok(Self { name, address, kind, properties })
    }

    /// Why they are a recipient; `None` when the file says something unknown.
    pub fn role(&self) -> Option<Role> {
        Some(match self.kind & 0xF {
            0 => Role::Originator,
            1 => Role::To,
            2 => Role::Cc,
            3 => Role::Bcc,
            _ => return None,
        })
    }
}

/// `Name <address>`, or what there is of it.
impl fmt::Display for Recipient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (&self.name, &self.address) {
            (Some(name), Some(address)) => write!(f, "{name} <{address}>"),
            (Some(only), None) | (None, Some(only)) => f.write_str(only),
            (None, None) => Ok(()),
        }
    }
}

/// Recipients and attachments without a property stream count as having no properties.
fn read<B: AsRef<[u8]>>(file: &Container<B>, storage: EntryId) -> Result<Properties> {
    let found = Properties::read(file, storage, Owner::RecipientOrAttachment)?;
    Ok(found.unwrap_or_else(|| Properties::empty(storage)))
}

/// Something attached to a message.
///
/// Names come from whoever wrote the mail. Never use one as a path as it is.
#[derive(Debug, Clone)]
pub struct Attachment<'f, B> {
    file: &'f MessageFile<B>,
    properties: Properties,
    page: CodePage,
    depth: usize,
}

impl<'f, B: AsRef<[u8]>> Attachment<'f, B> {
    pub(super) fn read(
        file: &'f MessageFile<B>,
        storage: EntryId,
        page: CodePage,
        depth: usize,
    ) -> Result<Self> {
        Ok(Self { file, properties: read(&file.container, storage)?, page, depth })
    }

    /// Everything the file says about it.
    pub fn properties(&self) -> &Properties {
        &self.properties
    }

    fn text(&self, id: u16) -> Result<Option<String>> {
        self.properties.text(&self.file.container, id, self.page)
    }

    /// The long name, else the short one.
    pub fn name(&self) -> Result<Option<String>> {
        match self.text(ids::ATTACH_LONG_FILENAME)?.filter(|name| !name.is_empty()) {
            Some(name) => Ok(Some(name)),
            None => self.text(ids::ATTACH_FILENAME),
        }
    }

    /// The name shown for it.
    pub fn display_name(&self) -> Result<Option<String>> {
        self.text(ids::DISPLAY_NAME)
    }

    /// The type that the sender gave it, such as `image/png`.
    pub fn mime_type(&self) -> Result<Option<String>> {
        self.text(ids::ATTACH_MIME_TAG)
    }

    /// By what name `cid:` links in the HTML refer to it.
    pub fn content_id(&self) -> Result<Option<String>> {
        self.text(ids::ATTACH_CONTENT_ID)
    }

    /// Whether Outlook leaves it out of the list of attachments.
    pub fn is_hidden(&self) -> bool {
        self.properties.bool(ids::ATTACHMENT_HIDDEN).unwrap_or(false)
    }

    /// The bytes; `None` for a message, for an object, and when only a link was sent.
    pub fn data(&self) -> Result<Option<Cow<'f, [u8]>>> {
        self.properties.binary(&self.file.container, ids::ATTACH_DATA)
    }

    /// The message, when it is one.
    pub fn message(&self) -> Result<Option<Message<'f, B>>> {
        let file = &self.file.container;
        let method = self.properties.i32(ids::ATTACH_METHOD).unwrap_or(EMBEDDED_MESSAGE);
        match file.find(self.properties.storage(), OBJECT) {
            Some(id) if method == EMBEDDED_MESSAGE && file.entry(id).kind == EntryKind::Storage => {
                Message::read(self.file, id, self.depth + 1).map(Some)
            }
            _ => Ok(None),
        }
    }
}
