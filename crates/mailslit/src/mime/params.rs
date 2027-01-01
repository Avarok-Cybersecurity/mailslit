//! What stands behind the semicolons of a header: RFC 2045 5.1, and RFC 2231 for long values and
//! values in other character sets.

use super::lines::trim;
use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// The value of a parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Value {
    Plain(String),
    /// Percent signs were replaced: every character is one byte of text in this character set.
    Extended {
        charset: Option<String>,
        text: String,
    },
}

/// The pieces between semicolons that are not in quotes.
fn pieces(header: &str) -> Vec<&str> {
    let (mut found, mut from) = (Vec::new(), 0);
    let (mut quotes, mut before) = (0_usize, '\0');
    for (at, c) in header.char_indices() {
        match c {
            '"' if before != '\\' => quotes += 1,
            ';' if quotes % 2 == 0 => {
                found.push(&header[from..at]);
                from = at + 1;
                quotes = 0;
            }
            _ => {}
        }
        before = c;
    }
    found.push(&header[from..]);
    found
}

/// Without the quotes around it, and without the backslashes that protect signs in them.
pub(super) fn unquote(text: &str) -> String {
    if text.chars().nth(1).is_some() {
        if let Some(inner) = text.strip_prefix('"').and_then(|t| t.strip_suffix('"')) {
            return inner.replace("\\\\", "\\").replace("\\\"", "\"");
        }
        if let Some(inner) = text.strip_prefix('<').and_then(|t| t.strip_suffix('>')) {
            return inner.to_owned();
        }
    }
    text.to_owned()
}

/// `name*2*` as its name, its place, and whether it has percent signs.
fn continued(name: &str) -> Option<(&str, Option<u64>)> {
    let (plain, rest) = name.split_once('*')?;
    if plain.is_empty() || !plain.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    if rest.is_empty() {
        return Some((plain, None));
    }
    let digits = rest.strip_suffix('*').unwrap_or(rest);
    let all_digits = !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit());
    all_digits.then(|| (plain, Some(digits.parse().unwrap_or(u64::MAX))))
}

/// Puts one byte in the place of every `%XX`. The bytes are written as the characters of their
/// number.
fn without_percent(text: &str) -> String {
    let hex = |at: usize| text.as_bytes().get(at).and_then(|&b| char::from(b).to_digit(16));
    let (mut out, mut skip) = (String::with_capacity(text.len()), 0);
    for (at, c) in text.char_indices() {
        if skip > 0 {
            skip -= 1;
        } else if let ('%', Some(high), Some(low)) = (c, hex(at + 1), hex(at + 2)) {
            out.push(char::from((high * 16 + low) as u8));
            skip = 2;
        } else {
            out.push(c);
        }
    }
    out
}

/// The value of the parameter `wanted`, which is written in small letters.
pub(super) fn param(header: &str, wanted: &str) -> Option<Value> {
    let mut parts: Vec<(Option<u64>, String, bool)> = Vec::new();
    for (i, piece) in pieces(header).into_iter().enumerate() {
        let (name, value) = piece.split_once('=').unwrap_or((piece, ""));
        let (name, value) = (trim(name).to_ascii_lowercase(), trim(value));
        // The first piece is the value of the header itself, and has no long form.
        if name == wanted {
            return Some(Value::Plain(unquote(value)));
        }
        if let (true, Some((plain, place))) = (i > 0, continued(&name)) {
            if plain == wanted {
                parts.push((place, unquote(value), name.ends_with('*')));
            }
        }
    }
    if parts.is_empty() {
        return None;
    }
    parts.sort();
    let extended = parts.iter().any(|part| part.2);
    let text: String = parts
        .into_iter()
        .map(|(_, text, percent)| if percent { without_percent(&text) } else { text })
        .collect();
    if !extended {
        return Some(Value::Plain(text));
    }
    let mut split = text.splitn(3, '\'');
    Some(match (split.next(), split.next(), split.next()) {
        (Some(charset), Some(_), Some(rest)) => {
            Value::Extended { charset: Some(charset.to_owned()), text: rest.to_owned() }
        }
        _ => Value::Extended { charset: None, text },
    })
}

impl Value {
    /// The bytes that an extended value stands for.
    pub fn bytes(text: &str) -> Vec<u8> {
        let mut out = Vec::with_capacity(text.len());
        for c in text.chars() {
            match u8::try_from(u32::from(c)) {
                Ok(byte) => out.push(byte),
                Err(_) => out.extend(format!("\\u{:04x}", u32::from(c)).bytes()),
            }
        }
        out
    }
}
