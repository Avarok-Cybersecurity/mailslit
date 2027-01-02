//! Cutting the strip into pages.

use crate::strip::{Item, Strip};
use crate::{Content, Engine};
use alloc::vec::Vec;
use pdf_pages::{About, Allowance, Document, Rect, Shape};

/// The size of the pages, in points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paper {
    /// From the left edge to the right one.
    pub width: f32,
    /// From the upper edge to the lower one.
    pub height: f32,
    /// What stays free on every side.
    pub margin: f32,
}

impl Paper {
    /// 210 by 297 millimetres, with a margin of 10.
    pub const A4: Paper = Paper { width: 595.28, height: 841.89, margin: 28.35 };
}

/// A mail on pages.
pub struct Pdf {
    /// The file.
    pub file: Vec<u8>,
    /// The characters that no font had. Empty boxes stand in their places, and searching finds them.
    pub missing: Vec<char>,
    /// How many pictures were left out because they are too large. Words stand in their places.
    pub too_large: usize,
    /// What is left for the pictures of another mail.
    pub allowance: Allowance,
}

/// Mails that are wider than the page are made smaller, but not smaller than this.
const SMALLEST: f32 = 0.4;

/// Sets a mail on pages and gives the file.
pub fn to_pdf(
    engine: &dyn Engine,
    content: &Content<'_>,
    paper: Paper,
    mut document: Document,
    about: &About,
) -> Pdf {
    let (width, height) = (paper.width - 2.0 * paper.margin, paper.height - 2.0 * paper.margin);
    let content = Content { page_height: height, ..*content };
    let mut strip = engine.lay_out(&content, width, &mut document);
    if strip.width > width + 1.0 {
        let scale = (width / strip.width).max(SMALLEST);
        let wider = Content { page_height: height / scale, ..content };
        strip = engine.lay_out(&wider, width / scale, &mut document);
        strip.items.iter_mut().for_each(|item| item.scale(scale));
        strip.height *= scale;
    }
    draw(&mut document, &strip, paper, height);
    Pdf {
        missing: document.missing(),
        too_large: document.too_large(),
        allowance: document.allowance(),
        file: document.finish(about),
    }
}

fn draw(document: &mut Document, strip: &Strip, paper: Paper, height: f32) {
    let pages = cuts(strip, height);
    // For each item the page on which it begins; only rectangles go on over several pages.
    let mut parts: Vec<Vec<usize>> = alloc::vec![Vec::new(); pages.len() - 1];
    for (at, item) in strip.items.iter().enumerate() {
        let (top, bottom) = match item {
            Item::Text(text) => (text.y - text.size * 0.3, text.y - text.size * 0.3),
            Item::Picture(Shape { rect, .. }, _) => {
                (rect.y + rect.height / 2.0, rect.y + rect.height / 2.0)
            }
            Item::Rect(rect, _) | Item::Link(rect, _) | Item::Shape(Shape { rect, .. }, _) => {
                (rect.y, rect.y + rect.height)
            }
        };
        let first = pages.partition_point(|start| *start <= top).clamp(1, parts.len()) - 1;
        let last = pages.partition_point(|start| *start < bottom).clamp(first + 1, parts.len());
        parts[first..last].iter_mut().for_each(|part| part.push(at));
    }
    for (page, part) in parts.iter().enumerate() {
        document.add_page(paper.width, paper.height);
        let (from, to) = (pages[page], pages[page + 1]);
        let down = paper.margin - from;
        for item in part.iter().map(|&at| &strip.items[at]) {
            let place = |rect: &Rect| {
                let (top, bottom) = (rect.y.max(from), (rect.y + rect.height).min(to));
                let place =
                    Rect { x: rect.x + paper.margin, y: top + down, height: bottom - top, ..*rect };
                (place.height > 0.0 && place.width > 0.0).then_some(place)
            };
            let moved = |shape: &Shape| {
                let Rect { x, y, .. } = shape.rect;
                Shape { rect: Rect { x: x + paper.margin, y: y + down, ..shape.rect }, ..*shape }
            };
            match item {
                Item::Text(text) => {
                    document.text(
                        text.x + paper.margin,
                        text.y + down,
                        text.size,
                        text.color,
                        &text.glyphs,
                    );
                }
                Item::Picture(shape, picture) => document.picture(*picture, &moved(shape)),
                Item::Shape(shape, color) => {
                    let Rect { y, height, .. } = shape.rect;
                    let page =
                        Rect { x: 0.0, y: paper.margin, width: paper.width, height: to - from };
                    let cut = y < from || y + height > to;
                    document.shape(&moved(shape), *color, cut.then_some(page));
                }
                Item::Rect(rect, color) => {
                    if let Some(rect) = place(rect) {
                        document.rect(rect, *color);
                    }
                }
                Item::Link(rect, address) => {
                    if let Some(rect) = place(rect) {
                        document.link(rect, address);
                    }
                }
            }
        }
    }
}

/// Where each page begins, and the end of the last one. Lines and pictures stay whole if they fit on a page at all.
fn cuts(strip: &Strip, height: f32) -> Vec<f32> {
    let mut whole: Vec<(f32, f32)> = strip.items.iter().filter_map(Item::whole).collect();
    whole.sort_by(|a, b| a.0.total_cmp(&b.0));
    // Parts beside each other become one. Lines that are set close overlap a little, and stay two.
    let mut blocks: Vec<(f32, f32)> = Vec::with_capacity(whole.len());
    for (top, bottom) in whole {
        match blocks.last_mut() {
            Some(last)
                if last.1.min(bottom) - top > (bottom - top).min(last.1 - last.0) / 2.0
                    && bottom.max(last.1) - last.0 <= height =>
            {
                last.1 = last.1.max(bottom)
            }
            _ => blocks.push((top, bottom)),
        }
    }
    let end = blocks.iter().fold(strip.height, |end, block| end.max(block.1));
    let mut cuts = alloc::vec![0.0f32];
    let mut from = 0.0;
    while end - from > height + 0.5 {
        let limit = from + height;
        let first = blocks.partition_point(|block| block.1 <= limit);
        let next = blocks.get(first).map_or(limit, |block| {
            if block.0 > from + 1.0 {
                block.0.min(limit)
            } else {
                limit
            }
        });
        cuts.push(next);
        from = next;
    }
    cuts.push(end.max(from + 1.0) + 1.0);
    cuts
}
