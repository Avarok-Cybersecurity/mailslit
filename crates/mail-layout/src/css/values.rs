//! Lengths and colours.

use super::colors::COLORS;
use pdf_pages::Color;

/// A length that may depend on what is around it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Length {
    Auto,
    Points(f32),
    /// A part of the width around it.
    Part(f32),
}

impl Length {
    /// In points, where `whole` is the width around; `None` for auto.
    pub fn resolve(self, whole: f32) -> Option<f32> {
        match self {
            Length::Auto => None,
            Length::Points(points) => Some(points),
            Length::Part(part) => Some(whole * part),
        }
    }

    pub fn or_zero(self, whole: f32) -> f32 {
        self.resolve(whole).unwrap_or(0.0)
    }
}

/// A number and what stands behind it. No length in a mail is longer than a hundred pages.
fn number(text: &str) -> Option<(f32, &str)> {
    let end = text
        .bytes()
        .position(|byte| !matches!(byte, b'0'..=b'9' | b'.' | b'-' | b'+'))
        .unwrap_or(text.len());
    let value: f32 = text[..end].parse().ok()?;
    Some((value.clamp(-100_000.0, 100_000.0), text[end..].trim()))
}

/// A length of CSS. `size` is the font size that `em` means. Plain numbers are taken as pixels, as browsers do in old HTML.
pub(crate) fn length(text: &str, size: f32) -> Option<Length> {
    let text = text.trim();
    if text.eq_ignore_ascii_case("auto") {
        return Some(Length::Auto);
    }
    let (value, unit) = number(text)?;
    let unit = unit.to_ascii_lowercase();
    Some(Length::Points(match unit.as_str() {
        "%" => return Some(Length::Part(value / 100.0)),
        "" | "px" => value * 0.75,
        "pt" => value,
        "pc" => value * 12.0,
        "in" => value * 72.0,
        "cm" => value * 72.0 / 2.54,
        "mm" => value * 7.2 / 2.54,
        "em" => value * size,
        "rem" => value * 12.0,
        "ex" | "ch" => value * size / 2.0,
        "vw" => value * 5.4,
        _ => return None,
    }))
}

pub(crate) fn points(text: &str, size: f32) -> Option<f32> {
    match length(text, size)? {
        Length::Points(points) => Some(points),
        _ => None,
    }
}

/// The size of a font: a length, a part of the size around it, or a word.
pub(crate) fn font_size(text: &str, around: f32) -> Option<f32> {
    let size = match text.to_ascii_lowercase().as_str() {
        "xx-small" => 6.75,
        "x-small" => 7.5,
        "small" => 9.75,
        "medium" => 12.0,
        "large" => 13.5,
        "x-large" => 18.0,
        "xx-large" => 24.0,
        "smaller" => around / 1.2,
        "larger" => around * 1.2,
        _ => match length(text, around)? {
            Length::Points(points) => points,
            Length::Part(part) => around * part,
            Length::Auto => return None,
        },
    };
    // Nothing is smaller than can be drawn, or larger than a page.
    (size >= 0.0).then(|| size.min(400.0))
}

/// A colour. `transparent` is no colour, and colours that let much through are mixed with white.
pub(crate) fn color(text: &str) -> Option<Option<Color>> {
    let text = text.trim().to_ascii_lowercase();
    if text == "transparent" {
        return Some(None);
    }
    if let Some(digits) = text.strip_prefix('#') {
        return hex(digits).map(Some);
    }
    if let Ok(at) = COLORS.binary_search_by_key(&text.as_str(), |color| color.0) {
        let [_, red, green, blue] = COLORS[at].1.to_be_bytes();
        return Some(Some([red, green, blue]));
    }
    if let Some(inner) =
        text.strip_prefix("rgb").and_then(|rest| rest.trim_start_matches('a').strip_prefix('('))
    {
        return rgb(inner.strip_suffix(')')?);
    }
    // Old HTML writes the digits alone.
    (text.len() == 6).then(|| hex(&text)).flatten().map(Some)
}

fn hex(digits: &str) -> Option<Color> {
    let value = u32::from_str_radix(digits, 16).ok()?;
    match digits.len() {
        3 => Some([8, 4, 0].map(|shift| ((value >> shift) & 15) as u8 * 17)),
        6 => Some([16, 8, 0].map(|shift| (value >> shift) as u8)),
        8 => Some([24, 16, 8].map(|shift| (value >> shift) as u8)),
        _ => None,
    }
}

fn rgb(inner: &str) -> Option<Option<Color>> {
    let mut parts = inner.split([',', ' ', '/']).filter(|part| !part.is_empty());
    let mut next = |whole: f32| -> Option<f32> {
        let (value, unit) = number(parts.next()?)?;
        Some(if unit == "%" { value * whole / 100.0 } else { value })
    };
    let color = [next(255.0)?, next(255.0)?, next(255.0)?];
    let cover = next(1.0).unwrap_or(1.0).clamp(0.0, 1.0);
    if cover == 0.0 {
        return Some(None);
    }
    Some(Some(
        color.map(|part| (part.clamp(0.0, 255.0) * cover + 255.0 * (1.0 - cover) + 0.5) as u8),
    ))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Signs {
    Symbol,
    Wingdings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Marker {
    None,
    Disc,
    Circle,
    Square,
    Decimal,
    LowerAlpha,
    UpperAlpha,
    LowerRoman,
    UpperRoman,
}
