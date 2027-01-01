//! Compressed RTF ([MS-OXRTFCP]): literals, and references into the last 4096 bytes.

use crate::bytes::{array_at, u32_at};
use crate::{Error, Limits, Result};
use alloc::borrow::Cow;
use alloc::vec::Vec;

const HEADER: usize = 16;
const COMPRESSED: [u8; 4] = *b"LZFu";
const UNCOMPRESSED: [u8; 4] = *b"MELA";
const WINDOW: usize = 4096;
/// What the window holds before the first byte (2.1.2.1).
const START: &[u8; 207] =
    b"{\\rtf1\\ansi\\mac\\deff0\\deftab720{\\fonttbl;}{\\f0\\fnil \\froman \\fswiss \
\\fmodern \\fscript \\fdecor MS Sans SerifSymbolArialTimes New RomanCourier\
{\\colortbl\\red0\\green0\\blue0\r\n\\par \\pard\\plain\\f0\\fs20\\b\\i\\u\\tab\\tx";

/// Unpacks the value of `PidTagRtfCompressed`. Data that was only stored is borrowed.
///
/// # Errors
/// When the header, the checksum or a reference is wrong, or when the result exceeds
/// `limits.rtf_bytes`. Data without an end mark ends where it ends.
pub fn decompress<'a>(data: &'a [u8], limits: &Limits) -> Result<Cow<'a, [u8]>> {
    let bad = Error::BadCompressedRtf;
    let compressed_size = u32_at(data, 0).ok_or(bad("no header"))? as usize;
    let raw_size = u32_at(data, 4).ok_or(bad("no header"))? as usize;
    let kind: [u8; 4] = array_at(data, 8).ok_or(bad("no header"))?;
    let checksum = u32_at(data, 12).ok_or(bad("no header"))?;
    // COMPSIZE counts the last 12 bytes of the header too. What follows it is not ours.
    let end = compressed_size.checked_add(4).map_or(data.len(), |end| end.min(data.len()));
    let contents = data.get(HEADER..end).ok_or(bad("size"))?;
    match kind {
        UNCOMPRESSED => Ok(Cow::Borrowed(&contents[..raw_size.min(contents.len())])),
        COMPRESSED if crc(contents) != checksum => Err(bad("checksum")),
        COMPRESSED => unpack(contents, raw_size, limits.rtf_bytes).map(Cow::Owned),
        _ => Err(bad("unknown kind of compression")),
    }
}

fn unpack(contents: &[u8], raw_size: usize, most: usize) -> Result<Vec<u8>> {
    let most = START.len().saturating_add(most);
    // Two bytes can stand for 17 at most, so the claimed size is only a hint.
    let expected = raw_size.min(contents.len().saturating_mul(9));
    let mut out = Vec::with_capacity(START.len() + expected);
    out.extend_from_slice(START);
    let mut rest = contents.iter().copied();
    'data: while let Some(control) = rest.next() {
        for bit in 0..8 {
            if out.len() > most {
                return Err(Error::LimitExceeded("bytes of RTF"));
            }
            if control >> bit & 1 == 0 {
                let Some(literal) = rest.next() else { break 'data };
                out.push(literal);
                continue;
            }
            let (Some(high), Some(low)) = (rest.next(), rest.next()) else { break 'data };
            let reference = usize::from(u16::from_be_bytes([high, low]));
            let (offset, len) = (reference >> 4, (reference & 15) + 2);
            let distance = (out.len() % WINDOW + WINDOW - offset) % WINDOW;
            if distance == 0 {
                break 'data;
            }
            let from = out
                .len()
                .checked_sub(distance)
                .ok_or(Error::BadCompressedRtf("a reference to nothing"))?;
            copy_back(&mut out, from, len);
        }
    }
    out.drain(..START.len());
    Ok(out)
}

/// Appends `len` bytes from `from` on; the copy may reach into what it has just written.
fn copy_back(out: &mut Vec<u8>, from: usize, len: usize) {
    if from + len <= out.len() {
        out.extend_from_within(from..from + len);
    } else {
        for i in from..from + len {
            out.push(out[i]);
        }
    }
}

const CRC_TABLE: [u32; 256] = {
    let mut table = [0; 256];
    let mut i = 0;
    while i < 256 {
        let mut value = i as u32;
        let mut bit = 0;
        while bit < 8 {
            value = if value & 1 == 1 { value >> 1 ^ 0xEDB8_8320 } else { value >> 1 };
            bit += 1;
        }
        table[i] = value;
        i += 1;
    }
    table
};

/// The checksum of 2.1.3.2: CRC-32 that starts at zero and is not inverted.
fn crc(data: &[u8]) -> u32 {
    data.iter().fold(0, |crc, &b| CRC_TABLE[usize::from(crc as u8 ^ b)] ^ crc >> 8)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The two examples of the specification, 3.1.1 and 3.1.2.
    const SIMPLE: &[u8] = b"\x2d\0\0\0\x2b\0\0\0LZFu\xf1\xc5\xc7\xa7\x03\0\x0a\0rcpg125B2\x0a\xf3 \
hel\x09\0 bw\x05\xb0ld}\x0a\x80\x0f\xa0";
    const CROSSING: &[u8] =
        b"\x1a\0\0\0\x1c\0\0\0LZFu\xe2\xd4\x4b\x51\x41\0\x04 WXYZ\x0dn}\x01\x0e\xb0";

    fn run(data: &[u8]) -> Result<Vec<u8>> {
        decompress(data, &Limits::default()).map(Cow::into_owned)
    }

    #[test]
    fn examples_of_the_specification() {
        assert_eq!(run(SIMPLE).unwrap(), b"{\\rtf1\\ansi\\ansicpg1252\\pard hello world}\r\n");
        assert_eq!(run(CROSSING).unwrap(), b"{\\rtf1 WXYZWXYZWXYZWXYZWXYZ}");
    }

    #[test]
    fn stored_data_needs_no_checksum() {
        assert_eq!(run(b"\x10\0\0\0\x04\0\0\0MELA\x09\x09\x09\x09abcd").unwrap(), b"abcd");
    }

    #[test]
    fn damage_is_named() {
        let mut flipped = SIMPLE.to_vec();
        flipped[20] ^= 1;
        assert_eq!(run(&flipped), Err(Error::BadCompressedRtf("checksum")));
        assert_eq!(run(&SIMPLE[..9]), Err(Error::BadCompressedRtf("no header")));
        let mut kind = SIMPLE.to_vec();
        kind[8] = b'X';
        assert_eq!(run(&kind), Err(Error::BadCompressedRtf("unknown kind of compression")));
    }

    #[test]
    fn the_end_mark_can_be_missing() {
        let mut cut = SIMPLE[..SIMPLE.len() - 2].to_vec();
        let sum = crc(&cut[HEADER..]);
        cut[12..16].copy_from_slice(&sum.to_le_bytes());
        assert_eq!(run(&cut), run(SIMPLE));
    }

    #[test]
    fn the_result_has_a_limit() {
        // One literal, then references to the byte before: 17 bytes for every two.
        let mut body = alloc::vec![0xFE, b'a'];
        let mut written = START.len() + 1;
        let mut left = 7;
        for _ in 0..4000 {
            if left == 0 {
                body.push(0xFF);
                left = 8;
            }
            let reference = (((written - 1) % WINDOW) << 4 | 15) as u16;
            body.extend_from_slice(&reference.to_be_bytes());
            written += 17;
            left -= 1;
        }
        let mut data = (body.len() as u32 + 12).to_le_bytes().to_vec();
        data.extend_from_slice(&u32::MAX.to_le_bytes());
        data.extend_from_slice(b"LZFu");
        data.extend_from_slice(&crc(&body).to_le_bytes());
        data.extend_from_slice(&body);
        let limits = Limits { rtf_bytes: 1000, ..Limits::default() };
        assert_eq!(decompress(&data, &limits), Err(Error::LimitExceeded("bytes of RTF")));
        assert_eq!(run(&data).unwrap().len(), 1 + 4000 * 17);
    }
}
