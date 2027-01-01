//! How elements look without any style, and what the attributes of old HTML change.

use super::apply::{align, apply};
use super::fonts::family;
use super::values::{color, length};
use super::{Align, Border, Display, Length, Look, Marker, Vertical};
use crate::html::Element;
use pdf_pages::Family;

/// The look that browsers give an element.
pub(crate) fn defaults(look: &mut Look, around: &Look, name: &str) {
    let heading = |look: &mut Look, times: f32, margin: f32| {
        look.size = around.size * times;
        look.font.bold = true;
        lines(look, look.size * margin);
    };
    look.display = match name {
        "address" | "article" | "aside" | "blockquote" | "body" | "center" | "dd" | "div"
        | "dl" | "dt" | "fieldset" | "figure" | "footer" | "form" | "h1" | "h2" | "h3" | "h4"
        | "h5" | "h6" | "header" | "hr" | "main" | "nav" | "ol" | "p" | "pre" | "section"
        | "ul" | "caption" => Display::Block,
        "li" => Display::ListItem,
        "table" => Display::Table,
        "tr" => Display::Row,
        "tbody" | "thead" | "tfoot" => Display::Rows,
        "td" | "th" => Display::Cell,
        "col" | "colgroup" | "input" | "button" | "link" | "meta" | "base" | "param" | "audio"
        | "video" | "canvas" | "map" | "area" => Display::None,
        _ => Display::Inline,
    };
    match name {
        "h1" => heading(look, 2.0, 0.67),
        "h2" => heading(look, 1.5, 0.83),
        "h3" => heading(look, 1.17, 1.0),
        "h4" => heading(look, 1.0, 1.33),
        "h5" => heading(look, 0.83, 1.67),
        "h6" => heading(look, 0.67, 2.33),
        "p" | "dl" => lines(look, look.size),
        "blockquote" | "figure" => {
            lines(look, look.size);
            (look.margin[1], look.margin[3]) = (Length::Points(30.0), Length::Points(30.0));
        }
        "ul" | "ol" => {
            lines(look, look.size);
            look.padding[3] = Length::Points(30.0);
            look.marker = match (name, around.marker) {
                ("ol", _) => Marker::Decimal,
                (_, Marker::Disc) if around.display == Display::ListItem => Marker::Circle,
                (_, Marker::Circle) if around.display == Display::ListItem => Marker::Square,
                _ => Marker::Disc,
            };
        }
        "dd" => look.margin[3] = Length::Points(30.0),
        "pre" | "xmp" | "listing" => {
            lines(look, look.size);
            (look.keep_spaces, look.keep_lines) = (true, true);
            mono(look);
        }
        "code" | "tt" | "kbd" | "samp" => mono(look),
        "b" | "strong" => look.font.bold = true,
        "i" | "em" | "cite" | "var" | "dfn" | "address" => look.font.italic = true,
        "u" | "ins" => look.underline = true,
        "s" | "strike" | "del" => look.strike = true,
        "small" => look.size = around.size / 1.2,
        "big" => look.size = around.size * 1.2,
        "sub" | "sup" => {
            look.size = around.size / 1.2;
            apply(look, around, "vertical-align", if name == "sub" { "sub" } else { "super" });
        }
        "center" => (look.align, look.blocks) = (Align::Center, Align::Center),
        "mark" => look.background = Some([255, 255, 0]),
        "th" => {
            look.font.bold = true;
            look.align = Align::Center;
        }
        "table" => {
            // Old pages rely on tables that do not take the alignment of what is around them.
            look.align = if around.align == Align::Justify { Align::Justify } else { Align::Left };
            look.blocks = Align::Left;
            (look.indent, look.cell_padding, look.cell_border) = (0.0, None, false);
            (look.collapse, look.spacing) = (false, 1.5);
        }
        "hr" => {
            lines(look, 6.0);
            look.border[0] = Border { width: 0.75, color: Some([128; 3]), visible: true };
        }
        _ => {}
    }
    if matches!(name, "td" | "th") {
        look.padding = [Length::Points(around.cell_padding.unwrap_or(0.75)); 4];
        look.vertical = Vertical::Middle;
        if around.cell_border {
            look.border = [Border { width: 0.75, color: Some([128; 3]), visible: true }; 4];
        }
    }
}

fn lines(look: &mut Look, margin: f32) {
    (look.margin[0], look.margin[2]) = (Length::Points(margin), Length::Points(margin));
}

fn mono(look: &mut Look) {
    look.font.family = Family::Mono;
    look.size *= 13.0 / 16.0;
}

/// What the attributes of an element say about its look.
pub(crate) fn presentation(look: &mut Look, around: &Look, element: &Element) {
    for (name, value) in &element.attributes {
        let tag = element.name.as_str();
        match (name.as_str(), tag) {
            ("align", "img") => {}
            ("align", "table") => {
                let auto = (Length::Auto, Length::Auto);
                match value.to_ascii_lowercase().as_str() {
                    "center" => (look.margin[1], look.margin[3]) = auto,
                    "right" => look.margin[3] = Length::Auto,
                    _ => {}
                }
            }
            ("align", _) => {
                if let Some(wanted) = align(&value.to_ascii_lowercase()) {
                    (look.align, look.blocks) = (wanted, wanted);
                }
            }
            ("valign", _) => apply(look, around, "vertical-align", value),
            ("bgcolor", _) => look.background = color(value).unwrap_or(look.background),
            ("color", "font" | "basefont") | ("text", "body") => {
                look.color = color(value).flatten().unwrap_or(look.color);
            }
            ("face", "font") => family(look, value),
            ("size", "font") => look.size = old_size(value).unwrap_or(look.size),
            ("width", "table" | "td" | "th" | "img" | "hr") => {
                look.width = length(value, 0.0).unwrap_or(look.width)
            }
            ("height", "table" | "td" | "th" | "tr" | "img") => {
                look.height = length(value, 0.0).unwrap_or(look.height)
            }
            ("nowrap", _) => look.no_wrap = true,
            ("dir", _) => {
                look.leftwards = value.eq_ignore_ascii_case("rtl");
                if look.leftwards && look.align == Align::Left {
                    look.align = Align::Right;
                }
            }
            ("hidden", _) => look.display = Display::None,
            ("cellpadding", "table") => look.cell_padding = value.trim().parse().ok().map(pixels),
            ("cellspacing", "table") => look.spacing = value.trim().parse().map_or(1.5, pixels),
            ("border", "table") => {
                let width = value.trim().parse().map_or(0.75, pixels);
                look.cell_border = width > 0.0;
                look.border = [Border { width, color: Some([128; 3]), visible: width > 0.0 }; 4];
            }
            ("type", "ol" | "ul" | "li") => {
                look.marker = match value.as_str() {
                    "a" => Marker::LowerAlpha,
                    "A" => Marker::UpperAlpha,
                    "i" => Marker::LowerRoman,
                    "I" => Marker::UpperRoman,
                    other => {
                        super::apply::marker(&other.to_ascii_lowercase()).unwrap_or(look.marker)
                    }
                }
            }
            _ => {}
        }
    }
}

fn pixels(value: f32) -> f32 {
    (value * 0.75).clamp(0.0, 1000.0)
}

/// The sizes 1 to 7 of old HTML, also as `+1` and `-1`.
fn old_size(value: &str) -> Option<f32> {
    let value = value.trim();
    let number: i32 = value.parse().ok()?;
    let number = if value.starts_with(['+', '-']) { 3i32.saturating_add(number) } else { number };
    Some([7.5, 9.75, 12.0, 13.5, 18.0, 24.0, 36.0][number.clamp(1, 7) as usize - 1])
}
