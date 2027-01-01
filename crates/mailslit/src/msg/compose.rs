//! Values that are put together from several properties.

use super::header::field;
use alloc::format;
use alloc::string::String;
use core::fmt::Write;

/// Who sent a message: the `From` field of its headers, else its sender properties.
///
/// `decode` turns the encoded words of a field into text; see [`super::header::decode_words`].
pub fn sender(
    headers: Option<&str>,
    name: Option<&str>,
    address: Option<&str>,
    decode: &dyn Fn(&str) -> String,
) -> Option<String> {
    if let Some(from) = headers.and_then(|h| field(h, "From")) {
        return Some(decode(&from));
    }
    match (name, address) {
        (Some(name), Some(address)) => Some(format!("{name} <{address}>")),
        (only, None) | (None, only) => only.map(String::from),
    }
}

/// The addressees of one kind: the field of the headers, else the recipients.
pub fn addressees(
    headers: Option<&str>,
    name: &str,
    separator: &str,
    decode: &dyn Fn(&str) -> String,
    recipients: impl Iterator<Item = String>,
) -> Option<String> {
    let value = headers.and_then(|h| field(h, name));
    if let Some(value) = value.as_deref().filter(|v| !v.is_empty()) {
        return Some(one_space(&decode(value).replace(',', separator)));
    }
    let mut all: Option<String> = None;
    for one in recipients {
        match &mut all {
            None => all = Some(one),
            Some(all) => {
                all.push_str(separator);
                all.push(' ');
                all.push_str(&one);
            }
        }
    }
    all.or(value)
}

/// Turns several spaces in a row into one.
fn one_space(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c != ' ' || !out.ends_with(' ') {
            out.push(c);
        }
    }
    out
}

/// A page that shows plain text; characters beyond ASCII become numeric references.
pub fn html_from_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + text.len() / 8 + 26);
    out.push_str("<html><body>");
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            '\r' => {}
            '\n' => out.push_str("<br />"),
            c if c.is_ascii() => out.push(c),
            // Writing into a string cannot fail.
            c => write!(out, "&#{};", u32::from(c)).unwrap_or_default(),
        }
    }
    out.push_str("</body></html>");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_separator_for_every_comma() {
        let to =
            addressees(Some("To: a,  b"), "To", ";", &|v| String::from(v), core::iter::empty());
        assert_eq!(to.as_deref(), Some("a; b"));
    }

    #[test]
    fn an_empty_field_gives_way_to_recipients_but_is_not_nothing() {
        let to = |r: Option<&str>| {
            addressees(
                Some("To:"),
                "To",
                ";",
                &|v| String::from(v),
                r.into_iter().map(String::from),
            )
        };
        assert_eq!(to(Some("B <b>")).as_deref(), Some("B <b>"));
        assert_eq!(to(None).as_deref(), Some(""));
    }

    #[test]
    fn text_as_html() {
        let html = html_from_text("a\r\n<\u{e9}\u{1F601}'");
        assert_eq!(html, "<html><body>a<br />&lt;&#233;&#128513;&#x27;</body></html>");
    }
}
