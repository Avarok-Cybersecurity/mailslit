//! The layout engine for mails: paragraphs, lists, tables and pictures, from the top to the bottom.
//!
//! Left out on purpose: text that flows around boxes, positions that leave the flow, and everything that moves.

mod block;
mod columns;
mod edge;
mod grid;
mod inline;
mod lines;
mod looks;
mod measure;
mod picture;
mod pieces;
mod table;

use crate::css::Look;
use crate::html::{Document as Html, NodeId};
use crate::strip::{Item, Strip};
use crate::{Content, Engine};
use alloc::collections::BTreeMap;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use inline::Paragraph;
use pdf_pages::{Document, Glyph, PictureId, Shape};

/// The engine that this crate brings.
pub struct FlowEngine;

impl Engine for FlowEngine {
    fn lay_out(&self, content: &Content<'_>, width: f32, document: &mut Document) -> Strip {
        let html = crate::html::parse_with(content.html, content.header);
        let looks = looks::all(&html);
        let mut flow = Flow {
            html: &html,
            looks,
            content,
            document,
            items: Vec::new(),
            y: 0.0,
            gap: (0.0, 0.0),
            marker: None,
            numbers: Vec::new(),
            pictures: BTreeMap::new(),
            widths: BTreeMap::new(),
            page: content.page_height,
        };
        flow.block(Html::ROOT, 0.0, width);
        flow.settle();
        let height = flow.y;
        let right = flow.items.iter().map(|item| match item {
            Item::Text(text) => text.x + text.width(),
            Item::Rect(rect, _)
            | Item::Shape(Shape { rect, .. }, _)
            | Item::Picture(Shape { rect, .. }, _) => rect.x + rect.width,
            Item::Link(..) => 0.0,
        });
        let right = right.fold(0.0, f32::max);
        Strip { items: flow.items, height, width: right }
    }
}

/// What was found at the address of a picture.
#[derive(Clone, Copy)]
enum Found {
    Picture(Shown),
    TooLarge,
    Nothing,
}

/// A picture of the mail in its own size.
#[derive(Clone, Copy)]
struct Shown {
    id: PictureId,
    width: f32,
    height: f32,
}

struct Flow<'a> {
    html: &'a Html,
    looks: Vec<Rc<Look>>,
    content: &'a Content<'a>,
    document: &'a mut Document,
    items: Vec<Item>,
    /// How far the page is filled.
    y: f32,
    /// The margins that wait for content: the largest one and the smallest one below 0.
    gap: (f32, f32),
    /// What stands in front of the next line, and where it ends.
    marker: Option<(Vec<Glyph>, Rc<Look>, f32)>,
    /// The numbers of the lists that are open.
    numbers: Vec<i32>,
    pictures: BTreeMap<String, Found>,
    /// The narrowest and the widest useful width of what is in an element.
    widths: BTreeMap<NodeId, (f32, f32)>,
    page: f32,
}

impl Flow<'_> {
    /// Adds a margin: of margins that touch, only the largest counts.
    fn margin(&mut self, margin: f32) {
        self.gap = (self.gap.0.max(margin), self.gap.1.min(margin));
    }

    /// Ends the margins, because content or a border comes.
    fn settle(&mut self) {
        self.y += self.gap.0 + self.gap.1;
        self.gap = (0.0, 0.0);
    }

    /// Lays out something as if it began at the top of a page. Gives its height; the items begin at the old end.
    fn apart(&mut self, work: impl FnOnce(&mut Self)) -> f32 {
        let (y, gap) = (self.y, self.gap);
        let marker = self.marker.take();
        (self.y, self.gap) = (0.0, (0.0, 0.0));
        work(self);
        self.settle();
        let height = self.y;
        (self.y, self.gap, self.marker) = (y, gap, marker);
        height
    }

    fn new_paragraph(&self, node: NodeId) -> Paragraph {
        Paragraph::new(Rc::clone(&self.looks[node]))
    }
}
