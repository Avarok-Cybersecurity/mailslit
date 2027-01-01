//! Internet headers: one field of them, and the encoded words inside it (RFC 5322, RFC 2047).

use crate::CodePage;
use alloc::string::String;
use alloc::vec::Vec;

/// Exchange writes this line in front of the real headers.
const PREAMBLE: &str = "Microsoft Mail Internet Headers Version 2.0";

/// The value of the first field with this name, its lines joined; `None` when there is none.
pub fn field(headers: &str, name: &str) -> Option<String> {
    let headers = match headers.strip_prefix(PREAMBLE) {
        Some(rest) => lines(rest).skip(1).collect::<Vec<_>>(),
        None => lines(headers).collect(),
    };
    let mut value: Option<String> = None;
    for line in headers {
        if line.starts_with([' ', '\t']) {
            if let Some(value) = &mut value {
                value.push_str(line);
            }
            continue;
        }
        if value.is_some() {
            break;
        }
        let Some((found, text)) = line.split_once(':') else { break };
        if !found.bytes().all(|b| b.is_ascii_graphic()) {
            break;
        }
        if found.eq_ignore_ascii_case(name) {
            value = Some(String::from(text));
        }
    }
    value.map(|value| String::from(value.trim_start_matches([' ', '\t'])))
}

/// Lines ending with CR LF, CR or LF.
fn lines(text: &str) -> impl Iterator<Item = &str> {
    let mut rest = Some(text);
    core::iter::from_fn(move || {
        let all = rest.take()?;
        let Some(end) = all.find(['\r', '\n']) else { return Some(all) };
        let (line, tail) = all.split_at(end);
        rest = tail.strip_prefix("\r\n").or_else(|| tail.get(1..));
        Some(line)
    })
}

/// Replaces the encoded words in a value by what they say.
///
/// `other` decodes the charsets that this library does not know; a word that it does not decode
/// either stays as it is.
pub fn decode_words(value: &str, other: &dyn Fn(&str, &[u8]) -> Option<String>) -> String {
    let mut out = String::with_capacity(value.len());
    let mut rest = value;
    // Neighbours in one charset are decoded together: a character can be cut in two.
    let mut open: Option<(&str, Vec<u8>, String)> = None;
    while let Some((before, charset, bytes, word, after)) = next_word(rest) {
        let between = before.trim_matches([' ', '\t']).is_empty();
        match &mut open {
            Some((last, all, words)) if between && last.eq_ignore_ascii_case(charset) => {
                all.extend_from_slice(&bytes);
                words.push_str(before);
                words.push_str(word);
            }
            _ => {
                let first = open.is_none();
                close(&mut out, &mut open, other);
                if first || !between {
                    out.push_str(before);
                }
                open = Some((charset, bytes, String::from(word)));
            }
        }
        rest = after;
    }
    close(&mut out, &mut open, other);
    out.push_str(rest);
    out
}

fn close(
    out: &mut String,
    open: &mut Option<(&str, Vec<u8>, String)>,
    other: &dyn Fn(&str, &[u8]) -> Option<String>,
) {
    let Some((charset, bytes, words)) = open.take() else { return };
    // RFC 2231 allows a language after the charset.
    let name = charset.split('*').next().unwrap_or(charset);
    match CodePage::from_name(name) {
        Some(page) => out.push_str(&page.decode_lossy(&bytes)),
        None => out.push_str(&other(name, &bytes).unwrap_or(words)),
    }
}

/// What precedes the next encoded word, its charset and bytes, the word itself, and what follows.
type Word<'a> = (&'a str, &'a str, Vec<u8>, &'a str, &'a str);

fn next_word(text: &str) -> Option<Word<'_>> {
    let mut from = 0;
    loop {
        let start = from + text.get(from..)?.find("=?")?;
        let found = (|| {
            let (charset, rest) = text[start + 2..].split_once('?')?;
            let (encoding, rest) = rest.split_once('?')?;
            let (data, after) = rest.split_once("?=")?;
            let bytes = match encoding {
                "q" | "Q" => quoted(data),
                "b" | "B" => base64(data),
                _ => return None,
            };
            let end = text.len() - after.len();
            Some((&text[..start], charset, bytes, &text[start..end], after))
        })();
        match found {
            Some(word) => return Some(word),
            None => from = start + 2,
        }
    }
}

fn quoted(data: &str) -> Vec<u8> {
    let (data, mut out) = (data.as_bytes(), Vec::with_capacity(data.len()));
    let digit = |at: usize| data.get(at).and_then(|&b| char::from(b).to_digit(16));
    let mut at = 0;
    while let Some(&b) = data.get(at) {
        at += 1;
        match (b, digit(at), digit(at + 1)) {
            (b'=', Some(high), Some(low)) => {
                out.push((high << 4 | low) as u8);
                at += 2;
            }
            (b'_', ..) => out.push(b' '),
            _ => out.push(b),
        }
    }
    out
}

fn base64(data: &str) -> Vec<u8> {
    let (mut out, mut bits, mut count) = (Vec::with_capacity(data.len() / 4 * 3), 0_u32, 0_u32);
    for b in data.bytes() {
        let value = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => continue,
        };
        bits = bits << 6 | u32::from(value);
        count += 6;
        if count >= 8 {
            count -= 8;
            out.push((bits >> count) as u8);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decoded(value: &str) -> String {
        decode_words(value, &|_, _| None)
    }

    #[test]
    fn a_field_over_several_lines() {
        let headers = "X: 1\r\nTo: a,\r\n\tb\r\nto: c\r\n\r\nCc: not a header";
        assert_eq!(field(headers, "TO").as_deref(), Some("a,\tb"));
        assert_eq!(field(headers, "Cc"), None);
        assert_eq!(field(&alloc::format!("{PREAMBLE}\n{headers}"), "x").as_deref(), Some("1"));
        assert_eq!(field("no colon\nTo: a", "To"), None);
        assert_eq!(field("To:\n", "To").as_deref(), Some(""));
    }

    #[test]
    fn words_side_by_side() {
        assert_eq!(decoded("=?utf-8?Q?J=C3?= =?UTF-8?q?=A9_x?= <a@x>"), "J\u{e9} x <a@x>");
        assert_eq!(decoded("a =?iso-8859-1?B?6Q==?=\t=?utf-8?B?w6k=?= b"), "a \u{e9}\u{e9} b");
    }

    #[test]
    fn what_cannot_be_decoded_stays() {
        assert_eq!(decoded("=?what?Q?a?= =?what?Q?b?="), "=?what?Q?a?= =?what?Q?b?=");
        assert_eq!(decoded("=?utf-8?X?a?= =?utf-8?Q?b"), "=?utf-8?X?a?= =?utf-8?Q?b");
        assert_eq!(decode_words("=?what?Q?a?=", &|_, b| Some(alloc::format!("{b:?}"))), "[97]");
    }
}
