//! The encodings for the way through old mail servers: RFC 2045 6.7 and 6.8.

use alloc::vec::Vec;

/// What is no letter of the alphabet. Values are below 64, so its highest bit tells it.
const NONE: u8 = 0xFF;

/// The value of each letter.
const VALUES: [u8; 256] = {
    let letters = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut values = [NONE; 256];
    let mut at = 0;
    while at < letters.len() {
        values[letters[at] as usize] = at as u8;
        at += 1;
    }
    values
};

fn value_of(letter: u8) -> u8 {
    VALUES[usize::from(letter)]
}

/// Decodes groups of four letters from the start of `text`, and tells how many bytes they were.
fn groups(text: &[u8], out: &mut Vec<u8>) -> usize {
    let mut done = 0;
    for four in text.chunks_exact(4) {
        let [a, b, c, d] = [four[0], four[1], four[2], four[3]].map(value_of);
        if (a | b | c | d) & 0x80 != 0 {
            break;
        }
        out.extend_from_slice(&[a << 2 | b >> 4, b << 4 | c >> 2, c << 6 | d]);
        done += 4;
    }
    done
}

/// Base64. Characters that do not belong there are skipped. Text whose length cannot be right is
/// returned as it is, without its line ends.
pub(super) fn base64(text: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() / 4 * 3 + 3);
    let (mut bits, mut count, mut pads) = (0_u32, 0, 0);
    let mut rest = text;
    while !rest.is_empty() {
        if count == 0 {
            rest = &rest[groups(rest, &mut out)..];
        }
        let Some((&letter, after)) = rest.split_first() else { break };
        rest = after;
        if letter == b'=' {
            pads += 1;
            if count >= 2 && count + pads >= 4 {
                break;
            }
            continue;
        }
        let value = value_of(letter);
        if value == NONE {
            continue;
        }
        pads = 0;
        bits = bits << 6 | u32::from(value);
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
