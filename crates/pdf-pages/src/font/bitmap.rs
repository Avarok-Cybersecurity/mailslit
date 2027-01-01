//! Glyphs that are pictures: the tables of Apple (`sbix`) and of Google (`CBLC` and `CBDT`) with PNG files in them.

use super::data::Bytes;
use super::Font;

/// The size in pixels that is enough for a printed line of text.
const ENOUGH: u16 = 96;

pub(super) fn find(font: &Font, glyph: u16) -> Option<(&[u8], [i32; 4])> {
    apple(font, glyph).or_else(|| google(font, glyph))
}

/// The smallest size that is enough, or else the largest one.
fn better(size: u16, best: Option<u16>) -> bool {
    best.is_none_or(|best| if best < ENOUGH { size > best } else { (ENOUGH..best).contains(&size) })
}

/// Width and height of a PNG file.
fn size(png: &[u8]) -> Option<(i32, i32)> {
    if !png.starts_with(&[0x89, b'P', b'N', b'G']) {
        return None;
    }
    let data = Bytes(png);
    Some((i32::try_from(data.u32(16)?).ok()?, i32::try_from(data.u32(20)?).ok()?))
        .filter(|size| (1..4096).contains(&size.0) && (1..4096).contains(&size.1))
}

fn apple(font: &Font, glyph: u16) -> Option<(&[u8], [i32; 4])> {
    let table = font.table(b"sbix")?;
    let mut best: Option<(u16, Bytes<'_>)> = None;
    for at in 0..table.offset(4)?.min(64) {
        let strike = table.from(table.offset(8 + at * 4)?)?;
        let size = strike.u16(0).filter(|size| *size > 0)?;
        if better(size, best.map(|best| best.0)) {
            best = Some((size, strike));
        }
    }
    let (pixels, strike) = best?;
    let mut glyph = glyph;
    // An entry may name another glyph with the same picture.
    for _ in 0..4 {
        let at = 4 + usize::from(glyph) * 4;
        let (start, end) = (strike.offset(at)?, strike.offset(at + 4)?);
        let entry = strike.part(start, end.checked_sub(start)?)?;
        match entry.0.get(4..8)? {
            b"dupe" => glyph = entry.u16(8)?,
            b"png " => {
                let png = &entry.0[8..];
                let (width, height) = size(png)?;
                let scaled = |value: i32| value * 1000 / i32::from(pixels);
                let place = [entry.i16(0)?, entry.i16(2)?].map(i32::from);
                // The font moves its pictures below the line with the box of the empty outline.
                let down = -scaled(height) / 6;
                return Some((
                    png,
                    [scaled(place[0]), scaled(place[1]) + down, scaled(width), scaled(height)],
                ));
            }
            _ => return None,
        }
    }
    None
}

fn google(font: &Font, glyph: u16) -> Option<(&[u8], [i32; 4])> {
    let (places, data) = (font.table(b"CBLC")?, font.table(b"CBDT")?);
    let mut best: Option<(u16, Bytes<'_>)> = None;
    for at in 0..places.offset(4)?.min(64) {
        let strike = places.part(8 + at * 48, 48)?;
        let size = u16::from(strike.u8(45)?);
        if size > 0 && better(size, best.map(|best| best.0)) {
            best = Some((size, strike));
        }
    }
    let (pixels, strike) = best?;
    let list = places.from(strike.offset(0)?)?;
    for at in 0..strike.offset(8)?.min(4096) {
        let (first, last) = (list.u16(at * 8)?, list.u16(at * 8 + 2)?);
        if !(first..=last).contains(&glyph) {
            continue;
        }
        let part = list.from(list.offset(at * 8 + 4)?)?;
        let index = usize::from(glyph - first);
        let (start, end) = match part.u16(0)? {
            1 => (part.offset(8 + index * 4)?, part.offset(12 + index * 4)?),
            2 => (part.offset(8)? * index, part.offset(8)? * (index + 1)),
            3 => (usize::from(part.u16(8 + index * 2)?), usize::from(part.u16(10 + index * 2)?)),
            _ => return None,
        };
        let entry = data.part(part.offset(4)?.checked_add(start)?, end.checked_sub(start)?)?;
        // 17: small measures and the file; 18: large measures and the file; 19: the file alone.
        let (left, top, skip) = match part.u16(2)? {
            17 => (entry.u8(2)? as i8, entry.u8(3)? as i8, 9),
            18 => (entry.u8(2)? as i8, entry.u8(3)? as i8, 12),
            19 => (0, strike.u8(16)? as i8, 4),
            _ => return None,
        };
        let png = entry.0.get(skip..)?;
        let (width, height) = size(png)?;
        let scaled = |value: i32| value * 1000 / i32::from(pixels);
        return Some((
            png,
            [scaled(left.into()), scaled(i32::from(top) - height), scaled(width), scaled(height)],
        ));
    }
    None
}
