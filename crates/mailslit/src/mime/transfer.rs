//! The encodings for the way through old mail servers: RFC 2045 6.7 and 6.8.

use alloc::vec::Vec;

fn value_of(letter: u8) -> Option<u32> {
    Some(u32::from(match letter {
        b'A'..=b'Z' => letter - b'A',
        b'a'..=b'z' => letter - b'a' + 26,
        b'0'..=b'9' => letter - b'0' + 52,
        b'+' => 62,
        b'/' => 63,
        _ => return None,
    }))
}

/// Base64. Characters that do not belong there are skipped. Text whose length cannot be right is
/// returned as it is, without its line ends.
pub(super) fn base64(text: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() / 4 * 3 + 3);
    let (mut bits, mut count, mut pads) = (0_u32, 0, 0);
    let mut rest = text;
    while let Some((&letter, after)) = rest.split_first() {
        // Four letters in a row are the normal case.
        if let (0, Some(four)) = (count, rest.get(..4)) {
            if let [Some(a), Some(b), Some(c), Some(d)] =
                [value_of(four[0]), value_of(four[1]), value_of(four[2]), value_of(four[3])]
            {
                let word = a << 18 | b << 12 | c << 6 | d;
                out.extend_from_slice(&word.to_be_bytes()[1..]);
                rest = &rest[4..];
                continue;
            }
        }
        rest = after;
        if letter == b'=' {
            pads += 1;
            if count >= 2 && count + pads >= 4 {
                break;
            }
            continue;
        }
        let Some(value) = value_of(letter) else { continue };
        pads = 0;
        bits = bits << 6 | value;
        count += 1;
        if count == 4 {
            out.extend_from_slice(&bits.to_be_bytes()[1..]);
            (bits, count) = (0, 0);
        }
    }
    match count {
        1 => return text.iter().copied().filter(|b| !matches!(b, b'\r' | b'\n')).collect(),
        2 => out.push((bits >> 4) as u8),
        3 => out.extend([(bits >> 10) as u8, (bits >> 2) as u8]),
        _ => {}
    }
    out
}

/// Quoted-printable. A `=` that means nothing stays.
pub(super) fn quoted_printable(text: &[u8]) -> Vec<u8> {
    let hex = |b: Option<&u8>| b.and_then(|&b| char::from(b).to_digit(16));
    let mut out = Vec::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.iter().position(|&b| b == b'=') {
        out.extend_from_slice(&rest[..at]);
        rest = &rest[at + 1..];
        match rest.first() {
            None => return out,
            Some(b'\n' | b'\r') => {
                let end = rest.iter().position(|&b| b == b'\n').map_or(rest.len(), |at| at + 1);
                rest = &rest[end..];
            }
            Some(b'=') => {
                out.push(b'=');
                rest = &rest[1..];
            }
            first => {
                if let (Some(high), Some(low)) = (hex(first), hex(rest.get(1))) {
                    out.push((high * 16 + low) as u8);
                    rest = &rest[2..];
                } else {
                    out.push(b'=');
                }
            }
        }
    }
    out.extend_from_slice(rest);
    out
}
