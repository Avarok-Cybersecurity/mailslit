//! What is drawn on one page: the operators of ISO 32000-1, 8 and 9.

use crate::object::number;
use crate::shape::Shape;
use crate::text::{Glyph, Source};
use crate::used::Used;
use alloc::vec::Vec;

/// Red, green and blue.
pub type Color = [u8; 3];

/// A place on a page in points (1/72 inch), counted from its upper left corner.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    /// From the left edge of the page.
    pub x: f32,
    /// From the upper edge of the page.
    pub y: f32,
    /// To the right.
    pub width: f32,
    /// Downwards.
    pub height: f32,
}

pub(crate) struct Content {
    pub out: Vec<u8>,
    pub height: f32,
    fill: Option<Color>,
}

/// The font in the page's resources, and what has to be done to its glyphs.
#[derive(PartialEq, Clone, Copy)]
struct Setting {
    font: (char, u32),
    embolden: bool,
    slant: bool,
}

impl Content {
    pub fn new(height: f32) -> Self {
        Content { out: Vec::new(), height, fill: None }
    }

    fn numbers(&mut self, values: &[f32], operator: &str) {
        for &value in values {
            number(&mut self.out, value);
            self.out.push(b' ');
        }
        self.out.extend_from_slice(operator.as_bytes());
        self.out.push(b'\n');
    }

    fn fill(&mut self, color: Color) {
        if self.fill != Some(color) {
            self.numbers(&color.map(|part| f32::from(part) / 255.0), "rg");
            self.fill = Some(color);
        }
    }

    pub fn rect(&mut self, rect: Rect, color: Color) {
        self.fill(color);
        self.numbers(&[rect.x, self.height - rect.y - rect.height, rect.width, rect.height], "re");
        self.out.extend_from_slice(b"f\n");
    }

    fn path(&mut self, shape: &Shape) {
        shape.path(self.height, |values, operator| self.numbers(values, operator));
    }

    /// Draws the part of a shape that is within a rectangle.
    pub fn shape(&mut self, shape: &Shape, color: Color, within: Option<Rect>) {
        self.fill(color);
        if let Some(within) = within {
            self.out.extend_from_slice(b"q\n");
            self.path(&Shape::new(within, Default::default()));
            self.out.extend_from_slice(b"W n\n");
        }
        self.path(shape);
        match shape.line {
            Some(line) => {
                self.path(&shape.inner([line; 4]));
                self.out.extend_from_slice(b"f*\n");
            }
            None => self.out.extend_from_slice(b"f\n"),
        }
        if within.is_some() {
            self.out.extend_from_slice(b"Q\n");
        }
    }

    pub fn picture(&mut self, name: usize, shape: &Shape) {
        let rect = shape.rect;
        self.out.extend_from_slice(b"q\n");
        if shape.is_round() {
            self.path(shape);
            self.out.extend_from_slice(b"W n\n");
        }
        let bottom = self.height - rect.y - rect.height;
        self.numbers(&[rect.width, 0.0, 0.0, rect.height, rect.x, bottom], "cm");
        self.out.extend_from_slice(alloc::format!("/I{name} Do\nQ\n").as_bytes());
    }

    /// Draws glyphs from left to right; `y` is the line on which they stand.
    pub fn text(
        &mut self,
        mut x: f32,
        y: f32,
        size: f32,
        color: Color,
        glyphs: &[Glyph],
        used: &mut Used,
    ) {
        self.fill(color);
        let mut rest = glyphs;
        while let Some(first) = rest.first() {
            let (setting, _) = place(first, used);
            let length = rest.iter().take_while(|glyph| place(glyph, used).0 == setting).count();
            let (part, others) = rest.split_at(length);
            self.run(x, y, size, color, setting, part, used);
            x += part.iter().map(|glyph| glyph.advance).sum::<f32>() * size;
            rest = others;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn run(
        &mut self,
        x: f32,
        y: f32,
        size: f32,
        color: Color,
        setting: Setting,
        glyphs: &[Glyph],
        used: &mut Used,
    ) {
        self.out.extend_from_slice(b"BT\n");
        self.out
            .extend_from_slice(alloc::format!("/{}{} ", setting.font.0, setting.font.1).as_bytes());
        self.numbers(&[size], "Tf");
        if setting.embolden {
            self.numbers(&color.map(|part| f32::from(part) / 255.0), "RG");
            self.numbers(&[size * 0.03], "w");
            self.numbers(&[2.0], "Tr");
        }
        let slant = if setting.slant { 0.2126 } else { 0.0 };
        self.numbers(&[1.0, 0.0, slant, 1.0, x, self.height - y], "Tm");
        self.out.extend_from_slice(b"[<");
        for glyph in glyphs {
            let (_, code) = place(glyph, used);
            let digits = if setting.font.0 == 'H' { 4 } else { 2 };
            self.out.extend_from_slice(alloc::format!("{code:0digits$X}").as_bytes());
            let moved = (glyph.natural - glyph.advance) * 1000.0;
            if !(-0.5..0.5).contains(&moved) {
                self.out.push(b'>');
                number(&mut self.out, moved);
                self.out.push(b'<');
            }
        }
        self.out.extend_from_slice(b">]TJ\n");
        if setting.embolden {
            self.numbers(&[0.0], "Tr");
        }
        self.out.extend_from_slice(b"ET\n");
    }
}

/// The setting for a glyph and its code there.
fn place(glyph: &Glyph, used: &mut Used) -> (Setting, u32) {
    let plain = |font| Setting { font, embolden: false, slant: false };
    match glyph.source {
        Source::Standard { font, code } => {
            used.standard[usize::from(font)] = true;
            (plain(('F', u32::from(font))), u32::from(code))
        }
        Source::Host { font, glyph: number, embolden, slant } => {
            (Setting { font: ('H', font), embolden, slant }, used.host(font, number, glyph.text))
        }
        Source::Drawn(drawing) => {
            let (font, code) = used.drawn(drawing, glyph);
            (plain(('D', font)), code)
        }
    }
}
