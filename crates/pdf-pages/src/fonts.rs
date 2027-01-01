//! Choosing a font for each character.

use crate::font::Font;
use crate::text::{
    arabic, is_invisible, is_wide, mirrored, standard, Drawing, Glyph, Source, Style,
};
use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;

/// The fonts of the host. This crate opens no files: it asks for a font when a character needs one.
///
/// Characters of European languages in Latin letters, arrows and many signs never ask.
pub trait FontSource {
    /// Numbers of the fonts that could have the character, the best one first.
    fn candidates(&self, c: char, style: Style) -> Vec<u32>;

    /// The font with this number. It is asked for once.
    fn load(&self, number: u32) -> Option<Font>;
}

/// No fonts at all.
impl FontSource for () {
    fn candidates(&self, _: char, _: Style) -> Vec<u32> {
        Vec::new()
    }

    fn load(&self, _: u32) -> Option<Font> {
        None
    }
}

pub(crate) struct Fonts {
    source: Box<dyn FontSource>,
    loaded: BTreeMap<u32, Option<Font>>,
    found: BTreeMap<(char, Style), Option<Glyph>>,
}

impl Fonts {
    pub fn new(source: Box<dyn FontSource>) -> Self {
        Fonts { source, loaded: BTreeMap::new(), found: BTreeMap::new() }
    }

    pub fn get(&self, number: u32) -> Option<&Font> {
        self.loaded.get(&number)?.as_ref()
    }

    /// The glyphs of a text in the order in which they stand on the page, from left to right.
    pub fn glyphs(&mut self, text: &str, style: Style, rightwards: bool) -> Vec<Glyph> {
        if rightwards && !text.chars().any(|c| matches!(c, '\u{600}'..='\u{8ff}')) {
            return text.chars().filter_map(|c| self.glyph(c, c, style)).collect();
        }
        let mut out: Vec<Glyph> = arabic::shape(text)
            .into_iter()
            .filter_map(|(drawn, written)| {
                let drawn = if rightwards { drawn } else { mirrored(drawn) };
                let glyph = self.glyph(drawn, written.0, style)?;
                // Readers turn text around letter by letter, also within a glyph that stands for two.
                let text = match written {
                    (first, Some(second)) if !rightwards => (second, Some(first)),
                    _ => written,
                };
                Some(Glyph { text, ..glyph })
            })
            .collect();
        if !rightwards {
            out.reverse();
        }
        out
    }

    /// The glyph for `drawn`, or for `written` where a font lacks the shape that was asked for.
    fn glyph(&mut self, drawn: char, written: char, style: Style) -> Option<Glyph> {
        if is_invisible(drawn) {
            return None;
        }
        if let Some(glyph) = standard::find(drawn, style) {
            return Some(glyph);
        }
        let host = self.host(drawn, style).or_else(|| self.host(written, style));
        let other = if drawn.is_whitespace() {
            standard::find(' ', style)
        } else {
            standard::greek(written)
        };
        Some(host.or(other).unwrap_or_else(|| {
            let wide = is_wide(written);
            let source = Source::Drawn(Drawing::Missing { wide });
            Glyph::new(source, written, if wide { 1.0 } else { 0.6 })
        }))
    }

    fn host(&mut self, c: char, style: Style) -> Option<Glyph> {
        if let Some(found) = self.found.get(&(c, style)) {
            return *found;
        }
        let found = self.source.candidates(c, style).into_iter().find_map(|number| {
            let source = &self.source;
            let font = self.loaded.entry(number).or_insert_with(|| source.load(number)).as_ref()?;
            let glyph = font.glyph(c)?;
            let advance = f32::from(font.width(glyph)) / 1000.0;
            let source = if font.has_bitmaps() {
                font.bitmap(glyph)?;
                Source::Drawn(Drawing::Bitmap { font: number, glyph })
            } else {
                let (embolden, slant) =
                    (style.bold && !font.is_bold(), style.italic && !font.is_italic());
                Source::Host { font: number, glyph, embolden, slant }
            };
            Some(Glyph::new(source, c, advance))
        });
        self.found.insert((c, style), found);
        found
    }
}
