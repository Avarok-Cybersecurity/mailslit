//! What a document has used of its fonts, and the objects that describe it.

use crate::font::{Font, Subset};
use crate::fonts::Fonts;
use crate::image::{Allowance, Picture};
use crate::object::{Objects, Ref};
use crate::pictures;
use crate::text::{standard, Drawing, Glyph};
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

type Text = (char, Option<char>);

#[derive(Default)]
struct Host {
    numbers: BTreeMap<(u16, Text), u32>,
    glyphs: Vec<u16>,
    texts: Vec<Text>,
}

#[derive(Default)]
pub(crate) struct Used {
    pub standard: [bool; 14],
    hosts: BTreeMap<u32, Host>,
    drawn: Vec<(Drawing, Text, f32)>,
    codes: BTreeMap<(Drawing, Text), usize>,
}

impl Used {
    /// The code of a glyph in the part of the font that the file will hold.
    pub fn host(&mut self, font: u32, glyph: u16, text: Text) -> u32 {
        let host = self.hosts.entry(font).or_insert_with(|| Host {
            glyphs: alloc::vec![0],
            texts: alloc::vec![('\0', None)],
            ..Host::default()
        });
        let next = host.glyphs.len() as u32;
        // No font has more glyphs than two bytes can name.
        if next > 65_000 {
            return 0;
        }
        *host.numbers.entry((glyph, text)).or_insert_with(|| {
            host.glyphs.push(glyph);
            host.texts.push(text);
            next
        })
    }

    /// The font of small drawings and the code in it. Each holds 256 of them.
    pub fn drawn(&mut self, drawing: Drawing, glyph: &Glyph) -> (u32, u32) {
        let at = *self.codes.entry((drawing, glyph.text)).or_insert_with(|| {
            self.drawn.push((drawing, glyph.text, glyph.natural));
            self.drawn.len() - 1
        });
        if let Drawing::Composed { font, .. } = drawing {
            self.standard[usize::from(font)] = true;
        }
        (at as u32 / 256, at as u32 % 256)
    }

    /// The characters that got an empty box.
    pub fn missing(&self) -> Vec<char> {
        let missing = |drawing: &Drawing| matches!(drawing, Drawing::Missing { .. });
        self.drawn
            .iter()
            .filter(|(drawing, ..)| missing(drawing))
            .map(|(_, text, _)| text.0)
            .collect()
    }

    /// Writes the fonts and gives the entries of the `/Font` dictionary.
    pub fn write(&self, objects: &mut Objects, fonts: &Fonts) -> String {
        let mut list = String::new();
        for font in (0..14u8).filter(|font| self.standard[usize::from(*font)]) {
            let _ = write!(list, "/F{font} {}", standard_font(objects, font));
        }
        // The composed letters use the standard fonts, but not the other way round.
        let plain = list.clone();
        for (number, host) in &self.hosts {
            if let Some(at) = fonts.get(*number).and_then(|font| host_font(objects, font, host)) {
                let _ = write!(list, "/H{number} {at}");
            }
        }
        for (number, part) in self.drawn.chunks(256).enumerate() {
            let _ = write!(list, "/D{number} {}", drawn_font(objects, fonts, part, &plain));
        }
        list
    }
}

fn standard_font(objects: &mut Objects, font: u8) -> Ref {
    let name = standard::NAMES[usize::from(font)];
    let mut body = alloc::format!("<</Type/Font/Subtype/Type1/BaseFont/{name}");
    if font >= standard::TEXT_FONTS {
        let texts: Vec<_> = standard::signs(font)
            .into_iter()
            .map(|(code, c)| (u32::from(code), (c, None)))
            .collect();
        let _ = write!(body, "/ToUnicode {}>>", to_unicode(objects, &texts, 2));
        return objects.add(&body);
    }
    let widths: Vec<u16> = (1..=255).map(|code| standard::width(font, code)).collect();
    let _ = write!(body, "/FirstChar 1/LastChar 255/Widths{}", list(&widths));
    body.push_str("/Encoding<</Type/Encoding/BaseEncoding/WinAnsiEncoding/Differences[1");
    for (_, name) in standard::EXTRA {
        let _ = write!(body, "/{name}");
    }
    body.push_str("]>>>>");
    objects.add(&body)
}

fn list(values: &[u16]) -> String {
    let mut out = String::from("[");
    for value in values {
        let _ = write!(out, "{value} ");
    }
    out.pop();
    out.push(']');
    out
}

/// The table with which a reader finds the characters of the codes. `digits` is the length of a code.
fn to_unicode(objects: &mut Objects, texts: &[(u32, Text)], digits: usize) -> Ref {
    let mut map = String::from("/CIDInit/ProcSet findresource begin 12 dict begin begincmap\n");
    map.push_str("/CIDSystemInfo<</Registry(Adobe)/Ordering(UCS)/Supplement 0>>def\n");
    map.push_str("/CMapName/Adobe-Identity-UCS def/CMapType 2 def\n1 begincodespacerange\n");
    let _ =
        write!(map, "<{0:00$X}><{1:0$X}>\nendcodespacerange\n", digits, (1u32 << (4 * digits)) - 1);
    for part in texts.chunks(100) {
        let _ = writeln!(map, "{} beginbfchar", part.len());
        for (code, (first, second)) in part {
            let _ = write!(map, "<{code:0digits$X}><");
            for c in core::iter::once(first).chain(second) {
                for unit in c.encode_utf16(&mut [0; 2]) {
                    let _ = write!(map, "{unit:04X}");
                }
            }
            map.push_str(">\n");
        }
        map.push_str("endbfchar\n");
    }
    map.push_str("endcmap CMapName currentdict/CMap defineresource pop end end\n");
    objects.stream("", map.as_bytes())
}

fn host_font(objects: &mut Objects, font: &Font, host: &Host) -> Option<Ref> {
    let (kind, file) = match font.subset(&host.glyphs)? {
        Subset::TrueType(file) => {
            let entries = alloc::format!("/Length1 {}", file.len());
            (
                "2/CIDToGIDMap/Identity",
                alloc::format!("/FontFile2 {}", objects.stream(&entries, &file)),
            )
        }
        Subset::Compact(file) => {
            ("0", alloc::format!("/FontFile3 {}", objects.stream("/Subtype/CIDFontType0C", &file)))
        }
    };
    // Six letters before the name mark a part of a font; they only have to differ within a file.
    let mut rest = objects.next();
    let mut name = String::from("/");
    for _ in 0..6 {
        name.push(char::from(b'A' + (rest % 26) as u8));
        rest /= 26;
    }
    name.push_str("+Embedded");
    let (up, down) = (font.scaled(font.ascent.into()), font.scaled(font.descent.into()));
    let descriptor = objects.add(&alloc::format!(
        "<</Type/FontDescriptor/FontName{name}/Flags {}/FontBBox[-1000 {down} 2000 {up}]/ItalicAngle {}/Ascent {up}\
         /Descent {down}/CapHeight {}/StemV {}{file}>>",
        if font.is_italic() { 68 } else { 4 },
        if font.is_italic() { -12 } else { 0 },
        up * 3 / 4,
        if font.is_bold() { 140 } else { 80 },
    ));
    let widths: Vec<u16> = host.glyphs.iter().map(|&glyph| font.width(glyph)).collect();
    let inner = objects.add(&alloc::format!(
        "<</Type/Font/Subtype/CIDFontType{kind}/BaseFont{name}/CIDSystemInfo<</Registry(Adobe)/Ordering(Identity)\
         /Supplement 0>>/FontDescriptor {descriptor}/DW 1000/W[0{}]>>",
        list(&widths)
    ));
    let texts: Vec<_> = (0..).zip(host.texts.iter().copied()).skip(1).collect();
    let map = to_unicode(objects, &texts, 4);
    Some(objects.add(&alloc::format!(
        "<</Type/Font/Subtype/Type0/BaseFont{name}/Encoding/Identity-H/DescendantFonts[{inner}]/ToUnicode {map}>>"
    )))
}

fn empty_box(body: &mut String, width: u16) {
    // A glyph can be narrower than the space that a box leaves on its sides.
    let inner = width.max(300) - 120;
    let _ = write!(body, "60 0 {inner} 700 re 100 40 {} 620 re f*", inner - 80);
}

fn drawn_font(
    objects: &mut Objects,
    fonts: &Fonts,
    part: &[(Drawing, Text, f32)],
    plain: &str,
) -> Ref {
    let (mut procedures, mut names, mut pictures) = (String::new(), String::new(), String::new());
    let (mut widths, mut allowance) = (Vec::new(), Allowance::for_glyphs());
    for (code, (drawing, _, width)) in part.iter().enumerate() {
        let width = (width * 1000.0 + 0.5) as u16;
        widths.push(width);
        let mut body = alloc::format!("{width} 0 d0\n");
        match *drawing {
            Drawing::Missing { .. } => empty_box(&mut body, width),
            Drawing::Composed { font, letter } => {
                let (base, mark, right, up) = standard::composed(font, letter).unwrap_or_default();
                let _ = write!(
                    body,
                    "BT/F{font} 1000 Tf <{base:02X}> Tj ET BT/F{font} 1000 Tf {right} {up} Td <{mark:02X}> Tj ET"
                );
            }
            Drawing::Bitmap { font, glyph } => {
                let found = fonts.get(font).and_then(|font| font.bitmap(glyph));
                let found = found.and_then(|(file, place)| {
                    Some((Picture::read(file, &mut allowance).ok()?, place))
                });
                if let Some((picture, [x, y, width, height])) = found {
                    let _ = write!(pictures, "/I{code} {}", pictures::write(objects, &picture));
                    let _ = write!(body, "q {width} 0 0 {height} {x} {y} cm/I{code} Do Q");
                } else {
                    empty_box(&mut body, width);
                }
            }
        }
        let _ = write!(names, "/g{code}");
        let _ = write!(procedures, "/g{code} {}", objects.stream("", body.as_bytes()));
    }
    let texts: Vec<_> = (0..).zip(part.iter().map(|(_, text, _)| *text)).collect();
    let map = to_unicode(objects, &texts, 2);
    objects.add(&alloc::format!(
        "<</Type/Font/Subtype/Type3/FontBBox[0 0 0 0]/FontMatrix[.001 0 0 .001 0 0]/CharProcs<<{procedures}>>\
         /Encoding<</Type/Encoding/Differences[0{names}]>>/FirstChar 0/LastChar {}/Widths{}/ToUnicode {map}\
         /Resources<</Font<<{plain}>>/XObject<<{pictures}>>>>>>",
        part.len() - 1,
        list(&widths)
    ))
}
