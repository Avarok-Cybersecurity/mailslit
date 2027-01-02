//! PNG (ISO/IEC 15948): every colour type, depth and order of lines.

use super::{Claim, Picture};
use crate::flate::unzlib;
use alloc::vec::Vec;

struct Header {
    width: u32,
    height: u32,
    depth: u8,
    color: u8,
    interlaced: bool,
}

impl Header {
    fn channels(&self) -> usize {
        match self.color {
            2 => 3,
            4 => 2,
            6 => 4,
            _ => 1,
        }
    }

    fn line(&self, width: usize) -> Option<usize> {
        Some(width.checked_mul(self.channels() * usize::from(self.depth))?.div_ceil(8))
    }
}

pub(super) fn read(file: &[u8], claim: &mut Claim<'_>) -> Option<Picture> {
    let (mut at, mut header, mut palette, mut clear, mut packed) =
        (8, None, &[][..], &[][..], Vec::new());
    while let Some(head) = file.get(at..at + 8) {
        let length = u32::from_be_bytes(head[..4].try_into().ok()?) as usize;
        let end = (at + 8).checked_add(length)?;
        let part = file.get(at + 8..end.min(file.len()))?;
        match &head[4..] {
            b"IHDR" => header = Some(read_header(part)?),
            b"PLTE" => palette = part,
            b"tRNS" => clear = part,
            b"IDAT" => packed.extend_from_slice(part),
            b"IEND" => break,
            _ => {}
        }
        at = end.checked_add(4)?;
    }
    let header = header?;
    let lines = passes(&header);
    let size = lines.iter().try_fold(0usize, |size, pass| {
        size.checked_add(header.line(pass.width)?.checked_add(1)?.checked_mul(pass.height)?)
    })?;
    claim.holds(packed.len(), size)?;
    let count = claim.pixels(header.width, header.height)?;
    let mut data = unzlib(&packed, size);
    // What is missing at the end of a cut file stays empty.
    data.resize(size, 0);
    let mut rgba = alloc::vec![0u8; count.checked_mul(4)?];
    let mut rest = &mut data[..];
    for pass in lines {
        let line = header.line(pass.width)? + 1;
        let (part, other) = rest.split_at_mut(line * pass.height);
        rest = other;
        unfilter(part, line, (header.channels() * usize::from(header.depth)).div_ceil(8))?;
        for (y, line) in part.chunks_exact(line).enumerate() {
            for x in 0..pass.width {
                let pixel = pixel(&header, &line[1..], x, palette, clear);
                let to = ((pass.top + y * pass.down) * header.width as usize
                    + pass.left
                    + x * pass.right)
                    * 4;
                rgba[to..to + 4].copy_from_slice(&pixel);
            }
        }
    }
    drop(data);
    Some(Picture::from_rgba(header.width, header.height, rgba))
}

fn read_header(part: &[u8]) -> Option<Header> {
    let &[a, b, c, d, e, f, g, h, depth, color, 0, 0, interlace] = part else { return None };
    let fits = match color {
        0 => matches!(depth, 1 | 2 | 4 | 8 | 16),
        3 => matches!(depth, 1 | 2 | 4 | 8),
        2 | 4 | 6 => matches!(depth, 8 | 16),
        _ => false,
    };
    let (width, height) = (u32::from_be_bytes([a, b, c, d]), u32::from_be_bytes([e, f, g, h]));
    (fits && interlace < 2).then_some(Header {
        width,
        height,
        depth,
        color,
        interlaced: interlace == 1,
    })
}

struct Pass {
    left: usize,
    top: usize,
    right: usize,
    down: usize,
    width: usize,
    height: usize,
}

fn passes(header: &Header) -> Vec<Pass> {
    const SEVEN: [(usize, usize, usize, usize); 7] = [
        (0, 0, 8, 8),
        (4, 0, 8, 8),
        (0, 4, 4, 8),
        (2, 0, 4, 4),
        (0, 2, 2, 4),
        (1, 0, 2, 2),
        (0, 1, 1, 2),
    ];
    let steps = if header.interlaced { &SEVEN[..] } else { &[(0, 0, 1, 1)] };
    let (width, height) = (header.width as usize, header.height as usize);
    steps
        .iter()
        .filter(|(left, top, ..)| *left < width && *top < height)
        .map(|&(left, top, right, down)| Pass {
            left,
            top,
            right,
            down,
            width: (width - left).div_ceil(right),
            height: (height - top).div_ceil(down),
        })
        .collect()
}

/// Turns the differences that each line stores back into values.
fn unfilter(data: &mut [u8], line: usize, step: usize) -> Option<()> {
    for start in (0..data.len()).step_by(line) {
        let (before, here) = data.split_at_mut(start);
        let above = if start == 0 { &[][..] } else { &before[start - line + 1..] };
        let kind = here[0];
        let here = &mut here[1..line];
        for at in 0..here.len() {
            let left = if at >= step { here[at - step] } else { 0 };
            let up = above.get(at).copied().unwrap_or(0);
            let corner = if at >= step { above.get(at - step).copied().unwrap_or(0) } else { 0 };
            let guess = match kind {
                0 => break,
                1 => left,
                2 => up,
                3 => ((u16::from(left) + u16::from(up)) / 2) as u8,
                4 => super::pack::paeth(left, up, corner),
                _ => return None,
            };
            here[at] = here[at].wrapping_add(guess);
        }
    }
    Some(())
}

fn pixel(header: &Header, line: &[u8], x: usize, palette: &[u8], clear: &[u8]) -> [u8; 4] {
    let depth = usize::from(header.depth);
    let sample = |channel: usize| -> u16 {
        let at = x * header.channels() + channel;
        match depth {
            16 => u16::from_be_bytes([line[at * 2], line[at * 2 + 1]]),
            8 => u16::from(line[at]),
            _ => {
                u16::from(line[at * depth / 8] >> (8 - depth - at * depth % 8)) & ((1 << depth) - 1)
            }
        }
    };
    let byte = |value: u16| match depth {
        16 => (value >> 8) as u8,
        _ => (u32::from(value) * 255 / ((1 << depth) - 1)) as u8,
    };
    let hole = |channel: usize, value: u16| {
        clear
            .get(channel * 2..channel * 2 + 2)
            .is_some_and(|two| u16::from_be_bytes([two[0], two[1]]) == value)
    };
    match header.color {
        0 => {
            let gray = byte(sample(0));
            [gray, gray, gray, if hole(0, sample(0)) { 0 } else { 255 }]
        }
        2 => {
            let hidden = (0..3).all(|channel| hole(channel, sample(channel)));
            [byte(sample(0)), byte(sample(1)), byte(sample(2)), if hidden { 0 } else { 255 }]
        }
        3 => {
            let at = usize::from(sample(0));
            let color = palette.get(at * 3..at * 3 + 3).unwrap_or(&[0, 0, 0]);
            [color[0], color[1], color[2], clear.get(at).copied().unwrap_or(255)]
        }
        4 => {
            let gray = byte(sample(0));
            [gray, gray, gray, byte(sample(1))]
        }
        _ => [byte(sample(0)), byte(sample(1)), byte(sample(2)), byte(sample(3))],
    }
}
