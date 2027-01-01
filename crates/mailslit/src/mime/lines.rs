//! Lines of a mail, and the headers in front of its body.

use alloc::borrow::Cow;
use alloc::string::String;
use alloc::vec::Vec;

/// Name and value, as they are written.
pub(super) type Header<'a> = (&'a [u8], &'a [u8]);

/// The length of the line at the start of `text`, with the characters that end it: `\r\n`, `\n` or
/// `\r`.
pub(super) fn line(text: &[u8]) -> usize {
    match text.iter().position(|b| matches!(b, b'\n' | b'\r')) {
        Some(at) if text[at..].starts_with(b"\r\n") => at + 2,
        Some(at) => at + 1,
        None => text.len(),
    }
}

/// `text` without the end of its last line.
pub(super) fn without_end(text: &[u8]) -> &[u8] {
    let end: &[&[u8]] = &[b"\r\n", b"\n", b"\r"];
    end.iter().find_map(|end| text.strip_suffix(*end)).unwrap_or(text)
}

/// What Python and RFC 5322 take for white space at the ends of a value.
pub(super) fn trim(text: &str) -> &str {
    text.trim_matches(|c: char| matches!(c, '\t'..='\r' | '\u{1c}'..='\u{1f}' | ' '))
}

/// Whether a line belongs to the headers: a name with a colon, or a header that goes on.
fn is_header(line: &[u8]) -> bool {
    if matches!(line.first(), Some(b' ' | b'\t')) || line.starts_with(b"From ") {
        return true;
    }
    let name = line.iter().position(|b| !matches!(b, 0x21..=0x39 | 0x3B..=0x7E));
    name.is_some_and(|end| line[end] == b':')
}

/// The headers of a part: names and values, and where its body starts.
pub(super) fn headers(part: &[u8]) -> (Vec<Header<'_>>, usize) {
    let mut found: Vec<Header<'_>> = Vec::new();
    let (mut at, mut value_from, mut open) = (0, 0, false);
    while at < part.len() {
        let next = at + line(&part[at..]);
        let this = &part[at..next];
        if !is_header(this) {
            // The empty line between the headers and the body belongs to neither.
            let body = if matches!(this[0], b'\r' | b'\n') { next } else { at };
            return (found, body);
        }
        if matches!(this[0], b' ' | b'\t') {
            if let (true, Some(last)) = (open, found.last_mut()) {
                last.1 = &part[value_from..next];
            }
        } else if this.starts_with(b"From ") {
            // The envelope of a mailbox file. As the last line it is the start of the body.
            if at > 0 && !(part.get(next..).is_some_and(|rest| is_header(&rest[..line(rest)]))) {
                return (found, at);
            }
            open = false;
        } else {
            let colon = this.iter().position(|&b| b == b':').unwrap_or(0);
            open = colon > 0;
            value_from = at + colon + 1;
            if open {
                found.push((&this[..colon], &part[value_from..next]));
            }
        }
        at = next;
    }
    (found, part.len())
}

/// A value as text. Bytes beyond ASCII have no meaning in headers; each becomes U+FFFD.
pub(super) fn text(value: &[u8]) -> Cow<'_, str> {
    let start = value.iter().position(|b| !matches!(b, b' ' | b'\t')).unwrap_or(value.len());
    let end = value.iter().rposition(|b| !matches!(b, b'\r' | b'\n')).map_or(0, |at| at + 1);
    let value = value.get(start..end).unwrap_or_default();
    match core::str::from_utf8(value) {
        Ok(text) if value.is_ascii() => Cow::Borrowed(text),
        _ => {
            let letter =
                |&b: &u8| if b < 0x80 { char::from(b) } else { char::REPLACEMENT_CHARACTER };
            Cow::Owned(value.iter().map(letter).collect::<String>())
        }
    }
}
