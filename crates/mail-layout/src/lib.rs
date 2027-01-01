//! Sets mails on the pages of a PDF file.
//!
//! The engine behind [`Engine`] can be exchanged. The one that is here, [`FlowEngine`], knows what mails use: paragraphs,
//! lists, tables, colours, links and embedded pictures. It starts no program, fetches nothing and runs no script.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod css;
mod html;
mod layout;
mod pages;
mod strip;
mod text;

pub use layout::FlowEngine;
pub use pages::{to_pdf, Paper, Pdf};
pub use pdf_pages;
pub use strip::{Item, Strip, Text};

use alloc::vec::Vec;
use pdf_pages::Document;

/// The pictures of a mail.
pub trait Pictures {
    /// The file for an address as it stands in the mail, such as `cid:logo@example.org`. Nothing may be fetched for it.
    fn find(&self, address: &str) -> Option<Vec<u8>>;
}

/// A mail without pictures.
impl Pictures for () {
    fn find(&self, _: &str) -> Option<Vec<u8>> {
        None
    }
}

/// What is set on the pages.
pub struct Content<'a> {
    /// The body of the mail.
    pub html: &'a str,
    /// HTML that comes first in the body: who wrote to whom, and when.
    pub header: &'a str,
    /// The pictures that the body names.
    pub pictures: &'a dyn Pictures,
    /// The height of the part of a page that is printed, in points.
    pub page_height: f32,
}

/// Something that gives every part of a mail its place.
pub trait Engine {
    /// Lays out the content in this width, in points. Glyphs and pictures come from the document that will show them.
    fn lay_out(&self, content: &Content<'_>, width: f32, document: &mut Document) -> Strip;
}
