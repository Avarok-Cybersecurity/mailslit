//! Writes PDF files: text that can be searched, pictures, lines and links.
//!
//! The crate opens no files and has no clock: the same input gives the same bytes. Text in Latin letters, with the
//! accents of all European languages, needs no font, because every PDF reader brings the 14 standard ones. For other
//! writing systems it asks the host for a font ([`FontSource`]) and stores the glyphs that are used. Where no font
//! has a character, an empty box is drawn that can still be searched for and copied.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod content;
mod document;
mod flate;
mod font;
mod fonts;
mod image;
mod object;
mod pictures;
mod shape;
mod text;
mod used;

pub use content::{Color, Rect};
pub use document::{About, Document};
pub use font::Font;
pub use fonts::FontSource;
pub use image::Allowance;
pub use pictures::{PictureId, Stored};
pub use shape::{Corners, Shape};
pub use text::{Family, Glyph, Style};
