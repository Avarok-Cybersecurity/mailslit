//! The 14 standard fonts: which character has which code in them, and how wide it is.

use super::letters::COMPOSED;
use super::signs::{Sign, DINGBATS, SYMBOL};
use super::widths::{Widths, SANS, SANS_BOLD, SERIF, SERIF_BOLD, SERIF_BOLD_ITALIC, SERIF_ITALIC};
use super::{Drawing, Family, Glyph, Source, Style};
use alloc::vec::Vec;

/// The names, in the order of their numbers: three designs of four styles each, then the signs.
pub(crate) const NAMES: [&str; 14] = [
    "Helvetica",
    "Helvetica-Bold",
    "Helvetica-Oblique",
    "Helvetica-BoldOblique",
    "Times-Roman",
    "Times-Bold",
    "Times-Italic",
    "Times-BoldItalic",
    "Courier",
    "Courier-Bold",
    "Courier-Oblique",
    "Courier-BoldOblique",
    "Symbol",
    "ZapfDingbats",
];
pub(crate) const TEXT_FONTS: u8 = 12;

/// The characters of the standard fonts that code page 1252 lacks, with the codes from 1 on.
pub(crate) const EXTRA: [(char, &str); 13] = [
    ('\u{2d8}', "breve"),
    ('\u{2c7}', "caron"),
    ('\u{2d9}', "dotaccent"),
    ('\u{2dd}', "hungarumlaut"),
    ('\u{2db}', "ogonek"),
    ('\u{2da}', "ring"),
    ('\u{131}', "dotlessi"),
    ('\u{141}', "Lslash"),
    ('\u{142}', "lslash"),
    ('\u{2212}', "minus"),
    ('\u{fb01}', "fi"),
    ('\u{fb02}', "fl"),
    ('\u{2044}', "fraction"),
];
/// Their widths: the seven that change with the font. The six signs before them always have 333.
const EXTRA_WIDTHS: [[u16; 7]; 6] = [
    [278, 556, 222, 584, 500, 500, 167],
    [278, 611, 278, 584, 611, 611, 167],
    [278, 611, 278, 564, 556, 556, 167],
    [278, 667, 278, 570, 556, 556, 167],
    [278, 556, 278, 675, 500, 500, 167],
    [278, 611, 278, 606, 556, 556, 167],
];
const HIGH: [char; 32] = [
    '\u{20ac}', '\0', '\u{201a}', '\u{192}', '\u{201e}', '\u{2026}', '\u{2020}', '\u{2021}',
    '\u{2c6}', '\u{2030}', '\u{160}', '\u{2039}', '\u{152}', '\0', '\u{17d}', '\0', '\0',
    '\u{2018}', '\u{2019}', '\u{201c}', '\u{201d}', '\u{2022}', '\u{2013}', '\u{2014}', '\u{2dc}',
    '\u{2122}', '\u{161}', '\u{203a}', '\u{153}', '\0', '\u{17e}', '\u{178}',
];

pub(crate) fn font(style: Style) -> u8 {
    let family = match style.family {
        Family::Sans => 0,
        Family::Serif => 4,
        Family::Mono => 8,
    };
    family + u8::from(style.bold) + 2 * u8::from(style.italic)
}

fn table(font: u8) -> (usize, &'static Widths) {
    match font {
        0 | 2 => (0, &SANS),
        1 | 3 => (1, &SANS_BOLD),
        4 => (2, &SERIF),
        5 => (3, &SERIF_BOLD),
        6 => (4, &SERIF_ITALIC),
        _ => (5, &SERIF_BOLD_ITALIC),
    }
}

/// The code of a character in the text fonts.
pub(crate) fn code(c: char) -> Option<u8> {
    match c {
        ' '..='~' | '\u{a0}'..='\u{ff}' => Some(c as u8),
        '\0' => None,
        // Other spaces and hyphens that look the same.
        '\u{202f}' => Some(0xa0),
        '\u{2010}' | '\u{2011}' => Some(b'-'),
        _ => {
            let high = HIGH.iter().position(|&other| other == c).map(|at| at as u8 + 128);
            high.or_else(|| EXTRA.iter().position(|(other, _)| *other == c).map(|at| at as u8 + 1))
        }
    }
}

/// The width of a code, in thousandths of the font size.
pub(crate) fn width(font: u8, code: u8) -> u16 {
    if font >= TEXT_FONTS {
        let signs = if font == TEXT_FONTS { SYMBOL } else { DINGBATS };
        return signs.iter().find(|sign| sign.1 == code).map_or(0, |sign| sign.2);
    }
    if (8..TEXT_FONTS).contains(&font) {
        return 600;
    }
    let (at, widths) = table(font);
    match code {
        32.. => widths[usize::from(code) - 32],
        7..=13 => EXTRA_WIDTHS[at][usize::from(code) - 7],
        _ => 333,
    }
}

fn glyph(font: u8, code: u8, c: char) -> Glyph {
    let advance = f32::from(width(font, code)) / 1000.0;
    Glyph::new(Source::Standard { font, code }, c, advance)
}

/// A glyph that every reader can draw, whatever fonts there are.
pub(crate) fn find(c: char, style: Style) -> Option<Glyph> {
    let font = font(style);
    if let Some(code) = code(c) {
        return Some(glyph(font, code, c));
    }
    if let Ok(at) = COMPOSED.binary_search_by_key(&c, |letter| letter.0) {
        let advance = f32::from(width(font, COMPOSED[at].1)) / 1000.0;
        let source = Source::Drawn(Drawing::Composed { font, letter: c });
        return Some(Glyph::new(source, c, advance));
    }
    match c {
        '\u{370}'..='\u{3ff}' => None,
        _ => sign(c),
    }
}

/// The letters without accents of the Greek alphabet: upright, with serifs, and only if no other font has them.
pub(crate) fn greek(c: char) -> Option<Glyph> {
    sign(c)
}

fn sign(c: char) -> Option<Glyph> {
    let find =
        |signs: &[Sign]| signs.binary_search_by_key(&c, |sign| sign.0).ok().map(|at| signs[at].1);
    find(SYMBOL)
        .map(|code| glyph(TEXT_FONTS, code, c))
        .or_else(|| find(DINGBATS).map(|code| glyph(TEXT_FONTS + 1, code, c)))
}

/// What the codes of the two sign fonts stand for, for searching.
pub(crate) fn signs(font: u8) -> Vec<(u8, char)> {
    let signs = if font == TEXT_FONTS { SYMBOL } else { DINGBATS };
    signs.iter().map(|sign| (sign.1, sign.0)).collect()
}

/// The parts of a composed letter: two codes, and how far the second one is moved right and up.
pub(crate) fn composed(font: u8, letter: char) -> Option<(u8, u8, i32, i32)> {
    let at = COMPOSED.binary_search_by_key(&letter, |entry| entry.0).ok()?;
    let (_, base, mark) = COMPOSED[at];
    let wide = |code: u8| i32::from(width(font, code));
    // In these four letters the caron is written like an apostrophe behind the letter.
    if matches!(letter, '\u{10f}' | '\u{13d}' | '\u{13e}' | '\u{165}') {
        let right = if letter == '\u{13d}' { 380 } else { wide(base) - 60 };
        return Some((base, code('\u{2019}')?, right, 0));
    }
    let below = matches!(mark, '\u{2db}' | '\u{b8}' | ',');
    let serif = (4..8).contains(&font);
    // From the height of small letters to that of capital ones.
    let high = if base.is_ascii_uppercase()
        || matches!(base, b'h' | b'b' | b'd' | b'f' | b'k' | b'l' | b't')
    {
        if serif {
            212
        } else {
            195
        }
    } else {
        0
    };
    let mark = code(mark)?;
    let right = (wide(base) - wide(mark)) / 2
        + if below && letter as u32 <= 0x173 { wide(base) / 8 } else { 0 };
    let down = if mark == b',' { -230 } else { 0 };
    let base = if base == b'i' && !below { code('\u{131}')? } else { base };
    Some((base, mark, right, if below { down } else { high }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_codes_are_those_of_code_page_1252() {
        for (c, expected) in
            [('A', 65), ('\u{20ac}', 128), ('\u{e9}', 233), ('\u{2019}', 146), ('\u{2c7}', 2)]
        {
            assert_eq!(code(c), Some(expected));
        }
        assert_eq!((code('\u{416}'), code('\0'), code('\n')), (None, None, None));
    }

    #[test]
    fn every_font_knows_the_width_of_every_code() {
        for font in 0..8 {
            for c in ('\u{20}'..'\u{2fff}').filter(|&c| c != '\u{7f}') {
                if let Some(code) = code(c) {
                    assert!(
                        (130..=1100).contains(&width(font, code)),
                        "{font} {c:?} {}",
                        width(font, code)
                    );
                }
            }
        }
    }

    #[test]
    fn letters_of_european_languages_need_no_font() {
        let alphabets = "\u{105}\u{107}\u{119}\u{142}\u{144}\u{15b}\u{17a}\u{17c}\u{10d}\u{10f}\u{11b}\u{148}\u{159}\
            \u{165}\u{16f}\u{151}\u{171}\u{103}\u{219}\u{21b}\u{11f}\u{131}\u{130}\u{15f}\u{101}\u{113}\u{12b}\u{137}";
        for c in alphabets.chars() {
            let glyph = find(c, Style::default()).unwrap_or_else(|| panic!("{c}"));
            assert!(glyph.advance > 0.2);
            if let Source::Drawn(Drawing::Composed { font, letter }) = glyph.source {
                assert!(composed(font, letter).is_some());
            }
        }
    }

    #[test]
    fn the_tables_can_be_searched() {
        for table in [SYMBOL, DINGBATS] {
            assert!(table.windows(2).all(|two| two[0].0 < two[1].0));
        }
        assert!(COMPOSED.windows(2).all(|two| two[0].0 < two[1].0));
        assert!(
            find('\u{2192}', Style::default()).is_some()
                && find('\u{2714}', Style::default()).is_some()
        );
        assert!(find('\u{3b1}', Style::default()).is_none() && greek('\u{3b1}').is_some());
    }
}
