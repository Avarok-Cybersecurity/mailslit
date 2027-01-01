//! What a layout engine gives back: everything that is drawn, on one page without end.

use alloc::string::String;
use alloc::vec::Vec;
use pdf_pages::{Color, Glyph, PictureId, Rect, Shape};

/// Something at its place, in points from the upper left corner of the strip.
#[derive(Debug, Clone)]
pub enum Item {
    /// A filled rectangle.
    Rect(Rect, Color),
    /// A filled rectangle with round corners, or a line along its edge.
    Shape(Shape, Color),
    /// A part of a line of text.
    Text(Text),
    /// A picture, which may have round corners.
    Picture(Shape, PictureId),
    /// A part that leads to an address.
    Link(Rect, String),
}

/// A part of a line of text.
#[derive(Debug, Clone)]
pub struct Text {
    /// Where the first glyph begins.
    pub x: f32,
    /// The line on which the glyphs stand.
    pub y: f32,
    /// The size of the font.
    pub size: f32,
    /// The colour.
    pub color: Color,
    /// From left to right.
    pub glyphs: Vec<Glyph>,
}

impl Text {
    /// The width of the text.
    pub fn width(&self) -> f32 {
        self.glyphs.iter().map(|glyph| glyph.advance).sum::<f32>() * self.size
    }
}

/// A page as long as its content.
#[derive(Debug, Clone, Default)]
pub struct Strip {
    /// In the order in which they are drawn.
    pub items: Vec<Item>,
    /// How far the content reaches down.
    pub height: f32,
    /// How far the content reaches to the right, which may be more than was asked for.
    pub width: f32,
}

impl Item {
    pub(crate) fn shift(&mut self, right: f32, down: f32) {
        match self {
            Item::Text(text) => {
                text.x += right;
                text.y += down;
            }
            Item::Rect(rect, _)
            | Item::Link(rect, _)
            | Item::Shape(Shape { rect, .. }, _)
            | Item::Picture(Shape { rect, .. }, _) => {
                rect.x += right;
                rect.y += down;
            }
        }
    }

    pub(crate) fn scale(&mut self, by: f32) {
        match self {
            Item::Text(text) => {
                text.x *= by;
                text.y *= by;
                text.size *= by;
            }
            Item::Rect(rect, _) | Item::Link(rect, _) => *rect = scaled(rect, by),
            Item::Shape(shape, _) | Item::Picture(shape, _) => {
                shape.rect = scaled(&shape.rect, by);
                shape.corners = shape.corners.map(|corner| corner.map(|one| one * by));
                shape.line = shape.line.map(|line| line * by);
            }
        }
    }

    /// The part of the strip, from top to bottom, that must not be cut. Rectangles and links may be.
    pub(crate) fn whole(&self) -> Option<(f32, f32)> {
        match self {
            Item::Text(text) => Some((text.y - text.size * 0.95, text.y + text.size * 0.25)),
            Item::Picture(Shape { rect, .. }, _) => Some((rect.y, rect.y + rect.height)),
            _ => None,
        }
    }
}

fn scaled(&Rect { x, y, width, height }: &Rect, by: f32) -> Rect {
    Rect { x: x * by, y: y * by, width: width * by, height: height * by }
}
