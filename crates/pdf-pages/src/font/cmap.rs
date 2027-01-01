//! The table from characters to glyphs, in the two forms that fonts use for Unicode.

use super::data::Bytes;

pub(super) fn glyph(table: Bytes<'_>, c: u32) -> Option<u16> {
    let count = usize::from(table.u16(2)?);
    let subtable = |wanted: &dyn Fn(u16, u16) -> bool| {
        (0..count.min(64)).find_map(|at| {
            let at = 4 + at * 8;
            let fits = wanted(table.u16(at)?, table.u16(at + 2)?);
            fits.then(|| table.from(table.offset(at + 4)?)).flatten()
        })
    };
    // First the tables for all of Unicode, then those for its first 65,536 characters.
    let wide = subtable(&|platform, kind| matches!((platform, kind), (3, 10) | (0, 4 | 6)));
    if let Some(found) = wide.and_then(|part| lookup(part, c)) {
        return Some(found);
    }
    lookup(subtable(&|platform, kind| matches!((platform, kind), (3, 1) | (0, 0..=3)))?, c)
}

fn lookup(part: Bytes<'_>, c: u32) -> Option<u16> {
    match part.u16(0)? {
        4 => segments(part, u16::try_from(c).ok()?),
        12 => groups(part, c),
        _ => None,
    }
}

fn segments(part: Bytes<'_>, c: u16) -> Option<u16> {
    let double = usize::from(part.u16(6)?);
    let (ends, starts) = (14, 16 + double);
    let (mut low, mut high) = (0, double / 2);
    while low < high {
        let middle = (low + high) / 2;
        if part.u16(ends + middle * 2)? < c {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    let start = part.u16(starts + low * 2)?;
    if low * 2 >= double || c < start {
        return None;
    }
    let delta = part.u16(starts + double + low * 2)?;
    let place = starts + double * 2 + low * 2;
    let glyph = match part.u16(place)? {
        0 => return Some(c.wrapping_add(delta)),
        offset => part.u16(place + usize::from(offset) + usize::from(c - start) * 2)?,
    };
    (glyph != 0).then(|| glyph.wrapping_add(delta))
}

fn groups(part: Bytes<'_>, c: u32) -> Option<u16> {
    let (mut low, mut high) = (0, part.offset(12)?);
    while low < high {
        let middle = (low + high) / 2;
        let group = part.part(16usize.checked_add(middle.checked_mul(12)?)?, 12)?;
        if group.u32(4)? < c {
            low = middle + 1;
        } else if group.u32(0)? > c {
            high = middle;
        } else {
            return u16::try_from(group.u32(8)?.checked_add(c - group.u32(0)?)?).ok();
        }
    }
    None
}
