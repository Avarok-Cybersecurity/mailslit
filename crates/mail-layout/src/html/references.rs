//! Character references: `&amp;`, `&#233;`, `&#xe9;`.

use super::names::NAMES;
use alloc::borrow::Cow;
use alloc::string::String;

/// What browsers see in the numbers 128 to 159: the characters of code page 1252.
const HIGH: [u16; 32] = [
    0x20ac, 0x81, 0x201a, 0x192, 0x201e, 0x2026, 0x2020, 0x2021, 0x2c6, 0x2030, 0x160, 0x2039,
    0x152, 0x8d, 0x17d, 0x8f, 0x90, 0x2018, 0x2019, 0x201c, 0x201d, 0x2022, 0x2013, 0x2014, 0x2dc,
    0x2122, 0x161, 0x203a, 0x153, 0x9d, 0x17e, 0x178,
];

/// The text with its references replaced. What is no reference stays as it is.
pub(crate) fn decode(text: &str) -> Cow<'_, str> {
    let Some(first) = text.find('&') else { return Cow::Borrowed(text) };
    let mut out = String::with_capacity(text.len());
    out.push_str(&text[..first]);
    let mut rest = &text[first..];
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let (c, length) = reference(&rest[1..]).unwrap_or(('&', 0));
        out.push(c);
        rest = &rest[1 + length..];
    }
    out.push_str(rest);
    Cow::Owned(out)
}

/// The character that the text begins with, and how long its name is.
fn reference(text: &str) -> Option<(char, usize)> {
    let bytes = text.as_bytes();
    if bytes.first() == Some(&b'#') {
        let hex = matches!(bytes.get(1), Some(b'x' | b'X'));
        let (start, radix) = if hex { (2, 16) } else { (1, 10) };
        let digits =
            bytes[start..].iter().take_while(|byte| char::from(**byte).is_digit(radix)).count();
        if digits == 0 {
            return None;
        }
        let end = start + digits;
        let code = u32::from_str_radix(&text[start..end], radix).unwrap_or(0xfffd);
        let code = match code {
            128..=159 => u32::from(HIGH[code as usize - 128]),
            0 => 0xfffd,
            _ => code,
        };
        let c = char::from_u32(code).unwrap_or('\u{fffd}');
        return Some((c, end + usize::from(bytes.get(end) == Some(&b';'))));
    }
    let length = bytes.iter().take(10).take_while(|byte| byte.is_ascii_alphanumeric()).count();
    let closed = bytes.get(length) == Some(&b';');
    // Without the semicolon only the names that browsers accept so, the old ones up to U+00FF, count.
    (2..=length).rev().find_map(|length| {
        let at = NAMES.binary_search_by(|name| name.0.cmp(&text[..length])).ok()?;
        let c = NAMES[at].1;
        let ends = closed && bytes.get(length) == Some(&b';');
        (ends || (c as u32) < 256).then_some((c, length + usize::from(ends)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn references_become_characters() {
        for (text, expected) in [
            ("a &amp; b", "a & b"),
            ("&#233;&#xE9;&eacute;", "\u{e9}\u{e9}\u{e9}"),
            ("&#150;&hellip;&nbsp;", "\u{2013}\u{2026}\u{a0}"),
            ("a&b&&c&;&#;&#x;", "a&b&&c&;&#;&#x;"),
            ("&ampx &euro &copy2024", "&x &euro \u{a9}2024"),
            ("&#99999999999;&#0;&#55296;", "\u{fffd}\u{fffd}\u{fffd}"),
        ] {
            assert_eq!(decode(text), expected, "{text}");
        }
    }
}
