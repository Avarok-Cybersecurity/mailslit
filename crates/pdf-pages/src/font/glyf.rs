//! TrueType outlines: a file with only the glyphs that a document uses, without their hints for small screens.

use super::data::Bytes;
use super::Font;
use alloc::vec::Vec;

const INSTRUCTIONS: u16 = 0x100;
/// Glyphs that are put together from others may not grow without end.
const MOST_GLYPHS: usize = 65_000;

pub(super) fn subset(font: &Font, wanted: &[u16]) -> Option<Vec<u8>> {
    let mut glyphs = wanted.to_vec();
    let (mut outlines, mut places, mut metrics) = (Vec::new(), Vec::new(), Vec::new());
    let mut numbers: alloc::collections::BTreeMap<u16, u16> =
        glyphs.iter().zip(0..).map(|(&glyph, at)| (glyph, at)).collect();
    let mut at = 0;
    while at < glyphs.len() {
        places.extend((outlines.len() as u32).to_be_bytes());
        let outline = outline(font, glyphs[at]).unwrap_or_default();
        let from = outlines.len();
        outlines.extend(without_hints(outline).unwrap_or_default());
        renumber(&mut outlines[from..], |glyph| {
            *numbers.entry(glyph).or_insert_with(|| {
                glyphs.push(glyph);
                glyphs.len() as u16 - 1
            })
        });
        outlines.resize(outlines.len().next_multiple_of(4), 0);
        metrics.extend(metric(font, glyphs[at]));
        at += 1;
        if glyphs.len() > MOST_GLYPHS {
            return None;
        }
    }
    places.extend((outlines.len() as u32).to_be_bytes());
    let count = (glyphs.len() as u16).to_be_bytes();
    let mut head = font.table(b"head")?.0.get(..54)?.to_vec();
    head[8..12].fill(0);
    head[50..52].copy_from_slice(&[0, 1]);
    let mut hhea = font.table(b"hhea")?.0.get(..36)?.to_vec();
    hhea[34..36].copy_from_slice(&count);
    let mut maxp = font.table(b"maxp")?.0.get(..32)?.to_vec();
    maxp[4..6].copy_from_slice(&count);
    // No hints, so that nothing that they would need is asked for.
    maxp[14..28].copy_from_slice(&[0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    Some(file(&[
        (b"glyf", outlines),
        (b"head", head),
        (b"hhea", hhea),
        (b"hmtx", metrics),
        (b"loca", places),
        (b"maxp", maxp),
    ]))
}

fn outline(font: &Font, glyph: u16) -> Option<Bytes<'_>> {
    let (places, outlines) = (font.table(b"loca")?, font.table(b"glyf")?);
    let at = usize::from(glyph);
    let (start, end) = if font.table(b"head")?.u16(50)? == 0 {
        (usize::from(places.u16(at * 2)?) * 2, usize::from(places.u16(at * 2 + 2)?) * 2)
    } else {
        (places.offset(at * 4)?, places.offset(at * 4 + 4)?)
    };
    outlines.part(start, end.checked_sub(start)?)
}

fn metric(font: &Font, glyph: u16) -> [u8; 4] {
    let table = font.table(b"hmtx").unwrap_or_default();
    let (at, last) = (usize::from(glyph), usize::from(font.metrics) - 1);
    let width = table.u16(at.min(last) * 4).unwrap_or(0).to_be_bytes();
    let side = if at <= last { at * 4 + 2 } else { (last + 1) * 4 + (at - last - 1) * 2 };
    let side = table.u16(side).unwrap_or(0).to_be_bytes();
    [width[0], width[1], side[0], side[1]]
}

fn without_hints(outline: Bytes<'_>) -> Option<Vec<u8>> {
    let contours = outline.i16(0)?;
    if contours < 0 {
        return Some(outline.0[..parts(outline)?.1].to_vec());
    }
    let at = 10 + contours as usize * 2;
    let length = usize::from(outline.u16(at)?);
    let mut out = outline.0.get(..at)?.to_vec();
    out.extend([0, 0]);
    out.extend_from_slice(outline.from(at + 2 + length)?.0);
    Some(out)
}

/// The places of the parts of a glyph that is put together, and the end of the last one.
fn parts(outline: Bytes<'_>) -> Option<(Vec<usize>, usize)> {
    let (mut at, mut places) = (10, Vec::new());
    loop {
        let flags = outline.u16(at)?;
        places.push(at);
        let numbers = if flags & 1 != 0 { 4 } else { 2 };
        let scales = match flags & 0xc8 {
            0x08 => 2,
            0x40 => 4,
            0x80 => 8,
            _ => 0,
        };
        at += 4 + numbers + scales;
        if flags & 0x20 == 0 {
            return (at <= outline.0.len()).then_some((places, at));
        }
    }
}

fn renumber(outline: &mut [u8], mut number: impl FnMut(u16) -> u16) {
    let data = Bytes(outline);
    if data.i16(0).is_none_or(|contours| contours >= 0) {
        return;
    }
    for at in parts(data).map(|(places, _)| places).unwrap_or_default() {
        let flags = u16::from_be_bytes([outline[at], outline[at + 1]]) & !INSTRUCTIONS;
        let glyph = number(u16::from_be_bytes([outline[at + 2], outline[at + 3]]));
        outline[at..at + 2].copy_from_slice(&flags.to_be_bytes());
        outline[at + 2..at + 4].copy_from_slice(&glyph.to_be_bytes());
    }
}

fn sum(data: &[u8]) -> u32 {
    data.chunks(4).fold(0, |sum: u32, part| {
        let mut word = [0; 4];
        word[..part.len()].copy_from_slice(part);
        sum.wrapping_add(u32::from_be_bytes(word))
    })
}

/// A font file of these tables, which have to be sorted by name.
fn file(tables: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
    let count = tables.len() as u16;
    let power = 1u16 << (15 - count.leading_zeros());
    let mut out = alloc::vec![0, 1, 0, 0];
    for value in [count, power * 16, power.trailing_zeros() as u16, (count - power) * 16] {
        out.extend(value.to_be_bytes());
    }
    let (mut at, mut head) = (12 + tables.len() * 16, 0);
    for (name, data) in tables {
        if *name == b"head" {
            head = at;
        }
        out.extend_from_slice(*name);
        for value in [sum(data), at as u32, data.len() as u32] {
            out.extend(value.to_be_bytes());
        }
        at += data.len().next_multiple_of(4);
    }
    for (_, data) in tables {
        out.extend_from_slice(data);
        out.resize(out.len().next_multiple_of(4), 0);
    }
    let whole = 0xb1b0_afba_u32.wrapping_sub(sum(&out));
    out[head + 8..head + 12].copy_from_slice(&whole.to_be_bytes());
    out
}
