//! A paragraph: texts of different looks, pictures and boxes, before it is cut into lines.

use super::edge::shape;
use super::picture::{Seen, TOO_LARGE};
use super::Flow;
use crate::css::{Align, Display, Look};
use crate::html::{Node, NodeId};
use crate::strip::Item;
use crate::text::signs;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use pdf_pages::Color;

/// Stands for a box in the text.
pub(super) const BOX: char = '\u{fffc}';
pub(super) const BREAK: char = '\n';

/// What is the same for a run of characters.
#[derive(Clone)]
pub(super) struct Run {
    pub look: Rc<Look>,
    pub link: Option<Rc<str>>,
    pub background: Option<Color>,
}

/// Something in the line that is no text.
pub(super) struct Inset {
    pub width: f32,
    pub height: f32,
    pub items: Vec<Item>,
}

pub(super) struct Paragraph {
    pub look: Rc<Look>,
    pub runs: Vec<Run>,
    /// Each character with the number of its run.
    pub text: Vec<(char, u32)>,
    pub insets: Vec<Inset>,
}

impl Paragraph {
    pub fn new(look: Rc<Look>) -> Self {
        Paragraph { look, runs: Vec::new(), text: Vec::new(), insets: Vec::new() }
    }

    /// Whether nothing but spaces is in it.
    pub fn is_empty(&self) -> bool {
        self.text.iter().all(|(c, _)| *c == ' ')
    }

    fn run(&mut self, run: &Run) -> u32 {
        let same = |last: &Run| {
            Rc::ptr_eq(&last.look, &run.look)
                && last.link == run.link
                && last.background == run.background
        };
        if !self.runs.last().is_some_and(same) {
            self.runs.push(run.clone());
        }
        self.runs.len() as u32 - 1
    }

    pub fn add_text(&mut self, text: &str, run: &Run) {
        let number = self.run(run);
        let look = &run.look;
        for c in text.chars() {
            let c = match c {
                '\n' if look.keep_lines => BREAK,
                '\r' if look.keep_lines => continue,
                '\t' if look.keep_spaces => {
                    self.text.extend([(' ', number); 8]);
                    continue;
                }
                ' ' | '\t' | '\n' | '\r' | '\x0c' => {
                    // Of spaces that follow each other one is left, and none at the beginning of a line.
                    let last = self.text.last().map_or(BREAK, |(c, _)| *c);
                    if !look.keep_spaces && matches!(last, ' ' | BREAK) {
                        continue;
                    }
                    ' '
                }
                // The place of a box in a text that is not ours.
                BOX => ' ',
                _ => c,
            };
            let c = look.signs.map_or(c, |signs| signs::meant(c, signs));
            if look.uppercase && c.is_lowercase() {
                self.text.extend(c.to_uppercase().map(|c| (c, number)));
            } else {
                self.text.push((c, number));
            }
        }
    }

    pub fn add_break(&mut self, run: &Run) {
        let number = self.run(run);
        self.text.push((BREAK, number));
    }

    pub fn add_inset(&mut self, inset: Inset, run: &Run) {
        let number = self.run(run);
        self.text.push((BOX, number));
        self.insets.push(inset);
    }
}

impl Flow<'_> {
    /// Adds an element of a line, or a text, to the paragraph. Blocks inside end the paragraph and begin a new one.
    pub(super) fn inline(
        &mut self,
        node: NodeId,
        outer: &Run,
        paragraph: &mut Paragraph,
        x: f32,
        width: f32,
    ) {
        let html = self.html;
        let element = match &html.nodes[node] {
            Node::Text(text) => return paragraph.add_text(text, outer),
            Node::Element(element) => element,
        };
        let look = Rc::clone(&self.looks[node]);
        let mut run = Run { look: Rc::clone(&look), ..outer.clone() };
        run.background = look.background.or(outer.background);
        match element.name.as_str() {
            "br" => return paragraph.add_break(&run),
            "wbr" => return paragraph.add_text("\u{200b}", &run),
            "img" => {
                let words = element.attribute("alt").unwrap_or_default();
                return self.inline_picture(node, words, &run, paragraph, width);
            }
            "a" => run.link = element.attribute("href").and_then(address).or(run.link),
            _ => {}
        }
        if look.display == Display::InlineBlock {
            let inset = self.inset(node, width);
            return paragraph.add_inset(inset, &run);
        }
        for &child in &element.children {
            self.child(child, &run, paragraph, x, width);
        }
    }

    fn inline_picture(
        &mut self,
        node: NodeId,
        words: &str,
        run: &Run,
        paragraph: &mut Paragraph,
        width: f32,
    ) {
        match self.picture(node, width) {
            Some(Seen::Picture(shown)) => {
                let rect =
                    pdf_pages::Rect { x: 0.0, y: 0.0, width: shown.width, height: shown.height };
                let items = alloc::vec![Item::Picture(shape(&run.look, rect), shown.id)];
                paragraph.add_inset(Inset { width: shown.width, height: shown.height, items }, run);
            }
            // The words that the sender wrote for this case. Pictures of one pixel count readers and have none.
            Some(Seen::Gone(wide, high))
                if (wide == 0.0 || wide > 3.0) && (high == 0.0 || high > 3.0) =>
            {
                paragraph.add_text(words, run);
            }
            Some(Seen::TooLarge) => paragraph.add_text(TOO_LARGE, run),
            _ => {}
        }
    }

    /// A picture that stands alone. It is the only thing in its line, which is no higher than it.
    pub(super) fn block_picture(&mut self, node: NodeId, run: &Run, x: f32, room: f32) {
        let mut look = (*self.looks[node]).clone();
        let margins = look.margin.map(|margin| margin.or_zero(room));
        let width = match self.picture(node, room) {
            Some(Seen::Picture(shown)) => shown.width,
            _ => room,
        };
        let left = super::block::left(&look, room, width);
        (look.size, look.align, look.indent) = (0.0, Align::Left, 0.0);
        let mut line = Paragraph::new(Rc::new(look));
        self.inline(node, run, &mut line, x, room);
        self.margin(margins[0]);
        self.flush(&mut line, x + left, room - left);
        self.margin(margins[2]);
    }

    /// A box within a line, as wide as its content needs.
    fn inset(&mut self, node: NodeId, room: f32) -> Inset {
        let look = Rc::clone(&self.looks[node]);
        let sides = super::block::sides(&look, room);
        let (_, widest) = self.content_widths(node);
        let inner = look.width.resolve(room).unwrap_or(widest + 0.01).min((room - sides).max(1.0));
        let start = self.items.len();
        let height = self.apart(|flow| flow.boxed(node, 0.0, inner + sides, inner));
        let margins = look.margin.map(|margin| margin.or_zero(room));
        let mut items = self.items.split_off(start);
        items.iter_mut().for_each(|item| item.shift(margins[3], margins[0]));
        Inset {
            width: inner + sides + margins[1] + margins[3],
            height: height + margins[0] + margins[2],
            items,
        }
    }
}

/// Addresses that lead out of the document. Scripts are none.
fn address(text: &str) -> Option<Rc<str>> {
    let text: String = text.trim().chars().filter(|c| !c.is_control()).collect();
    let (scheme, _) = text.split_once(':')?;
    matches!(scheme.to_ascii_lowercase().as_str(), "http" | "https" | "mailto" | "tel" | "ftp")
        .then(|| Rc::from(text.as_str()))
}
