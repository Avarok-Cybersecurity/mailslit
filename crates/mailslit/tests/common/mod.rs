//! Reads everything that the library can read from a file. The tests and the fuzz targets share it.

use mailslit::msg::{Attachment, Message, MessageFile, Role};
use mailslit::{Limits, Result};

/// Opens `bytes` and asks for everything. Returns how many bytes of results there were.
pub fn read_file(bytes: &[u8], limits: &Limits) -> Result<usize> {
    let file = MessageFile::open(bytes, limits)?;
    let mut total = 0;
    for (id, entry) in file.container().entries() {
        total += entry.name.len() + file.container().stream(id).map_or(0, |s| s.len());
    }
    total += file.named_properties().map_or(0, |names| names.iter().count());
    Ok(total + read_message(&file.message()?))
}

/// Errors of single parts are fine; a panic is not.
fn read_message(message: &Message<'_, &[u8]>) -> usize {
    let text = |found: Result<Option<String>>| found.ok().flatten().map_or(0, |t| t.len());
    let mut total = text(message.subject()) + text(message.sender()) + text(message.headers());
    for role in [Role::Originator, Role::To, Role::Cc, Role::Bcc] {
        total += text(message.addressees(role));
    }
    total += text(message.message_id()) + text(message.in_reply_to()) + text(message.body());
    total += message.html().ok().flatten().map_or(0, |html| html.len());
    total += message.rtf().ok().flatten().map_or(0, |rtf| rtf.len());
    let _ = (message.sent(), message.received(), message.is_read());
    for recipient in message.recipients().unwrap_or_default() {
        total += recipient.to_string().len();
    }
    for attachment in message.attachments().unwrap_or_default() {
        total += read_attachment(&attachment);
    }
    total
}

fn read_attachment(attachment: &Attachment<'_, &[u8]>) -> usize {
    let data = attachment.data().ok().flatten().map_or(0, |data| data.len());
    data + attachment.message().ok().flatten().map_or(0, |inner| read_message(&inner))
}
