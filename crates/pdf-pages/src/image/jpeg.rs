//! The size and the colours of a JPEG file, from its frame header.

use super::{Data, Picture};

pub(super) fn read(file: &[u8]) -> Option<Picture> {
    let (mut at, mut adobe) = (2, false);
    loop {
        let &[0xff, marker, high, low] = file.get(at..at + 4)? else { return None };
        // Any number of 0xff may stand before a marker.
        if marker == 0xff {
            at += 1;
            continue;
        }
        let length = usize::from(u16::from_be_bytes([high, low]));
        let part = file.get(at + 4..at + 2 + length)?;
        match marker {
            0xee if part.starts_with(b"Adobe") => adobe = true,
            // Frame headers; c4, c8 and cc are other things. Lossless and arithmetic frames are not for PDF.
            0xc0..=0xc2 => return frame(file, part, adobe),
            0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf | 0xda => return None,
            _ => {}
        }
        at += 2 + length;
    }
}

fn frame(file: &[u8], part: &[u8], adobe: bool) -> Option<Picture> {
    let &[8, a, b, c, d, colors, ..] = part else { return None };
    let (height, width) =
        (u32::from(u16::from_be_bytes([a, b])), u32::from(u16::from_be_bytes([c, d])));
    if width == 0 || height == 0 {
        return None;
    }
    let inverted = match colors {
        1 | 3 => false,
        4 => adobe,
        _ => return None,
    };
    Some(Picture { width, height, data: Data::Jpeg { file: file.to_vec(), colors, inverted } })
}
