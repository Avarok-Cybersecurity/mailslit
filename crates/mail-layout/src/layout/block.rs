//! Boxes that stand below each other.

use super::inline::{Paragraph, Run};
use super::Flow;
use crate::css::{Display, Length, Look};
use crate::html::{Element, Node, NodeId};
use crate::strip::Item;
use crate::text::markers;
use alloc::rc::Rc;
use pdf_pages::{Color, Rect, Style};

/// What padding and borders add to the width of a box.
pub(super) fn sides(look: &Look, room: f32) -> f32 {
    [1, 3]
        .into_iter()
        .map(|at| look.padding[at].or_zero(room).max(0.0) + look.border[at].size())
        .sum()
}

impl Flow<'_> {
    /// Adds a child of a block: to the paragraph that is open, or as a block of its own.
    pub(super) fn child(
        &mut self,
        node: NodeId,
        run: &Run,
        paragraph: &mut Paragraph,
        x: f32,
        width: f32,
    ) {
        let display = match &self.html.nodes[node] {
            Node::Text(_) => Display::Inline,
            Node::Element(_) => self.looks[node].display,
        };
        match display {
            Display::None => {}
            Display::Inline | Display::InlineBlock => self.inline(node, run, paragraph, x, width),
            _ => {
                self.flush(paragraph, x, width);
                self.block(node, x, width);
            }
        }
    }

    /// Lays out a block at `x`, where `room` is the width around it.
    pub(super) fn block(&mut self, node: NodeId, x: f32, room: f32) {
        let html = self.html;
        let Some(element) = html.element(node) else { return };
        let look = Rc::clone(&self.looks[node]);
        if matches!(look.display, Display::Table | Display::Row | Display::Rows | Display::Cell) {
            return self.table(node, x, room);
        }
        let margins = look.margin.map(|margin| margin.or_zero(room));
        self.margin(margins[0]);
        let sides = sides(&look, room);
        let free = room - margins[1] - margins[3];
        let most = look.most_width.resolve(room).map_or(f32::MAX, |most| most + sides);
        let outer = look.width.resolve(room).map_or(free, |width| width + sides).min(most).max(1.0);
        let left = match (look.margin[3], look.margin[1]) {
            (Length::Auto, Length::Auto) => ((room - outer) / 2.0).max(0.0),
            (Length::Auto, _) => (room - outer - margins[1]).max(0.0),
            _ => margins[3],
        };
        if element.name == "ol" || element.name == "ul" {
            let start = element.attribute("start").and_then(|start| start.trim().parse().ok());
            self.numbers.push(start.unwrap_or(1));
        }
        if look.display == Display::ListItem {
            self.bullet(element, &look, x + left);
        }
        let inner = (outer - sides).max(1.0);
        self.boxed(node, x + left, outer, inner);
        if element.name == "ol" || element.name == "ul" {
            self.numbers.pop();
        }
        self.margin(margins[2]);
    }

    fn bullet(&mut self, element: &Element, look: &Rc<Look>, x: f32) {
        let value = element.attribute("value").and_then(|value| value.trim().parse().ok());
        let number = value.unwrap_or(self.numbers.last().copied().unwrap_or(1));
        if let Some(next) = self.numbers.last_mut() {
            *next = number.saturating_add(1);
        }
        let text = markers::text(look.marker, number);
        let plain = Style { bold: false, italic: false, ..look.font };
        let glyphs = self.document.glyphs(&text, plain, true);
        let sign = glyphs
            .first()
            .is_some_and(|glyph| matches!(glyph.character(), '\u{274d}' | '\u{25a0}'));
        let mut looks = (**look).clone();
        if sign {
            looks.size *= 0.5;
        }
        let gap = look.size * if sign { 0.6 } else { 0.4 };
        self.marker = (!glyphs.is_empty()).then(|| (glyphs, Rc::new(looks), x - gap));
    }

    /// A box with its background, its borders and what is in it. `outer` is its width with borders and padding.
    pub(super) fn boxed(&mut self, node: NodeId, x: f32, outer: f32, inner: f32) {
        let look = Rc::clone(&self.looks[node]);
        let (top, bottom) = (look.border[0].size(), look.border[2].size());
        let padding = look.padding.map(|padding| padding.or_zero(outer).max(0.0));
        let drawn =
            look.background.is_some() || look.border.iter().any(|border| border.size() > 0.0);
        if drawn || padding[0] + top > 0.0 {
            self.settle();
        }
        let (start, from) = (self.items.len(), self.y);
        self.y += top + padding[0];
        self.content(node, x + look.border[3].size() + padding[3], inner);
        if drawn || padding[2] + bottom > 0.0 || look.height != Length::Auto {
            self.settle();
        }
        self.y += padding[2] + bottom;
        if let Some(height) = look.height.resolve(0.0) {
            self.y = self.y.max(from + height.min(self.page * 4.0));
        }
        // A marker that found no line of text.
        let size = look.size;
        if look.display == Display::ListItem && self.marker.is_some() {
            self.settle();
            self.mark(self.y + size);
            self.y += size * 1.149;
        }
        let area = Rect { x, y: from, width: outer, height: self.y - from };
        self.paint(&look, area, start, [true; 4]);
    }

    /// What is in an element: paragraphs and blocks.
    pub(super) fn content(&mut self, node: NodeId, x: f32, width: f32) {
        let html = self.html;
        let Some(element) = html.element(node) else { return };
        let look = Rc::clone(&self.looks[node]);
        let mut paragraph = self.new_paragraph(node);
        let run = Run { look, link: None, background: None };
        for &child in &element.children {
            self.child(child, &run, &mut paragraph, x, width);
        }
        self.flush(&mut paragraph, x, width);
    }

    /// Draws the background behind the items from `start` on, and the borders over them.
    pub(super) fn paint(&mut self, look: &Look, area: Rect, start: usize, shown: [bool; 4]) {
        if look.hidden {
            return;
        }
        if let Some(color) = look.background.filter(|_| area.height > 0.0) {
            self.items.insert(start, Item::Rect(area, color));
        }
        for (at, border) in
            look.border.iter().enumerate().filter(|(at, border)| shown[*at] && border.size() > 0.0)
        {
            let color: Color = border.color.unwrap_or(look.color);
            let size = border.width;
            let Rect { x, y, width, height } = area;
            self.items.push(Item::Rect(
                match at {
                    0 => Rect { x, y, width, height: size },
                    1 => Rect { x: x + width - size, y, width: size, height },
                    2 => Rect { x, y: y + height - size, width, height: size },
                    _ => Rect { x, y, width: size, height },
                },
                color,
            ));
        }
    }
}
