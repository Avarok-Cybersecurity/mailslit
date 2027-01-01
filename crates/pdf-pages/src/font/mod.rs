//! Font files of the host: TrueType and OpenType, alone or in collections.

mod bitmap;
mod cff;
mod cff_write;
mod charstring;
mod cmap;
mod data;
mod glyf;

use alloc::collections::BTreeMap;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::ops::Range;
use data::Bytes;

/// One font of a file.
#[derive(Clone)]
pub struct Font {
    file: Arc<Vec<u8>>,
    tables: BTreeMap<[u8; 4], Range<usize>>,
    units: u16,
    metrics: u16,
    glyphs: u16,
    bold: bool,
    italic: bool,
    pub(crate) ascent: i16,
    pub(crate) descent: i16,
}

/// A part of a font that holds only what a document uses.
pub(crate) enum Subset {
    /// A TrueType file.
    TrueType(Vec<u8>),
    /// A bare Compact Font Format file whose glyphs are found by number.
    Compact(Vec<u8>),
}

impl Font {
    /// The fonts of a file, in the order of the file. Empty for damaged files, for fonts without outlines
    /// or pictures that this crate knows, and for those whose maker does not allow embedding.
    pub fn read_all(file: Vec<u8>) -> Vec<Font> {
        let file = Arc::new(file);
        let data = Bytes(&file);
        let starts: Vec<usize> = match data.0.get(..4) {
            Some(b"ttcf") => {
                let count = data.u32(8).unwrap_or(0).min(256) as usize;
                (0..count).filter_map(|at| data.offset(12 + at * 4)).collect()
            }
            _ => alloc::vec![0],
        };
        starts.into_iter().filter_map(|start| Font::read(&file, start)).collect()
    }

    fn read(file: &Arc<Vec<u8>>, start: usize) -> Option<Font> {
        let data = Bytes(file);
        if !matches!(data.u32(start)?, 0x0001_0000 | 0x7472_7565 | 0x4f54_544f) {
            return None;
        }
        let mut tables = BTreeMap::new();
        for at in 0..usize::from(data.u16(start + 4)?) {
            let entry = data.part(start + 12 + at * 16, 16)?;
            let (from, length) = (entry.offset(8)?, entry.offset(12)?);
            if data.part(from, length).is_some() {
                tables.insert(entry.0[..4].try_into().ok()?, from..from + length);
            }
        }
        let table = |name: &[u8; 4]| tables.get(name).map(|range| Bytes(&file[range.clone()]));
        let (head, hhea) = (table(b"head")?, table(b"hhea")?);
        let units = head.u16(18).filter(|units| (16..=16384).contains(units))?;
        let style = head.u16(44)?;
        // Bit 1: no embedding at all; bit 8: only whole files; bit 9: only the pictures in it.
        let rights = table(b"OS/2").and_then(|table| table.u16(8)).unwrap_or(0);
        let drawn = (tables.contains_key(b"glyf") && tables.contains_key(b"loca"))
            || tables.contains_key(b"CFF ")
            || tables.contains_key(b"sbix")
            || tables.contains_key(b"CBDT");
        if !drawn || rights & 0xf == 2 || rights & 0x300 != 0 || !tables.contains_key(b"cmap") {
            return None;
        }
        Some(Font {
            units,
            metrics: hhea.u16(34)?.max(1),
            glyphs: table(b"maxp")?.u16(4)?,
            bold: style & 1 != 0,
            italic: style & 2 != 0,
            ascent: hhea.i16(4)?,
            descent: hhea.i16(6)?,
            file: Arc::clone(file),
            tables,
        })
    }

    fn table(&self, name: &[u8; 4]) -> Option<Bytes<'_>> {
        self.tables.get(name).map(|range| Bytes(&self.file[range.clone()]))
    }

    /// Whether the font is a heavy one.
    pub fn is_bold(&self) -> bool {
        self.bold
    }

    /// Whether the font is a slanted one.
    pub fn is_italic(&self) -> bool {
        self.italic
    }

    /// The glyph for a character; `None` if the font lacks it.
    pub(crate) fn glyph(&self, c: char) -> Option<u16> {
        cmap::glyph(self.table(b"cmap")?, u32::from(c))
            .filter(|&glyph| glyph > 0 && glyph < self.glyphs)
    }

    /// A length of the font in thousandths of the font size.
    pub(crate) fn scaled(&self, units: i32) -> i32 {
        units * 1000 / i32::from(self.units)
    }

    pub(crate) fn width(&self, glyph: u16) -> u16 {
        let at = usize::from(glyph.min(self.metrics - 1)) * 4;
        let width = self.table(b"hmtx").and_then(|table| table.u16(at)).unwrap_or(self.units);
        self.scaled(i32::from(width)).clamp(0, 10_000) as u16
    }

    /// Whether the glyph is a picture and not an outline.
    pub(crate) fn has_bitmaps(&self) -> bool {
        self.tables.contains_key(b"sbix") || self.tables.contains_key(b"CBDT")
    }

    /// The picture of a glyph as a PNG file, and the place and the size of it in thousandths of the font size:
    /// left, bottom, width, height.
    pub(crate) fn bitmap(&self, glyph: u16) -> Option<(&[u8], [i32; 4])> {
        bitmap::find(self, glyph)
    }

    /// A font file with these glyphs, which get the numbers from 0 on in this order. The first one has to be 0.
    pub(crate) fn subset(&self, glyphs: &[u16]) -> Option<Subset> {
        if let Some(table) = self.table(b"CFF ") {
            return cff_write::subset(table, glyphs).map(Subset::Compact);
        }
        glyf::subset(self, glyphs).map(Subset::TrueType)
    }
}

#[cfg(test)]
mod tests;
