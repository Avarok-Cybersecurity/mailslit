//! Writing a Compact Font Format file with a few glyphs of another one.

use super::cff::{dictionary, Compact, Index, SUBRS};
use super::charstring::Calls;
use super::data::Bytes;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;

pub(super) fn subset(table: Bytes<'_>, glyphs: &[u16]) -> Option<Vec<u8>> {
    let font = Compact::read(table)?;
    let outlines = glyphs
        .iter()
        .map(|&glyph| font.glyphs.get(usize::from(glyph)))
        .collect::<Option<Vec<_>>>()?;
    let designs = glyphs.iter().map(|&glyph| font.design_of(glyph)).collect::<Option<Vec<_>>>()?;
    let kept: Vec<usize> = designs.iter().copied().collect::<BTreeSet<_>>().into_iter().collect();
    let mut calls: Vec<Calls<'_>> =
        kept.iter().map(|&at| Calls::new(font.routines, font.designs[at].routines)).collect();
    let mut all = false;
    for (outline, design) in outlines.iter().zip(&designs) {
        let at = kept.binary_search(design).ok()?;
        all |= calls[at].follow(outline).is_none();
    }
    let shared: BTreeSet<usize> =
        calls.iter().flat_map(|calls| &calls.shared_used).copied().collect();

    let mut out = alloc::vec![1, 0, 4, 4];
    out.extend(index(&[b"F"]));
    // The places in the top dictionary are always written with five bytes, so that its length is known.
    let top = |places: [usize; 4]| {
        let mut top = alloc::vec![248, 27, 248, 28, 139, 12, 30];
        top.extend_from_slice(font.matrix.unwrap_or_default());
        number(&mut top, glyphs.len());
        top.extend([12, 34]);
        for (place, operator) in places.into_iter().zip([&[15][..], &[17], &[12, 36], &[12, 37]]) {
            number(&mut top, place);
            top.extend_from_slice(operator);
        }
        index(&[&top])
    };
    let start = out.len();
    out.extend(top([0; 4]));
    out.extend(index(&["Adobe", "Identity"]));
    out.extend(routines(font.routines, &shared, all));

    let charset = out.len();
    out.extend([2, 0, 1]);
    out.extend((glyphs.len().saturating_sub(2) as u16).to_be_bytes());
    let select = out.len();
    out.push(0);
    for design in &designs {
        out.push(kept.binary_search(design).ok()? as u8);
    }
    let strings = out.len();
    out.extend(index(&outlines));
    let mut fonts = Vec::new();
    for (&at, calls) in kept.iter().zip(&calls) {
        let design = &font.designs[at];
        let mut private = Vec::new();
        dictionary(design.private)?
            .iter()
            .filter(|entry| entry.operator != SUBRS)
            .for_each(|entry| private.extend_from_slice(entry.bytes));
        if design.routines.count > 0 {
            let length = private.len() + 6;
            number(&mut private, length);
            private.push(SUBRS as u8);
        }
        let mut font = design.matrix.unwrap_or_default().to_vec();
        number(&mut font, private.len());
        number(&mut font, out.len());
        font.push(18);
        fonts.push(font);
        out.extend(private);
        if design.routines.count > 0 {
            out.extend(routines(design.routines, &calls.own_used, all));
        }
    }
    let list = out.len();
    out.extend(index(&fonts));
    let top = top([charset, strings, list, select]);
    out[start..start + top.len()].copy_from_slice(&top);
    Some(out)
}

fn number(out: &mut Vec<u8>, value: usize) {
    out.push(29);
    out.extend((value as u32).to_be_bytes());
}

/// The same numbers of routines, and nothing in those that no glyph calls.
fn routines(from: Index<'_>, used: &BTreeSet<usize>, all: bool) -> Vec<u8> {
    let kept: Vec<&[u8]> = (0..from.count)
        .map(|at| if all || used.contains(&at) { from.get(at).unwrap_or_default() } else { &[] })
        .collect();
    index(&kept)
}

fn index<T: AsRef<[u8]>>(items: &[T]) -> Vec<u8> {
    let mut out = (items.len() as u16).to_be_bytes().to_vec();
    if items.is_empty() {
        return out;
    }
    let total: usize = items.iter().map(|item| item.as_ref().len()).sum();
    let size = (1..4).find(|size| total + 1 < 1 << (8 * size)).unwrap_or(4);
    out.push(size as u8);
    let mut at = 1u32;
    for length in core::iter::once(0).chain(items.iter().map(|item| item.as_ref().len())) {
        at += length as u32;
        out.extend_from_slice(&at.to_be_bytes()[4 - size..]);
    }
    items.iter().for_each(|item| out.extend_from_slice(item.as_ref()));
    out
}
