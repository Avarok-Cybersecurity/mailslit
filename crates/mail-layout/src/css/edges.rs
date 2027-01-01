//! Margins, padding and borders.

use super::values::{color, length, points};
use super::{split, Border, Look, Sides};
use alloc::vec::Vec;

/// `margin-left`, `padding-top`, and everything that begins with `border`.
pub(super) fn one_side(look: &mut Look, name: &str, value: &str) {
    const SIDES: [&str; 4] = ["top", "right", "bottom", "left"];
    let (first, rest) = name.split_once('-').unwrap_or((name, ""));
    let (side, what) = rest.split_once('-').unwrap_or((rest, ""));
    let at = SIDES.iter().position(|other| *other == side);
    match (first, at) {
        ("margin", Some(at)) => {
            look.margin[at] = length(value, look.size).unwrap_or(look.margin[at])
        }
        ("padding", Some(at)) => {
            look.padding[at] = length(value, look.size).unwrap_or(look.padding[at])
        }
        ("border", Some(at)) => border(&mut look.border[at], what, value, look.size),
        ("border", None) if matches!(rest, "" | "width" | "style" | "color") => {
            let parts: Vec<&str> =
                if rest.is_empty() { Vec::new() } else { split(value, ' ').collect() };
            for at in 0..4 {
                let value = match parts.len() {
                    0 | 1 => value,
                    2 => parts[at % 2],
                    3 => parts[[0, 1, 2, 1][at]],
                    _ => parts[at],
                };
                border(&mut look.border[at], rest, value, look.size);
            }
        }
        _ => {}
    }
}

fn border(border: &mut Border, what: &str, value: &str, size: f32) {
    if what.is_empty() {
        *border = Border { width: 2.25, ..Border::default() };
    }
    for part in split(value, ' ').filter(|part| !part.is_empty()) {
        let width = match part {
            "thin" => Some(0.75),
            "medium" => Some(2.25),
            "thick" => Some(3.75),
            _ => points(part, size),
        };
        match part {
            "none" | "hidden" => border.visible = false,
            "solid" | "dotted" | "dashed" | "double" | "groove" | "ridge" | "inset" | "outset" => {
                border.visible = true
            }
            _ => {
                if let Some(width) = width.filter(|_| what != "color") {
                    border.width = width.clamp(0.0, 200.0);
                } else if let Some(color) = color(part) {
                    border.color = color;
                    border.visible &= color.is_some();
                }
            }
        }
    }
}

pub(super) fn sides<T: Copy>(
    value: &str,
    mut read: impl FnMut(&str) -> Option<T>,
) -> Option<Sides<T>> {
    let parts = value.split_ascii_whitespace().map(&mut read).collect::<Option<Vec<T>>>()?;
    Some(match parts[..] {
        [a] => [a; 4],
        [a, b] => [a, b, a, b],
        [a, b, c] => [a, b, c, b],
        [a, b, c, d] => [a, b, c, d],
        _ => return None,
    })
}
