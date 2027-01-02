//! Pictures that are in the mail itself. Nothing is fetched.

use super::{Flow, Found, Shown};
use crate::css::Look;
use crate::html::{Element, NodeId};
use alloc::vec::Vec;
use pdf_pages::Stored;

/// Stands in the place of a picture that was left out.
pub(super) const TOO_LARGE: &str = "[picture left out: too large]";

/// How an `img` appears.
pub(super) enum Seen {
    Picture(Shown),
    /// The size that it asks for, without a picture that could be shown.
    Gone(f32, f32),
    TooLarge,
}

impl Flow<'_> {
    /// The picture of an element with its final size, in a place that is `room` wide.
    pub(super) fn picture(&mut self, node: NodeId, room: f32) -> Option<Seen> {
        let html = self.html;
        let element = html.element(node)?;
        let look = alloc::rc::Rc::clone(&self.looks[node]);
        let asked =
            (look.width.resolve(room), look.height.resolve(0.0).filter(|height| *height > 0.0));
        let shown = match self.find(element) {
            Found::Picture(shown) => shown,
            Found::TooLarge => return Some(Seen::TooLarge),
            Found::Nothing => {
                return Some(Seen::Gone(asked.0.unwrap_or(0.0), asked.1.unwrap_or(0.0)))
            }
        };
        let (mut width, mut height) = match asked {
            (Some(width), Some(height)) => (width, height),
            (Some(width), None) => (width, width * shown.height / shown.width),
            (None, Some(height)) => (height * shown.width / shown.height, height),
            (None, None) => (shown.width, shown.height),
        };
        let most = most(&look, room).min(room);
        for (size, limit) in [(width, most), (height, self.page)] {
            if size > limit {
                (width, height) = (width * limit / size, height * limit / size);
            }
        }
        (width > 0.0 && height > 0.0).then_some(Seen::Picture(Shown { width, height, ..shown }))
    }

    fn find(&mut self, element: &Element) -> Found {
        let Some(address) = element.attribute("src").map(str::trim) else { return Found::Nothing };
        if let Some(found) = self.pictures.get(address) {
            return *found;
        }
        let file = match address.split_once(',') {
            Some((head, data)) if starts_with(head, "data:") => {
                let coded = head.to_ascii_lowercase().ends_with(";base64");
                coded.then(|| base64(data))
            }
            _ => self.content.pictures.find(address),
        };
        let found = match file.map(|file| self.document.add_picture(file)) {
            Some(Stored::Picture { id, width, height }) => Found::Picture(Shown {
                id,
                width: width as f32 * 0.75,
                height: height as f32 * 0.75,
            }),
            Some(Stored::TooLarge) => Found::TooLarge,
            Some(Stored::Unknown) | None => Found::Nothing,
        };
        self.pictures.insert(address.into(), found);
        found
    }
}

fn most(look: &Look, room: f32) -> f32 {
    look.most_width.resolve(room).filter(|width| *width > 0.0).unwrap_or(f32::MAX)
}

fn starts_with(text: &str, start: &str) -> bool {
    text.as_bytes()
        .get(..start.len())
        .is_some_and(|first| first.eq_ignore_ascii_case(start.as_bytes()))
}

/// What is not base64 is passed over.
fn base64(text: &str) -> Vec<u8> {
    let (mut out, mut held, mut bits) = (Vec::with_capacity(text.len() / 4 * 3), 0u32, 0);
    for byte in text.bytes() {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => continue,
        };
        held = held << 6 | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((held >> bits) as u8);
        }
    }
    out
}
