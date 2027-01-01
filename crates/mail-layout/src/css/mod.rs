//! The part of CSS that mails use.

mod apply;
mod colors;
mod defaults;
mod edges;
mod fonts;
mod selector;
mod sheet;
mod values;

pub(crate) use apply::apply_all;
pub(crate) use defaults::{defaults, presentation};
pub(crate) use sheet::Sheet;
pub(crate) use values::{Length, Marker, Signs};

use alloc::string::String;
use pdf_pages::{Color, Style};

/// How an element takes part in the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Display {
    None,
    Inline,
    InlineBlock,
    Block,
    ListItem,
    Table,
    Row,
    /// `thead`, `tbody`, `tfoot`.
    Rows,
    Cell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Align {
    Left,
    Center,
    Right,
    Justify,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Vertical {
    Baseline,
    Top,
    Middle,
    Bottom,
    Sub,
    Super,
}

/// Top, right, bottom and left.
pub(crate) type Sides<T> = [T; 4];

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Border {
    pub width: f32,
    pub color: Option<Color>,
    pub visible: bool,
}

impl Border {
    pub fn size(self) -> f32 {
        if self.visible {
            self.width
        } else {
            0.0
        }
    }
}

/// What is known about the looks of an element. Lengths are in points.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Look {
    // Handed down to the elements inside.
    pub font: Style,
    pub size: f32,
    pub color: Color,
    pub line: LineHeight,
    pub align: Align,
    /// Where the blocks inside stand: `align` moves them too, and `text-align` only the lines.
    pub blocks: Align,
    pub indent: f32,
    pub underline: bool,
    pub strike: bool,
    pub keep_spaces: bool,
    pub keep_lines: bool,
    pub no_wrap: bool,
    pub uppercase: bool,
    pub leftwards: bool,
    pub hidden: bool,
    /// The fonts of Word that hold signs in the places of letters.
    pub signs: Option<Signs>,
    pub marker: Marker,
    pub collapse: bool,
    pub spacing: f32,
    pub shift: f32,
    // Only for the element itself.
    /// Where it stands, by what the element around it says about blocks.
    pub placed: Align,
    pub display: Display,
    pub background: Option<Color>,
    pub margin: Sides<Length>,
    pub padding: Sides<Length>,
    pub border: Sides<Border>,
    /// How round the corners are: upper left, upper right, lower right, lower left.
    pub corners: [Length; 4],
    /// What is inside ends at the border.
    pub clipped: bool,
    /// It may have no height.
    pub flat: bool,
    pub width: Length,
    pub height: Length,
    pub most_width: Length,
    pub vertical: Vertical,
    /// What a table hands to its cells.
    pub cell_padding: Option<f32>,
    pub cell_border: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum LineHeight {
    Normal,
    Times(f32),
    Points(f32),
}

impl Look {
    /// What the page begins with.
    pub fn page() -> Self {
        Look {
            font: Style { family: pdf_pages::Family::Serif, ..Style::default() },
            size: 12.0,
            color: [0; 3],
            line: LineHeight::Normal,
            align: Align::Left,
            blocks: Align::Left,
            placed: Align::Left,
            indent: 0.0,
            underline: false,
            strike: false,
            keep_spaces: false,
            keep_lines: false,
            no_wrap: false,
            uppercase: false,
            leftwards: false,
            hidden: false,
            signs: None,
            marker: Marker::Disc,
            collapse: false,
            spacing: 1.5,
            shift: 0.0,
            display: Display::Inline,
            background: None,
            margin: [Length::Points(0.0); 4],
            padding: [Length::Points(0.0); 4],
            border: [Border::default(); 4],
            corners: [Length::Points(0.0); 4],
            clipped: false,
            flat: false,
            width: Length::Auto,
            height: Length::Auto,
            most_width: Length::Auto,
            vertical: Vertical::Baseline,
            cell_padding: None,
            cell_border: false,
        }
    }

    /// What an element inside begins with.
    pub fn inherit(&self) -> Self {
        let page = Look::page();
        Look {
            placed: self.blocks,
            display: page.display,
            background: None,
            margin: page.margin,
            padding: page.padding,
            border: page.border,
            corners: page.corners,
            clipped: false,
            flat: false,
            width: page.width,
            height: page.height,
            most_width: page.most_width,
            vertical: page.vertical,
            ..self.clone()
        }
    }
}

/// `name: value` pairs, without comments. `!important` is taken off and told.
pub(crate) fn declarations(text: &str) -> impl Iterator<Item = (String, &str, bool)> {
    split(text, ';').filter_map(|part| {
        let (name, value) = part.split_once(':')?;
        let value = value.trim();
        let (value, important) = match value.to_ascii_lowercase().strip_suffix("!important") {
            Some(rest) => (value[..rest.len()].trim_end(), true),
            None => (value, false),
        };
        Some((name.trim().to_ascii_lowercase(), value, important))
    })
}

/// The parts between separators that are neither in quotes nor in brackets.
pub(crate) fn split(text: &str, separator: char) -> impl Iterator<Item = &str> {
    let mut rest = Some(text);
    core::iter::from_fn(move || {
        let text = rest?;
        let (mut quote, mut depth) = (None, 0u32);
        for (at, c) in text.char_indices() {
            match (quote, c) {
                (Some(open), _) => {
                    if c == open {
                        quote = None;
                    }
                }
                (None, '"' | '\'') => quote = Some(c),
                (None, '(') => depth += 1,
                (None, ')') => depth = depth.saturating_sub(1),
                (None, _) if c == separator && depth == 0 => {
                    rest = Some(&text[at + c.len_utf8()..]);
                    return Some(&text[..at]);
                }
                _ => {}
            }
        }
        rest = None;
        Some(text)
    })
}

#[cfg(test)]
mod tests;
