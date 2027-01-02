//! BMP files without compression: palettes of 1, 4 and 8 bits, 24 and 32 bits.

use super::{u16_le, u32_le, Claim, Picture};

pub(super) fn read(file: &[u8], claim: &mut Claim<'_>) -> Option<Picture> {
    let (start, header) = (u32_le(file, 10)? as usize, u32_le(file, 14)? as usize);
    let (width, height) = (u32_le(file, 18)?, u32_le(file, 22)? as i32);
    let (upwards, rows) = (height > 0, height.unsigned_abs());
    let (bits, packing) = (usize::from(u16_le(file, 28)?), u32_le(file, 30)?);
    // 3 names the places of the colours; with 32 bits nearly every writer uses the usual ones.
    if header < 40 || !matches!((bits, packing), (1 | 4 | 8 | 24 | 32, 0) | (32, 3)) {
        return None;
    }
    let colors = file.get(14usize.checked_add(header)?..)?;
    let (width, rows) = (width as usize, rows as usize);
    let line = width.checked_mul(bits)?.div_ceil(32) * 4;
    // Nothing is packed: the whole picture is in the file, or it is no picture.
    file.get(start..start.checked_add(line.checked_mul(rows)?)?)?;
    let count = claim.pixels(width as u32, rows as u32)?;
    let mut rgba = alloc::vec![255u8; count * 4];
    for y in 0..rows {
        let from = start.checked_add(line * if upwards { rows - 1 - y } else { y })?;
        let data = file.get(from..from.checked_add(line)?)?;
        for x in 0..width {
            let color = if bits >= 24 {
                &data[x * bits / 8..]
            } else {
                let index =
                    data[x * bits / 8] >> (8 - bits - x * bits % 8) & (((1u16 << bits) - 1) as u8);
                colors.get(usize::from(index) * 4..)?.get(..3)?
            };
            let to = (y * width + x) * 4;
            rgba[to..to + 3].copy_from_slice(&[color[2], color[1], color[0]]);
        }
    }
    Some(Picture::from_rgba(width as u32, rows as u32, rgba))
}
