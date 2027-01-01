//! Mails as they travel: headers, and bodies in parts ([RFC 5322], [RFC 2045], [RFC 2046]).
//!
//! Signed messages carry the whole mail in this form. Nothing is refused: what does not follow the
//! standards is read in the way that Python's `email` package reads it.

mod lines;
mod params;
mod transfer;

use crate::{Error, Result};
use alloc::borrow::Cow;
use alloc::string::String;
use alloc::vec::Vec;
use core::ops::Range;
use params::Value;

/// Parts inside parts. Mails that people send have fewer than ten levels.
const MOST_LEVELS: usize = 100;

/// A part of a mail that is not made of parts.
#[derive(Debug, Clone)]
pub struct Part<'a> {
    headers: Vec<lines::Header<'a>>,
    raw: &'a [u8],
    start: usize,
    body: &'a [u8],
    /// Its type when no header tells it.
    default_type: &'static str,
}

/// The name that a part gives to its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileName {
    /// A name, maybe with encoded words (RFC 2047) in it.
    Text(String),
    /// The bytes of a name, and their character set if the part tells it (RFC 2231).
    Bytes(Vec<u8>, Option<String>),
}

impl<'a> Part<'a> {
    fn read(mail: &'a [u8], place: Range<usize>, default_type: &'static str) -> Self {
        let start = place.start;
        let raw = &mail[place];
        let (headers, body) = lines::headers(raw);
        Self { headers, raw, start, body: &raw[body..], default_type }
    }

    /// The first header with this name, unfolded no further than it is written.
    pub fn header(&self, name: &str) -> Option<Cow<'a, str>> {
        let name = name.as_bytes();
        let found = self.headers.iter().find(|header| header.0.eq_ignore_ascii_case(name));
        found.map(|header| lines::text(header.1))
    }

    fn param(&self, header: &str, name: &str) -> Option<Value> {
        params::param(&self.header(header)?, name)
    }

    /// What the part is, in small letters, such as `text/plain`.
    pub fn content_type(&self) -> String {
        let Some(header) = self.header("content-type") else { return self.default_type.into() };
        let kind = first(&header);
        if kind.matches('/').count() == 1 {
            kind
        } else {
            "text/plain".into()
        }
    }

    /// `attachment` or `inline`, in small letters; what else a mail says stays as it is.
    pub fn disposition(&self) -> Option<String> {
        self.header("content-disposition").map(|header| first(&header))
    }

    /// The name of the character set of a text, in small letters.
    pub fn charset(&self) -> Option<String> {
        match self.param("content-type", "charset")? {
            Value::Plain(text) | Value::Extended { text, .. } => {
                text.is_ascii().then(|| text.to_ascii_lowercase())
            }
        }
    }

    /// The name of the file that the part holds.
    pub fn file_name(&self) -> Option<FileName> {
        let named = self.param("content-disposition", "filename");
        Some(match named.or_else(|| self.param("content-type", "name"))? {
            Value::Plain(text) => FileName::Text(lines::trim(&params::unquote(&text)).into()),
            Value::Extended { charset, text } => FileName::Bytes(Value::bytes(&text), charset),
        })
    }

    /// The encoding for the way, in small letters.
    pub fn transfer_encoding(&self) -> String {
        let header = self.header("content-transfer-encoding").unwrap_or_default();
        lines::trim(&header).to_ascii_lowercase()
    }

    /// What the part holds, without its encoding for the way. Encodings other than Base64 and
    /// quoted-printable are left as they are.
    pub fn content(&self) -> Cow<'a, [u8]> {
        match self.transfer_encoding().as_str() {
            "base64" => Cow::Owned(transfer::base64(self.body)),
            "quoted-printable" => Cow::Owned(transfer::quoted_printable(self.body)),
            _ => Cow::Borrowed(self.body),
        }
    }

    /// Where the part starts in the mail.
    pub fn start(&self) -> usize {
        self.start
    }

    /// The part as it stands in the mail, headers included.
    pub fn raw(&self) -> &'a [u8] {
        self.raw
    }
}

/// What stands before the first semicolon, in small letters.
fn first(header: &str) -> String {
    lines::trim(header.split(';').next().unwrap_or_default()).to_lowercase()
}

/// Where the lines are that separate parts.
struct Boundary(Vec<u8>);

impl Boundary {
    /// Whether the line is a boundary, and then whether it is the last one.
    fn of(&self, line: &[u8]) -> Option<bool> {
        let rest = line.strip_prefix(self.0.as_slice())?;
        let blank = |rest: &[u8]| {
            let end = rest.iter().position(|b| !matches!(b, b' ' | b'\t')).unwrap_or(rest.len());
            matches!(&rest[end..], b"" | b"\r\n" | b"\n" | b"\r")
        };
        if rest.strip_prefix(b"--").is_some_and(blank) {
            return Some(true);
        }
        blank(rest).then_some(false)
    }

    /// The parts between these lines. Without a first such line there are none: then, how much of
    /// the body is text.
    fn split(&self, body: &[u8]) -> core::result::Result<Vec<Range<usize>>, usize> {
        let (mut parts, mut from, mut at) = (Vec::new(), None, 0);
        while at < body.len() {
            let next = at + lines::line(&body[at..]);
            match self.of(&body[at..next]) {
                None => {}
                Some(last) => {
                    // Of several boundaries in a row, only the last one counts.
                    if let Some(from) = from.filter(|&from| from < at) {
                        parts.push(from..at);
                    }
                    if last {
                        return if from.is_some() { Ok(parts) } else { Err(at) };
                    }
                    from = Some(next);
                }
            }
            at = next;
        }
        parts.push(from.ok_or(body.len())?..body.len());
        Ok(parts)
    }
}

/// Every part of a mail that has no parts itself, those of the outer levels first.
///
/// # Errors
/// When parts are inside of parts more than 100 times.
pub fn parts(mail: &[u8]) -> Result<Vec<Part<'_>>> {
    let (mut leaves, mut level) =
        (Vec::new(), alloc::vec![Part::read(mail, 0..mail.len(), "text/plain")]);
    let mut depth = 0;
    while !level.is_empty() {
        if depth > MOST_LEVELS {
            return Err(Error::LimitExceeded("parts of a mail inside parts"));
        }
        let mut inner = Vec::new();
        for mut part in level {
            let kind = part.content_type();
            let found = match kind.starts_with("multipart/").then(|| boundary(&part)).flatten() {
                Some(boundary) => boundary.split(part.body),
                None => Err(part.body.len()),
            };
            let found = match found {
                Ok(found) => found,
                Err(end) => {
                    part.body = &part.body[..end];
                    leaves.push(finished(part, &kind, depth > 0));
                    continue;
                }
            };
            let digest = kind == "multipart/digest";
            let default_type = if digest { "message/rfc822" } else { "text/plain" };
            let body = part.start + part.raw.len() - part.body.len();
            inner.extend(
                found.into_iter().map(|place| {
                    Part::read(mail, body + place.start..body + place.end, default_type)
                }),
            );
        }
        level = inner;
        depth += 1;
    }
    Ok(leaves)
}

fn boundary(part: &Part<'_>) -> Option<Boundary> {
    let boundary = match part.param("content-type", "boundary")? {
        Value::Plain(text) => params::unquote(&text),
        Value::Extended { text, .. } => text,
    };
    let end = boundary.trim_end_matches(|c: char| c.is_ascii_whitespace() || c == '\x0b');
    Some(Boundary([b"--", end.as_bytes()].concat()))
}

/// The end of the line before a boundary belongs to the boundary (RFC 2046 5.1.1).
fn finished<'a>(mut part: Part<'a>, kind: &str, inside: bool) -> Part<'a> {
    if inside && !kind.starts_with("multipart/") {
        part.raw = lines::without_end(part.raw);
        part.body = lines::without_end(part.body);
    }
    part
}
