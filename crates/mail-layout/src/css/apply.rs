//! What each declaration changes.

use super::edges::{one_side, sides};
use super::fonts::{family, font};
use super::values::{color, font_size, length, points};
use super::{split, Align, Display, Length, LineHeight, Look, Marker, Vertical};
use alloc::vec::Vec;

/// Applies declarations from the weakest to the strongest. The font comes first, because lengths depend on it.
pub(crate) fn apply_all<'a>(
    look: &mut Look,
    around: &Look,
    all: impl Iterator<Item = (&'a str, &'a str, bool)>,
) {
    let mut all: Vec<_> = all.collect();
    all.sort_by_key(|(name, _, important)| (!matches!(*name, "font" | "font-size"), *important));
    for (name, value, _) in all {
        apply(look, around, name, value);
    }
    // Lines that only the list of an inbox shows are often hidden this way.
    if look.clipped && look.flat {
        look.display = Display::None;
    }
}

/// Applies one declaration. Those that are unknown or that make no sense change nothing.
pub(crate) fn apply(look: &mut Look, around: &Look, name: &str, value: &str) {
    let word = value.trim().to_ascii_lowercase();
    if word == "inherit" && name != "background" {
        return;
    }
    match name {
        "color" => {
            if let Some(Some(color)) = color(&word) {
                look.color = color;
            }
        }
        "background" | "background-color" => {
            if let Some(color) = split(value.trim(), ' ').find_map(color) {
                look.background = color;
            }
        }
        "font" => font(look, around, value),
        "font-family" => family(look, value),
        "font-size" => look.size = font_size(&word, around.size).unwrap_or(look.size),
        "font-weight" => {
            look.font.bold = match word.as_str() {
                "bold" | "bolder" => true,
                "normal" | "lighter" => false,
                _ => word.parse().map_or(look.font.bold, |weight: f32| weight >= 600.0),
            }
        }
        "font-style" => look.font.italic = matches!(word.as_str(), "italic" | "oblique"),
        "text-decoration" | "text-decoration-line" => {
            look.underline = word.contains("underline");
            look.strike = word.contains("line-through");
        }
        "text-transform" => look.uppercase = word == "uppercase",
        "text-align" => {
            if let Some(wanted) = align(&word) {
                let moves = word.starts_with("-webkit-");
                (look.align, look.blocks) = (wanted, if moves { wanted } else { Align::Left });
            }
        }
        "text-indent" => look.indent = points(&word, look.size).unwrap_or(look.indent),
        "line-height" => look.line = line_height(&word, look.size).unwrap_or(look.line),
        "white-space" => {
            look.keep_spaces = word.starts_with("pre") && word != "pre-line";
            look.keep_lines = word.starts_with("pre");
            look.no_wrap = matches!(word.as_str(), "nowrap" | "pre");
        }
        "direction" => look.leftwards = word == "rtl",
        "visibility" => look.hidden = word == "hidden",
        "display" => look.display = display(&word, look.display),
        "vertical-align" => vertical(look, around, &word),
        "list-style" | "list-style-type" => {
            look.marker = word.split_ascii_whitespace().find_map(marker).unwrap_or(look.marker);
        }
        "border-collapse" => look.collapse = word == "collapse",
        "border-spacing" => {
            look.spacing = word.split(' ').next().and_then(|one| points(one, 12.0)).unwrap_or(1.5)
        }
        "border-radius" => {
            // Behind a slash stand radii for the other direction, which are not read.
            let across = word.split('/').next().unwrap_or_default();
            look.corners = sides(across, |part| length(part, look.size)).unwrap_or(look.corners)
        }
        "border-top-left-radius" => corner(look, 0, &word),
        "border-top-right-radius" => corner(look, 1, &word),
        "border-bottom-right-radius" => corner(look, 2, &word),
        "border-bottom-left-radius" => corner(look, 3, &word),
        "overflow" => look.clipped = matches!(word.as_str(), "hidden" | "clip" | "auto" | "scroll"),
        "width" => look.width = length(&word, look.size).unwrap_or(look.width),
        "height" => look.height = length(&word, look.size).unwrap_or(look.height),
        "max-height" => look.flat = points(&word, look.size) == Some(0.0),
        "opacity" => look.hidden |= word.parse() == Ok(0.0f32),
        "max-width" => look.most_width = length(&word, look.size).unwrap_or(Length::Auto),
        "margin" => {
            look.margin = sides(&word, |part| length(part, look.size)).unwrap_or(look.margin)
        }
        "padding" => {
            look.padding = sides(&word, |part| length(part, look.size)).unwrap_or(look.padding)
        }
        "mso-hide" => {
            if word == "all" {
                look.display = Display::None;
            }
        }
        _ => one_side(look, name, &word),
    }
}

fn corner(look: &mut Look, at: usize, word: &str) {
    let radius = word.split_ascii_whitespace().next().and_then(|one| length(one, look.size));
    look.corners[at] = radius.unwrap_or(look.corners[at]);
}

pub(super) fn align(word: &str) -> Option<Align> {
    Some(match word {
        "left" | "start" => Align::Left,
        "right" | "end" => Align::Right,
        "center" | "middle" | "-webkit-center" => Align::Center,
        "justify" => Align::Justify,
        _ => return None,
    })
}

pub(super) fn line_height(word: &str, size: f32) -> Option<LineHeight> {
    if word == "normal" {
        return Some(LineHeight::Normal);
    }
    if let Ok(times) = word.parse::<f32>() {
        return (0.0..100.0).contains(&times).then_some(LineHeight::Times(times));
    }
    match length(word, size)? {
        Length::Points(points) => (points >= 0.0).then_some(LineHeight::Points(points)),
        Length::Part(part) => Some(LineHeight::Points(size * part.max(0.0))),
        Length::Auto => None,
    }
}

fn display(word: &str, now: Display) -> Display {
    match word {
        "none" => Display::None,
        "inline" => Display::Inline,
        "inline-block" | "inline-table" | "inline-flex" => Display::InlineBlock,
        "block" | "flex" | "grid" | "flow-root" => Display::Block,
        "list-item" => Display::ListItem,
        "table" => Display::Table,
        "table-row" => Display::Row,
        "table-row-group" | "table-header-group" | "table-footer-group" => Display::Rows,
        "table-cell" => Display::Cell,
        _ => now,
    }
}

fn vertical(look: &mut Look, around: &Look, word: &str) {
    look.vertical = match word {
        "top" | "text-top" => Vertical::Top,
        "middle" => Vertical::Middle,
        "bottom" | "text-bottom" => Vertical::Bottom,
        "sub" => Vertical::Sub,
        "super" => Vertical::Super,
        _ => Vertical::Baseline,
    };
    look.shift = around.shift
        + match look.vertical {
            Vertical::Sub => around.size * -0.2,
            Vertical::Super => around.size / 3.0,
            _ => 0.0,
        };
}

pub(super) fn marker(word: &str) -> Option<Marker> {
    Some(match word {
        "none" => Marker::None,
        "disc" => Marker::Disc,
        "circle" => Marker::Circle,
        "square" => Marker::Square,
        "decimal" | "1" => Marker::Decimal,
        "lower-alpha" | "lower-latin" => Marker::LowerAlpha,
        "upper-alpha" | "upper-latin" => Marker::UpperAlpha,
        "lower-roman" => Marker::LowerRoman,
        "upper-roman" => Marker::UpperRoman,
        _ => return None,
    })
}
