//! Which of the three designs a font name means, and the short form of all font properties.

use super::apply::line_height;
use super::values::font_size;
use super::{split, LineHeight, Look, Signs};
use alloc::string::String;
use pdf_pages::Family;

pub(super) fn font(look: &mut Look, around: &Look, value: &str) {
    let mut rest = value.trim();
    (look.font.bold, look.font.italic, look.line) = (false, false, LineHeight::Normal);
    while let Some((word, after)) = rest.split_once(' ') {
        let lower = word.to_ascii_lowercase();
        let (size, line) = lower.split_once('/').unwrap_or((&lower, ""));
        match size {
            "bold" | "bolder" | "600" | "700" | "800" | "900" => look.font.bold = true,
            "italic" | "oblique" => look.font.italic = true,
            _ => {
                if let Some(size) =
                    font_size(size, around.size).filter(|_| !matches!(size, "400" | "500" | "300"))
                {
                    look.size = size;
                    look.line = line_height(line, size).unwrap_or(LineHeight::Normal);
                    family(look, after);
                    return;
                }
            }
        }
        rest = after.trim_start();
    }
}

/// The first name that says what kind of font is meant.
pub(super) fn family(look: &mut Look, value: &str) {
    look.signs = None;
    for name in split(value, ',') {
        let name: String = name.trim().trim_matches(['"', '\'']).to_ascii_lowercase();
        let is = |names: &[&str]| names.iter().any(|other| name.contains(other));
        look.font.family = match name.as_str() {
            "symbol" => {
                look.signs = Some(Signs::Symbol);
                return;
            }
            "wingdings" => {
                look.signs = Some(Signs::Wingdings);
                return;
            }
            _ if is(&[
                "sans",
                "arial",
                "helvetica",
                "calibri",
                "verdana",
                "tahoma",
                "segoe",
                "trebuchet",
                "aptos",
            ]) =>
            {
                Family::Sans
            }
            _ if is(&["courier", "mono", "consolas", "menlo", "lucida console", "terminal"]) => {
                Family::Mono
            }
            _ if is(&[
                "serif",
                "times",
                "georgia",
                "cambria",
                "garamond",
                "palatino",
                "book antiqua",
            ]) =>
            {
                Family::Serif
            }
            _ if is(&[
                "roboto", "open", "lato", "inter", "system", "geneva", "lucida", "gothic",
                "century", "ui",
            ]) =>
            {
                Family::Sans
            }
            _ => continue,
        };
        return;
    }
}
