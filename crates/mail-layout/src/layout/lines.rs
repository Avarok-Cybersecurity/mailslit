//! Cutting a paragraph into lines and putting them on the page.

use super::inline::{Inset, Paragraph, Run};
use super::pieces::{cut, width, Piece};
use super::Flow;
use crate::css::{Align, LineHeight, Look, Vertical};
use crate::strip::{Item, Text};
use crate::text::bidi;
use alloc::collections::VecDeque;
use alloc::vec::Vec;
use pdf_pages::{Family, Glyph, Rect};

/// How far a font reaches over the line and below it, as parts of its size.
fn reach(look: &Look) -> (f32, f32) {
    match look.font.family {
        Family::Sans => (0.905, 0.212),
        Family::Serif => (0.891, 0.216),
        Family::Mono => (0.833, 0.3),
    }
}

/// How much of the line's height lies over and under the line on which the text stands.
fn extent(look: &Look) -> (f32, f32) {
    let (up, down) = reach(look);
    let height = match look.line {
        LineHeight::Normal => look.size * 1.149,
        LineHeight::Times(times) => look.size * times,
        LineHeight::Points(points) => points,
    };
    let above = (height + (up - down) * look.size) / 2.0;
    (above + look.shift, height - above - look.shift)
}

impl Flow<'_> {
    /// Puts the paragraph on the page and empties it.
    pub(super) fn flush(&mut self, paragraph: &mut Paragraph, x: f32, room: f32) {
        if paragraph.is_empty() {
            paragraph.text.clear();
            return;
        }
        self.settle();
        let look = alloc::rc::Rc::clone(&paragraph.look);
        let mut left = look.indent.clamp(-room, room / 2.0);
        for pieces in self.pieces(paragraph) {
            let mut rest = VecDeque::from(pieces);
            loop {
                let line = cut(&mut rest, room - left, paragraph);
                self.place(line, paragraph, x + left, room - left, rest.is_empty());
                left = 0.0;
                if rest.is_empty() {
                    break;
                }
            }
        }
        *paragraph = Paragraph::new(look);
    }

    fn place(
        &mut self,
        mut line: Vec<Piece>,
        paragraph: &mut Paragraph,
        x: f32,
        room: f32,
        last: bool,
    ) {
        let look = &paragraph.look;
        let used: f32 = line.iter().map(|piece| piece.width).sum();
        let spaces =
            line.iter().filter(|piece| piece.space).map(|piece| piece.glyphs.len()).sum::<usize>();
        let mut at = x + match look.align {
            Align::Center => ((room - used) / 2.0).max(0.0),
            Align::Right => (room - used).max(0.0),
            Align::Justify if !last && spaces > 0 && room > used => {
                let more = (room - used) / spaces as f32;
                for piece in line.iter_mut().filter(|piece| piece.space) {
                    let size = paragraph.runs[piece.run as usize].look.size;
                    piece.glyphs.iter_mut().for_each(|glyph| glyph.advance += more / size);
                    piece.width += more * piece.glyphs.len() as f32;
                }
                0.0
            }
            _ => 0.0,
        };
        let (mut above, mut below) = extent(look);
        for piece in &line {
            let run = &paragraph.runs[piece.run as usize].look;
            let (up, down) = match piece.inset {
                None => extent(run),
                Some(inset) => hang(&paragraph.insets[inset], run),
            };
            (above, below) = (above.max(up), below.max(down));
        }
        let base = self.y + above;
        self.mark(base);
        let levels: Vec<u8> = line.iter().map(|piece| piece.level).collect();
        let order = bidi::order(&levels);
        let mut next = 0;
        while let Some(&first) = order.get(next) {
            let run = &paragraph.runs[line[first].run as usize];
            if let Some(inset) = line[first].inset {
                let inset = &mut paragraph.insets[inset];
                let top = base - hang(inset, &run.look).0;
                let (width, height) = (inset.width, inset.height);
                self.items.extend(core::mem::take(&mut inset.items).into_iter().map(|mut item| {
                    item.shift(at, top);
                    item
                }));
                self.link(run, Rect { x: at, y: top, width, height });
                (at, next) = (at + width, next + 1);
                continue;
            }
            let same =
                |part: &&usize| line[**part].run == line[first].run && line[**part].inset.is_none();
            let count = order[next..].iter().take_while(same).count();
            let mut glyphs = Vec::new();
            order[next..next + count]
                .iter()
                .for_each(|&part| glyphs.append(&mut line[part].glyphs));
            at += self.text(run, at, base, glyphs);
            next += count;
        }
        self.y = base + below;
    }

    /// Draws a text with what belongs to it, and gives its width.
    fn text(&mut self, run: &Run, x: f32, base: f32, glyphs: Vec<Glyph>) -> f32 {
        let look = &run.look;
        let (size, y) = (look.size, base - look.shift);
        let width = width(&glyphs) * size;
        let (up, down) = reach(look);
        let area = Rect { x, y: y - up * size, width, height: (up + down) * size };
        if let (Some(color), false) = (run.background, look.hidden) {
            self.items.push(Item::Rect(area, color));
        }
        if look.hidden || size <= 0.0 || glyphs.is_empty() {
            return width;
        }
        self.items.push(Item::Text(Text { x, y, size, color: look.color, glyphs }));
        for (wanted, place) in [(look.underline, 0.1), (look.strike, -0.28)] {
            if wanted {
                let line = Rect { x, y: y + place * size, width, height: (size * 0.05).max(0.4) };
                self.items.push(Item::Rect(line, look.color));
            }
        }
        self.link(run, area);
        width
    }

    fn link(&mut self, run: &Run, area: Rect) {
        if let Some(address) = &run.link {
            self.items.push(Item::Link(area, (**address).into()));
        }
    }

    /// Puts the number or the bullet of a list in front of the line.
    pub(super) fn mark(&mut self, base: f32) {
        if let Some((glyphs, look, end)) = self.marker.take() {
            let x = end - width(&glyphs) * look.size;
            self.items.push(Item::Text(Text {
                x,
                y: base,
                size: look.size,
                color: look.color,
                glyphs,
            }));
        }
    }
}

/// Where a box stands: on the line, or with its middle at the middle of small letters.
fn hang(inset: &Inset, look: &Look) -> (f32, f32) {
    if look.vertical == Vertical::Middle {
        let above = inset.height / 2.0 + look.size * 0.25;
        return (above, inset.height - above);
    }
    (inset.height, 0.0)
}
