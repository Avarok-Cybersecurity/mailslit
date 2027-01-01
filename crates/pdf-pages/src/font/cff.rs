//! Reading the Compact Font Format (Adobe Technical Note 5176): lists, dictionaries, and what a subset needs.

use super::data::Bytes;
use alloc::vec::Vec;

/// A list of byte strings.
#[derive(Clone, Copy)]
pub(super) struct Index<'a> {
    data: Bytes<'a>,
    pub count: usize,
    size: usize,
}

impl<'a> Index<'a> {
    /// The list at the beginning of `data`, and what comes behind it.
    pub fn read(data: Bytes<'a>) -> Option<(Self, Bytes<'a>)> {
        let count = usize::from(data.u16(0)?);
        if count == 0 {
            return Some((Index { data, count, size: 1 }, data.from(2)?));
        }
        let size = usize::from(data.u8(2)?);
        if !(1..=4).contains(&size) {
            return None;
        }
        let index = Index { data, count, size };
        let end = index.offset(count)?;
        Some((index, data.from(end)?))
    }

    /// Offsets count from the byte before the strings.
    fn offset(&self, at: usize) -> Option<usize> {
        let bytes = self.data.part(3 + at * self.size, self.size)?;
        let value = bytes.0.iter().fold(0usize, |value, &byte| value << 8 | usize::from(byte));
        value.checked_add(2 + (self.count + 1) * self.size)
    }

    pub fn get(&self, at: usize) -> Option<&'a [u8]> {
        if at >= self.count {
            return None;
        }
        let (start, end) = (self.offset(at)?, self.offset(at + 1)?);
        self.data.0.get(start..end)
    }
}

/// An entry of a dictionary: its operator (two bytes ones begin with 12), its numbers and its bytes.
pub(super) struct Entry<'a> {
    pub operator: u16,
    pub numbers: Vec<i32>,
    pub bytes: &'a [u8],
}

pub(super) const CHARSTRINGS: u16 = 17;
pub(super) const PRIVATE: u16 = 18;
pub(super) const SUBRS: u16 = 19;
pub(super) const MATRIX: u16 = 0x0c07;
pub(super) const KEYED: u16 = 0x0c1e;
pub(super) const FONTS: u16 = 0x0c24;
pub(super) const SELECT: u16 = 0x0c25;

pub(super) fn dictionary(data: &[u8]) -> Option<Vec<Entry<'_>>> {
    let (mut out, mut numbers, mut start, mut at) = (Vec::new(), Vec::new(), 0, 0);
    let bytes = Bytes(data);
    while let Some(first) = bytes.u8(at) {
        at += 1;
        match first {
            0..=21 => {
                let mut operator = u16::from(first);
                if first == 12 {
                    operator = 0x0c00 | u16::from(bytes.u8(at)?);
                    at += 1;
                }
                let entry = Entry {
                    operator,
                    numbers: core::mem::take(&mut numbers),
                    bytes: &data[start..at],
                };
                out.push(entry);
                start = at;
            }
            28 => {
                numbers.push(i32::from(bytes.i16(at)?));
                at += 2;
            }
            29 => {
                numbers.push(bytes.u32(at)? as i32);
                at += 4;
            }
            // A real number ends with the half byte 15. Only its place counts here.
            30 => {
                while bytes.u8(at)? & 0xf != 0xf && bytes.u8(at)? >> 4 != 0xf {
                    at += 1;
                }
                at += 1;
                numbers.push(0);
            }
            32..=246 => numbers.push(i32::from(first) - 139),
            247..=250 => {
                numbers.push((i32::from(first) - 247) * 256 + i32::from(bytes.u8(at)?) + 108);
                at += 1;
            }
            251..=254 => {
                numbers.push(-(i32::from(first) - 251) * 256 - i32::from(bytes.u8(at)?) - 108);
                at += 1;
            }
            _ => return None,
        }
    }
    Some(out)
}

pub(super) fn entry<'d, 'a>(dictionary: &'d [Entry<'a>], operator: u16) -> Option<&'d Entry<'a>> {
    dictionary.iter().find(|entry| entry.operator == operator)
}

/// The glyphs of one design in the font: most fonts have one, large ones one for each writing system.
pub(super) struct Design<'a> {
    pub private: &'a [u8],
    pub matrix: Option<&'a [u8]>,
    pub routines: Index<'a>,
}

pub(super) struct Compact<'a> {
    pub glyphs: Index<'a>,
    pub routines: Index<'a>,
    pub matrix: Option<&'a [u8]>,
    pub designs: Vec<Design<'a>>,
    select: Option<Bytes<'a>>,
}

impl<'a> Compact<'a> {
    pub fn read(data: Bytes<'a>) -> Option<Self> {
        let (_, rest) = Index::read(data.from(usize::from(data.u8(2)?))?)?;
        let (tops, rest) = Index::read(rest)?;
        let (_, rest) = Index::read(rest)?;
        let (routines, _) = Index::read(rest)?;
        let top = dictionary(tops.get(0)?)?;
        let place = |operator| {
            let number = *entry(&top, operator)?.numbers.last()?;
            data.from(usize::try_from(number).ok()?)
        };
        let (glyphs, _) = Index::read(place(CHARSTRINGS)?)?;
        let matrix = entry(&top, MATRIX).map(|entry| entry.bytes);
        let (designs, select) = if entry(&top, KEYED).is_some() {
            let (fonts, _) = Index::read(place(FONTS)?)?;
            let designs = (0..fonts.count)
                .map(|at| {
                    let font = dictionary(fonts.get(at)?)?;
                    let matrix = entry(&font, MATRIX).map(|entry| entry.bytes);
                    design(data, &font, matrix)
                })
                .collect::<Option<Vec<_>>>()?;
            (designs, Some(place(SELECT)?))
        } else {
            (alloc::vec![design(data, &top, None)?], None)
        };
        Some(Compact { glyphs, routines, matrix, designs, select })
    }

    /// The number of the design that a glyph belongs to.
    pub fn design_of(&self, glyph: u16) -> Option<usize> {
        let Some(select) = self.select else { return Some(0) };
        let found = match select.u8(0)? {
            0 => select.u8(1 + usize::from(glyph))?,
            3 => {
                let ranges = usize::from(select.u16(1)?);
                let at = (0..ranges)
                    .rev()
                    .find(|at| select.u16(3 + at * 3).is_some_and(|first| first <= glyph))?;
                select.u8(5 + at * 3)?
            }
            _ => return None,
        };
        (usize::from(found) < self.designs.len()).then_some(usize::from(found))
    }
}

fn design<'a>(data: Bytes<'a>, font: &[Entry<'a>], matrix: Option<&'a [u8]>) -> Option<Design<'a>> {
    let &[size, start] = entry(font, PRIVATE)?.numbers.as_slice() else { return None };
    let (size, start) = (usize::try_from(size).ok()?, usize::try_from(start).ok()?);
    let private = data.part(start, size)?;
    let routines = match entry(&dictionary(private.0)?, SUBRS) {
        Some(entry) => {
            Index::read(data.from(start + usize::try_from(*entry.numbers.last()?).ok()?)?)?.0
        }
        None => Index { data: Bytes(&[0, 0]), count: 0, size: 1 },
    };
    Some(Design { private: private.0, matrix, routines })
}
