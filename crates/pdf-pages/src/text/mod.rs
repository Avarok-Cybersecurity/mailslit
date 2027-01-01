//! From characters to glyphs.

pub(crate) mod arabic;
mod letters;
mod signs;
pub(crate) mod standard;
mod widths;

/// The design of a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Family {
    /// Without serifs, as Helvetica and Arial.
    #[default]
    Sans,
    /// With serifs, as Times.
    Serif,
    /// Every character as wide as the others, as Courier.
    Mono,
}

/// A design, and how it is varied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Style {
    /// The design.
    pub family: Family,
    /// Heavier.
    pub bold: bool,
    /// Slanted.
    pub italic: bool,
}

/// Where a glyph comes from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Source {
    /// A code of one of the 14 fonts that every reader brings.
    Standard { font: u8, code: u8 },
    /// A glyph of a font of the host: its key, and what the font itself does not do of the style.
    Host { font: u32, glyph: u16, embolden: bool, slant: bool },
    /// A small drawing that stands for the character.
    Drawn(Drawing),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Drawing {
    /// A letter with a sign over it, put together from two of the standard fonts.
    Composed { font: u8, letter: char },
    /// An empty box: no font at hand has the character.
    Missing { wide: bool },
    /// A picture from a colour font.
    Bitmap { font: u32, glyph: u16 },
}

/// One glyph of a text, ready to be put on a page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Glyph {
    pub(crate) source: Source,
    /// The character, and a second one where a glyph stands for two.
    pub(crate) text: (char, Option<char>),
    /// The advance that the font itself has.
    pub(crate) natural: f32,
    /// How far the next glyph is, as a part of the font size. It may be changed.
    pub advance: f32,
}

impl Glyph {
    pub(crate) fn new(source: Source, c: char, advance: f32) -> Self {
        Glyph { source, text: (c, None), natural: advance, advance }
    }

    /// The first character that the glyph stands for.
    pub fn character(&self) -> char {
        self.text.0
    }

    /// Whether no font has the character, so that an empty box is drawn. Searching still finds it.
    pub fn is_missing(&self) -> bool {
        matches!(self.source, Source::Drawn(Drawing::Missing { .. }))
    }
}

/// Characters that only steer the text and are never drawn.
pub(crate) fn is_invisible(c: char) -> bool {
    matches!(c, '\0'..='\u{1f}' | '\u{7f}'..='\u{9f}' | '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{180b}'..='\u{180e}'
        | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{fe00}'..='\u{fe0f}'
        | '\u{feff}' | '\u{e0000}'..='\u{e0fff}')
}

/// Whether the character fills a square in East Asian text, or is an emoji.
pub(crate) fn is_wide(c: char) -> bool {
    matches!(c, '\u{1100}'..='\u{115f}' | '\u{2e80}'..='\u{a4cf}' | '\u{a960}'..='\u{a97f}' | '\u{ac00}'..='\u{d7a3}'
        | '\u{f900}'..='\u{faff}' | '\u{fe30}'..='\u{fe6f}' | '\u{ff00}'..='\u{ff60}' | '\u{ffe0}'..='\u{ffe6}'
        | '\u{1f300}'..='\u{1faff}' | '\u{20000}'..='\u{3fffd}')
}

/// The bracket that stands on the other side, for text from right to left.
pub(crate) fn mirrored(c: char) -> char {
    const PAIRS: [(char, char); 6] = [
        ('(', ')'),
        ('[', ']'),
        ('{', '}'),
        ('<', '>'),
        ('\u{ab}', '\u{bb}'),
        ('\u{2039}', '\u{203a}'),
    ];
    for (left, right) in PAIRS {
        if c == left {
            return right;
        }
        if c == right {
            return left;
        }
    }
    c
}
