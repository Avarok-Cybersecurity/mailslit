//! How narrow and how wide the content of an element wants to be.

use super::block::sides;
use super::inline::{Inset, Paragraph, Run};
use super::picture::{Seen, TOO_LARGE};
use super::Flow;
use crate::css::{Display, Length};
use crate::html::{Node, NodeId};
use alloc::rc::Rc;
use alloc::vec::Vec;

/// Words that are longer are cut, so that an address does not make a table wider than the page.
const LONGEST_WORD: f32 = 220.0;

impl Flow<'_> {
    /// The width of the longest word, and that of the longest line if there were room enough.
    pub(super) fn content_widths(&mut self, node: NodeId) -> (f32, f32) {
        if let Some(&known) = self.widths.get(&node) {
            return known;
        }
        let html = self.html;
        let (mut widths, mut paragraph) = ((0.0f32, 0.0f32), self.new_paragraph(node));
        if let Some(element) = html.element(node) {
            let run = Run { look: Rc::clone(&self.looks[node]), link: None, background: None };
            for &child in &element.children {
                self.gather(child, &run, &mut paragraph, &mut widths);
            }
        }
        self.end(&mut paragraph, &mut widths);
        self.widths.insert(node, widths);
        widths
    }

    fn gather(
        &mut self,
        node: NodeId,
        run: &Run,
        paragraph: &mut Paragraph,
        widths: &mut (f32, f32),
    ) {
        let html = self.html;
        let element = match &html.nodes[node] {
            Node::Text(text) => return paragraph.add_text(text, run),
            Node::Element(element) => element,
        };
        let look = Rc::clone(&self.looks[node]);
        let run = Run { look: Rc::clone(&look), ..run.clone() };
        let picture = element.name == "img" && look.display != Display::None;
        let alone = picture && !matches!(look.display, Display::Inline | Display::InlineBlock);
        if alone {
            self.end(paragraph, widths);
        }
        match look.display {
            Display::None => {}
            _ if picture || look.display == Display::Inline => match element.name.as_str() {
                "br" => paragraph.add_break(&run),
                "img" => match self.picture(node, self.page) {
                    Some(Seen::Picture(shown)) => {
                        // A picture that is a part of its surroundings does not widen them.
                        let width =
                            if matches!(look.width, Length::Part(_)) { 0.0 } else { shown.width };
                        paragraph.add_inset(Inset { width, height: 0.0, items: Vec::new() }, &run);
                    }
                    Some(Seen::Gone(width, _)) => {
                        paragraph.add_text(element.attribute("alt").unwrap_or_default(), &run);
                        widths.0 = widths.0.max(if matches!(look.width, Length::Part(_)) {
                            0.0
                        } else {
                            width
                        });
                        widths.1 = widths.1.max(widths.0);
                    }
                    Some(Seen::TooLarge) => paragraph.add_text(TOO_LARGE, &run),
                    None => {}
                },
                _ => element
                    .children
                    .iter()
                    .for_each(|&child| self.gather(child, &run, paragraph, widths)),
            },
            Display::InlineBlock => {
                let (_, widest) = self.outer_widths(node);
                paragraph.add_inset(Inset { width: widest, height: 0.0, items: Vec::new() }, &run);
            }
            _ => {
                self.end(paragraph, widths);
                let inner = self.outer_widths(node);
                *widths = (widths.0.max(inner.0), widths.1.max(inner.1));
            }
        }
        if alone {
            self.end(paragraph, widths);
        }
    }

    /// The widths of an element with its borders, its padding and its margins.
    pub(super) fn outer_widths(&mut self, node: NodeId) -> (f32, f32) {
        let look = Rc::clone(&self.looks[node]);
        let more = sides(&look, 0.0) + look.margin[1].or_zero(0.0) + look.margin[3].or_zero(0.0);
        let (least, most) = match look.display {
            Display::Table => self.table_widths(node),
            _ => self.content_widths(node),
        };
        let (least, most) = match look.width {
            Length::Points(width) if look.display == Display::Table => {
                (least.max(width), least.max(width))
            }
            Length::Points(width) => (width + more, width + more),
            _ => (least + more, most + more),
        };
        match look.most_width {
            Length::Points(limit) => {
                let limit = if look.display == Display::Table { limit } else { limit + more };
                (least, most.min(limit).max(least))
            }
            _ => (least, most),
        }
    }

    fn end(&mut self, paragraph: &mut Paragraph, widths: &mut (f32, f32)) {
        if !paragraph.is_empty() {
            let keep = paragraph.runs.first().is_some_and(|run| run.look.no_wrap);
            for line in self.pieces(paragraph) {
                let (mut word, mut all) = (0.0f32, paragraph.look.indent.max(0.0));
                let mut longest = 0.0f32;
                for piece in line {
                    all += piece.width;
                    word =
                        if piece.opens || piece.space { piece.width } else { word + piece.width };
                    let inset = piece.is_inset();
                    longest = longest.max(if piece.space {
                        0.0
                    } else if inset {
                        word
                    } else {
                        word.min(LONGEST_WORD)
                    });
                }
                widths.1 = widths.1.max(all);
                widths.0 = widths.0.max(if keep { all } else { longest });
            }
        }
        *paragraph = Paragraph::new(Rc::clone(&paragraph.look));
    }
}
