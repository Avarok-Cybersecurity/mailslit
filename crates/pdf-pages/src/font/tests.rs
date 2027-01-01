use super::*;

/// A font made here: a square for A, two of them for B, in both kinds of outlines.
fn font(compact: bool) -> Vec<u8> {
    if compact {
        include_bytes!("../../tests/data/squares.otf")
    } else {
        &include_bytes!("../../tests/data/squares.ttf")[..]
    }
    .to_vec()
}

#[test]
fn characters_have_glyphs_and_widths() {
    for compact in [false, true] {
        let fonts = Font::read_all(font(compact));
        let font = &fonts[0];
        let glyph = font.glyph('A').unwrap();
        assert_eq!((font.width(glyph), font.glyph('Z')), (600, None));
        assert_eq!(font.width(font.glyph('\u{1f600}').unwrap()), 700);
    }
}

#[test]
fn a_subset_is_a_font_again() {
    let font = &Font::read_all(font(false))[0];
    let wanted = font.glyph('B').unwrap();
    let Some(Subset::TrueType(file)) = font.subset(&[0, wanted]) else { panic!() };
    let data = Bytes(&file);
    // B is made of A, which came along with a new number.
    let maxp = (0..6).find(|at| &file[12 + at * 16..][..4] == b"maxp").unwrap();
    assert_eq!(data.u16(data.offset(12 + maxp * 16 + 8).unwrap() + 4), Some(3));
    assert!(file.len() < 700);
}

#[test]
fn a_compact_subset_keeps_what_it_calls() {
    let font = &Font::read_all(font(true))[0];
    let Some(Subset::Compact(file)) = font.subset(&[0, font.glyph('B').unwrap()]) else { panic!() };
    let read = cff::Compact::read(Bytes(&file)).unwrap();
    assert_eq!((read.glyphs.count, read.designs.len(), read.design_of(1)), (2, 1, Some(0)));
    let mut calls = charstring::Calls::new(read.routines, read.designs[0].routines);
    assert!(calls.follow(read.glyphs.get(1).unwrap()).is_some());
}

#[test]
fn damaged_fonts_end() {
    for compact in [false, true] {
        let whole = font(compact);
        for at in 0..whole.len() {
            for bits in [0x01, 0x80, 0xff] {
                let mut broken = whole.clone();
                broken[at] ^= bits;
                for font in Font::read_all(broken) {
                    for c in ['A', 'B', '\u{1f600}'] {
                        if let Some(glyph) = font.glyph(c) {
                            font.width(glyph);
                            font.subset(&[0, glyph]);
                        }
                    }
                }
            }
            Font::read_all(whole[..at].to_vec());
        }
    }
}
