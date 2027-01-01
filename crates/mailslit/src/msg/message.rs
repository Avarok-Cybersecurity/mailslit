//! One message: who, when, about what, and the bodies.

use super::properties::Owner;
use super::{compose, header, ids, Attachment, FileTime, MessageFile, Properties, Recipient};
use super::{Role, StringEncoding};
use crate::cfb::EntryId;
use crate::rtf::{decompress, unwrap, Wrapped};
use crate::{CodePage, Error, Result};
use alloc::borrow::Cow;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// Bits of `PidTagMessageFlags`.
const READ: i32 = 1;
const UNSENT: i32 = 8;

/// A message of a file: the one that the file is, or one attached to it.
#[derive(Debug, Clone)]
pub struct Message<'f, B> {
    pub(super) file: &'f MessageFile<B>,
    props: Properties,
    page: CodePage,
    depth: usize,
}

impl<'f, B: AsRef<[u8]>> Message<'f, B> {
    pub(super) fn read(file: &'f MessageFile<B>, storage: EntryId, depth: usize) -> Result<Self> {
        if depth > file.limits.embedded_depth {
            return Err(Error::LimitExceeded("messages inside messages"));
        }
        let owner = if depth == 0 { Owner::TopLevel } else { Owner::Embedded };
        let props = Properties::read(&file.container, storage, owner)?.ok_or(Error::NotAMessage)?;
        let page = match StringEncoding::of(&file.container, storage, &props) {
            StringEncoding::Unicode => CodePage::UTF_16,
            StringEncoding::CodePage(n) => {
                CodePage::from_number(n).ok_or(Error::UnknownCodePage(n))?
            }
        };
        let message = Self { file, props, page, depth };
        if message.class()?.is_empty() {
            return Err(Error::NotAMessage);
        }
        Ok(message)
    }

    /// Everything the message says about itself.
    pub fn properties(&self) -> &Properties {
        &self.props
    }

    /// How its texts are stored.
    pub fn code_page(&self) -> CodePage {
        self.page
    }

    /// A text property.
    ///
    /// # Errors
    /// When its stream is damaged, as for every other function here.
    pub fn text(&self, id: u16) -> Result<Option<String>> {
        self.props.text(&self.file.container, id, self.page)
    }

    /// What kind of item it is: `IPM.Note` for a mail.
    pub fn class(&self) -> Result<String> {
        Ok(self.text(ids::MESSAGE_CLASS)?.unwrap_or_default())
    }

    /// The subject, with its prefix.
    pub fn subject(&self) -> Result<Option<String>> {
        self.text(ids::SUBJECT)
    }

    /// The internet headers, as they arrived.
    pub fn headers(&self) -> Result<Option<String>> {
        self.text(ids::TRANSPORT_MESSAGE_HEADERS)
    }

    /// The sender: `Name <address>`, or what there is of it.
    pub fn sender(&self) -> Result<Option<String>> {
        let (name, address) = (self.text(ids::SENDER_NAME)?, self.text(ids::SENDER_SMTP_ADDRESS)?);
        Ok(compose::sender(
            self.headers()?.as_deref(),
            name.as_deref(),
            address.as_deref(),
            &decode,
        ))
    }

    /// The addressees of one kind in one line, separated by semicolons.
    pub fn addressees(&self, role: Role) -> Result<Option<String>> {
        let recipients = self.recipients()?;
        let name = match role {
            Role::To => "To",
            Role::Cc => "Cc",
            Role::Bcc => "Bcc",
            Role::Originator => return self.sender(),
        };
        let lines = recipients.iter().filter(|r| r.role() == Some(role)).map(|r| format!("{r}"));
        Ok(compose::addressees(self.headers()?.as_deref(), name, ";", &decode, lines))
    }

    /// Everyone the message names as a recipient, in the order of the file.
    pub fn recipients(&self) -> Result<Vec<Recipient>> {
        self.numbered("__recip_version1.0_#").map(|id| Recipient::read(self, id)).collect()
    }

    /// What is attached, in the order of the file.
    pub fn attachments(&self) -> Result<Vec<Attachment<'f, B>>> {
        self.numbered("__attach_version1.0_#")
            .map(|id| Attachment::read(self.file, id, self.page, self.depth))
            .collect()
    }

    /// Storages that carry a number behind their name, up to the first number that is missing.
    fn numbered(&self, name: &'static str) -> impl Iterator<Item = EntryId> + '_ {
        (0_u32..).map_while(move |n| {
            self.file.container.find(self.props.storage(), &format!("{name}{n:08X}"))
        })
    }

    /// When it was sent; `None` for a draft.
    pub fn sent(&self) -> Option<FileTime> {
        if self.flags() & UNSENT != 0 {
            None
        } else {
            self.props.time(ids::CLIENT_SUBMIT_TIME)
        }
    }

    /// When it was delivered.
    pub fn received(&self) -> Option<FileTime> {
        self.props.time(ids::MESSAGE_DELIVERY_TIME)
    }

    /// Whether it was read.
    pub fn is_read(&self) -> bool {
        self.flags() & READ != 0
    }

    fn flags(&self) -> i32 {
        self.props.i32(ids::MESSAGE_FLAGS).unwrap_or(0)
    }

    /// The `Message-Id` of the headers, else the property.
    pub fn message_id(&self) -> Result<Option<String>> {
        let field = self.headers()?.and_then(|h| header::field(&h, "Message-Id"));
        Ok(match field {
            Some(id) => Some(decode(&id)),
            None => self.text(ids::INTERNET_MESSAGE_ID)?,
        })
    }

    /// The identifier of the message that this one answers.
    pub fn in_reply_to(&self) -> Result<Option<String>> {
        self.text(ids::IN_REPLY_TO_ID)
    }

    /// The plain text: stored as such, or wrapped in the RTF.
    pub fn body(&self) -> Result<Option<String>> {
        if let Some(text) = self.text(ids::BODY)? {
            return Ok(Some(text));
        }
        Ok(match self.unwrapped()? {
            Some(Wrapped::Text(text)) => Some(text),
            _ => None,
        })
    }

    /// The HTML: stored as such, wrapped in the RTF, or made from the plain text. Stored HTML comes
    /// unchanged, in the encoding that it names itself; the others are UTF-8.
    pub fn html(&self) -> Result<Option<Cow<'f, [u8]>>> {
        if let Some(html) = self.props.binary(&self.file.container, ids::HTML)? {
            return Ok(Some(html));
        }
        if let Some(Wrapped::Html(html)) = self.unwrapped()? {
            return Ok(Some(Cow::Owned(html.into_bytes())));
        }
        let text = self.body()?.filter(|text| !text.is_empty());
        Ok(text.map(|text| Cow::Owned(compose::html_from_text(&text).into_bytes())))
    }

    /// The RTF, unpacked.
    pub fn rtf(&self) -> Result<Option<Cow<'f, [u8]>>> {
        Ok(match self.props.binary(&self.file.container, ids::RTF_COMPRESSED)? {
            None => None,
            Some(packed) if packed.is_empty() => None,
            Some(Cow::Borrowed(packed)) => Some(decompress(packed, &self.file.limits)?),
            Some(Cow::Owned(packed)) => {
                Some(Cow::Owned(decompress(&packed, &self.file.limits)?.into_owned()))
            }
        })
    }

    fn unwrapped(&self) -> Result<Option<Wrapped>> {
        match self.rtf()? {
            Some(rtf) => unwrap(&rtf, &self.file.limits),
            None => Ok(None),
        }
    }
}

fn decode(value: &str) -> String {
    header::decode_words(value, &|_, _| None)
}
