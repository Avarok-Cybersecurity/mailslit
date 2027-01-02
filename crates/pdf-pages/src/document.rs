//! The document: pages in their order, and what they share.

use crate::content::{Color, Content, Rect};
use crate::flate::zlib;
use crate::fonts::{FontSource, Fonts};
use crate::image::Allowance;
use crate::object::{text, Objects, Ref};
use crate::pictures::{PictureId, Pictures, Stored};
use crate::shape::Shape;
use crate::text::{Glyph, Style};
use crate::used::Used;
use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

/// What is said about a document. Nothing is filled in: the same content gives the same file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct About {
    /// The title, shown by readers in place of the file name.
    pub title: Option<String>,
    /// Who wrote it.
    pub author: Option<String>,
    /// The program that made it.
    pub producer: Option<String>,
    /// When it was written, as `D:20260131123000+01'00'`.
    pub created: Option<String>,
}

/// Parts of a page and where they lead.
type Links = Vec<(Rect, String)>;

struct Page {
    size: (f32, f32),
    content: Vec<u8>,
    links: Links,
}

/// A PDF file in the making.
pub struct Document {
    objects: Objects,
    fonts: Fonts,
    used: Used,
    pictures: Pictures,
    done: Vec<Page>,
    page: Option<(f32, Content, Links)>,
}

impl Document {
    /// An empty document. `fonts` are asked only for characters that the standard fonts lack; `()` has none.
    /// Its pictures unpack no more than `allowance`.
    pub fn new(fonts: impl FontSource + 'static, allowance: Allowance) -> Self {
        Document {
            objects: Objects::new(),
            fonts: Fonts::new(Box::new(fonts)),
            used: Used::default(),
            pictures: Pictures::new(allowance),
            done: Vec::new(),
            page: None,
        }
    }

    /// Begins a page of this size in points. What is drawn from now on is on it.
    pub fn add_page(&mut self, width: f32, height: f32) {
        self.close_page();
        self.page = Some((width, Content::new(height), Vec::new()));
    }

    fn close_page(&mut self) {
        if let Some((width, content, links)) = self.page.take() {
            self.done.push(Page {
                size: (width, content.height),
                content: zlib(&content.out),
                links,
            });
        }
    }

    /// The number of pages.
    pub fn pages(&self) -> usize {
        self.done.len() + usize::from(self.page.is_some())
    }

    /// The glyphs of a text in the order in which they stand, from left to right. For text that is read from right
    /// to left, `rightwards` is false; the text is still given in the order in which it is read.
    pub fn glyphs(&mut self, text: &str, style: Style, rightwards: bool) -> Vec<Glyph> {
        self.fonts.glyphs(text, style, rightwards)
    }

    /// Draws glyphs from `x` on, standing on the line `y`. Without a page nothing is drawn.
    pub fn text(&mut self, x: f32, y: f32, size: f32, color: Color, glyphs: &[Glyph]) {
        if let Some((_, content, _)) = &mut self.page {
            content.text(x, y, size, color, glyphs, &mut self.used);
        }
    }

    /// Fills a rectangle; a thin one is a line.
    pub fn rect(&mut self, rect: Rect, color: Color) {
        if let Some((_, content, _)) = &mut self.page {
            content.rect(rect, color);
        }
    }

    /// Draws the part of a shape that is within a rectangle, or all of it.
    pub fn shape(&mut self, shape: &Shape, color: Color, within: Option<Rect>) {
        if let Some((_, content, _)) = &mut self.page {
            content.shape(shape, color, within);
        }
    }

    /// Stores the picture of a file. It can be drawn on any page, any number of times.
    pub fn add_picture(&mut self, file: Vec<u8>) -> Stored {
        self.pictures.add(&mut self.objects, file)
    }

    /// How many different pictures were too large.
    pub fn too_large(&self) -> usize {
        self.pictures.too_large()
    }

    /// What is left for the pictures of another document.
    pub fn allowance(&self) -> Allowance {
        self.pictures.allowance
    }

    /// Draws a picture that fills the shape.
    pub fn picture(&mut self, picture: PictureId, shape: &Shape) {
        if let Some((_, content, _)) = &mut self.page {
            content.picture(picture.0, shape);
        }
    }

    /// Makes a part of the page lead to an address.
    pub fn link(&mut self, rect: Rect, address: &str) {
        if let Some((.., links)) = &mut self.page {
            links.push((rect, address.into()));
        }
    }

    /// The characters that were drawn as empty boxes, because no font had them.
    pub fn missing(&self) -> Vec<char> {
        self.used.missing()
    }

    /// The file.
    pub fn finish(mut self, about: &About) -> Vec<u8> {
        self.close_page();
        let objects = &mut self.objects;
        let fonts = self.used.write(objects, &self.fonts);
        let list = self.pictures.names();
        let resources = objects.add(&alloc::format!("<</Font<<{fonts}>>/XObject<<{list}>>>>"));
        let tree = objects.reserve();
        let mut kids = String::new();
        for page in &self.done {
            let _ = write!(kids, "{} ", write_page(objects, page, tree, resources));
        }
        let count = self.done.len();
        objects.write(
            tree,
            &alloc::format!("<</Type/Pages/Count {count}/Kids[{}]>>", kids.trim_end()),
        );
        let catalog = objects.add(&alloc::format!(
            "<</Type/Catalog/Pages {tree}/ViewerPreferences<</DisplayDocTitle {}>>>>",
            about.title.is_some()
        ));
        let mut info = String::from("<<");
        let entries = [
            ("Title", &about.title),
            ("Author", &about.author),
            ("Producer", &about.producer),
            ("CreationDate", &about.created),
        ];
        for (name, value) in entries {
            if let Some(value) = value {
                let _ = write!(info, "/{name}{}", text(value));
            }
        }
        info.push_str(">>");
        let info = objects.add(&info);
        self.objects.finish(catalog, info)
    }
}

fn write_page(objects: &mut Objects, page: &Page, tree: Ref, resources: Ref) -> Ref {
    let content = objects.packed_stream("/Filter/FlateDecode", &page.content);
    let mut body = alloc::format!(
        "<</Type/Page/Parent {tree}/Resources {resources}/Contents {content}/MediaBox[0 0"
    );
    let short = |value: f32| (value * 100.0 + 0.5) as i64 as f64 / 100.0;
    let _ = write!(body, " {} {}]", short(page.size.0), short(page.size.1));
    if !page.links.is_empty() {
        body.push_str("/Annots[");
        for (rect, address) in &page.links {
            let (left, top) = (short(rect.x), short(page.size.1 - rect.y));
            let (right, bottom) =
                (short(rect.x + rect.width), short(page.size.1 - rect.y - rect.height));
            let _ = write!(
                body,
                "<</Type/Annot/Subtype/Link/Border[0 0 0]/Rect[{left} {bottom} {right} {top}]/A<</S/URI/URI{}>>>>",
                text(&plain(address))
            );
        }
        body.push(']');
    }
    body.push_str(">>");
    objects.add(&body)
}

/// An address in the letters that addresses are made of.
fn plain(address: &str) -> String {
    let mut out = String::new();
    for byte in address.bytes() {
        if (33..127).contains(&byte) {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}
