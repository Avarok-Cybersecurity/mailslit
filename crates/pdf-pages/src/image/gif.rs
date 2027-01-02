//! The first frame of a GIF file (GIF89a).

use super::{u16_le, Claim, Picture};
use alloc::vec::Vec;

pub(super) fn read(file: &[u8], claim: &mut Claim<'_>) -> Option<Picture> {
    let (width, height) = (u32::from(u16_le(file, 6)?), u32::from(u16_le(file, 8)?));
    let count = claim.pixels(width, height)?;
    let flags = *file.get(10)?;
    let (mut at, global) = palette(file, 13, flags)?;
    let mut clear = None;
    loop {
        match *file.get(at)? {
            0x21 => {
                if *file.get(at + 1)? == 0xf9 && file.get(at + 3)? & 1 == 1 {
                    clear = Some(*file.get(at + 6)?);
                }
                at = blocks(file, at + 2)?.1;
            }
            0x2c => break,
            _ => return None,
        }
    }
    let place = [
        u16_le(file, at + 1)?,
        u16_le(file, at + 3)?,
        u16_le(file, at + 5)?,
        u16_le(file, at + 7)?,
    ];
    let [left, top, wide, high] = place.map(usize::from);
    let flags = *file.get(at + 9)?;
    let (at, local) = palette(file, at + 10, flags)?;
    let colors = if local.is_empty() { global } else { local };
    let (bits, packed) = (*file.get(at)?, blocks(file, at + 1)?.0);
    let indices = unpack(&packed, bits, wide.checked_mul(high)?.min(count))?;
    let mut rgba = alloc::vec![0u8; count * 4];
    let lines = lines(high, flags & 0x40 != 0);
    for (line, y) in indices.chunks(wide.max(1)).zip(lines) {
        for (x, &index) in line.iter().enumerate() {
            let color = colors.get(usize::from(index) * 3..usize::from(index) * 3 + 3);
            let (x, y) = (left + x, top + y);
            if let (Some(color), true) =
                (color, clear != Some(index) && x < width as usize && y < height as usize)
            {
                let to = (y * width as usize + x) * 4;
                rgba[to..to + 3].copy_from_slice(color);
                rgba[to + 3] = 255;
            }
        }
    }
    Some(Picture::from_rgba(width, height, rgba))
}

fn palette(file: &[u8], at: usize, flags: u8) -> Option<(usize, &[u8])> {
    if flags & 0x80 == 0 {
        return Some((at, &[]));
    }
    let end = at + (3 << ((flags & 7) + 1));
    Some((end, file.get(at..end)?))
}

/// The joined blocks and the place behind them.
fn blocks(file: &[u8], mut at: usize) -> Option<(Vec<u8>, usize)> {
    let mut out = Vec::new();
    loop {
        let length = usize::from(*file.get(at)?);
        at += 1;
        if length == 0 {
            return Some((out, at));
        }
        out.extend_from_slice(file.get(at..at + length)?);
        at += length;
    }
}

fn lines(height: usize, interlaced: bool) -> Vec<usize> {
    if !interlaced {
        return (0..height).collect();
    }
    [(0, 8), (4, 8), (2, 4), (1, 2)]
        .iter()
        .flat_map(|&(first, step)| (first..height).step_by(step))
        .collect()
}

/// The LZW codes of GIF. Damage ends the picture, it does not refuse it.
fn unpack(packed: &[u8], bits: u8, limit: usize) -> Option<Vec<u8>> {
    if !(1..=8).contains(&bits) {
        return None;
    }
    let first = 1usize << bits;
    // Each entry: the entry before its last byte, that byte, its first byte.
    let mut table: Vec<(u16, u8, u8)> = (0..first + 2).map(|at| (0, at as u8, at as u8)).collect();
    let (mut out, mut size, mut last) =
        (Vec::with_capacity(limit), u32::from(bits) + 1, None::<usize>);
    let (mut held, mut count, mut word) = (0u32, 0u32, Vec::new());
    for &byte in packed {
        held |= u32::from(byte) << count;
        count += 8;
        while count >= size {
            let code = (held & ((1 << size) - 1)) as usize;
            held >>= size;
            count -= size;
            if code == first {
                table.truncate(first + 2);
                (size, last) = (u32::from(bits) + 1, None);
                continue;
            }
            if code == first + 1 || code > table.len() || out.len() >= limit {
                return Some(out);
            }
            if let Some(last) = last {
                if table.len() < 4096 {
                    let from = if code == table.len() { last } else { code };
                    table.push((last as u16, table[from].2, table[last].2));
                }
            }
            let mut at = code;
            while at >= first + 2 {
                let &(before, byte, _) = table.get(at)?;
                word.push(byte);
                at = usize::from(before);
            }
            word.push(table[at].1);
            out.extend(word.drain(..).rev());
            last = Some(code);
            if table.len() == 1 << size && size < 12 {
                size += 1;
            }
        }
    }
    Some(out)
}
