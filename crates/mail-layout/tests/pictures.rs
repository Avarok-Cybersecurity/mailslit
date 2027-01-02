//! How often a picture is unpacked, and what stands in the place of one that is too large.

use mail_layout::pdf_pages::{About, Allowance, Document};
use mail_layout::{to_pdf, Content, Engine, FlowEngine, Item, Paper, Pictures};

struct Logo;

impl Pictures for Logo {
    fn find(&self, _: &str) -> Option<Vec<u8>> {
        Some(include_bytes!("../../pdf-pages/tests/data/rgba.png").to_vec())
    }
}

fn content(html: &str) -> Content<'_> {
    Content { html, header: "", pictures: &Logo, page_height: 785.0 }
}

fn letters(item: &Item) -> String {
    let Item::Text(text) = item else { return String::new() };
    text.glyphs.iter().map(|glyph| glyph.character()).collect()
}

#[test]
fn a_picture_is_stored_once_and_what_is_too_large_is_named() {
    let html = "<img src='cid:logo'><img src='cid:logo'><table><tr><td width=3000><img src='cid:logo'></table>";
    let pdf = |allowance| {
        let document = Document::new((), allowance);
        to_pdf(&FlowEngine, &content(html), Paper::A4, document, &About::default())
    };
    let pixels = Allowance::for_a_mail().pixels - pdf(Allowance::for_a_mail()).allowance.pixels;
    assert!(pixels > 0);
    let just = pdf(Allowance { pixels, beyond: pixels });
    assert_eq!((just.too_large, just.allowance.pixels), (0, 0));
    let less = pdf(Allowance { pixels: pixels - 1, beyond: pixels });
    assert_eq!((less.too_large, less.allowance.pixels), (1, pixels - 1));
    let strip = FlowEngine.lay_out(
        &content(html),
        500.0,
        &mut Document::new((), Allowance { pixels: 0, beyond: 0 }),
    );
    let words: String = strip.items.iter().map(letters).collect();
    assert_eq!(words.replace(' ', "").matches("[pictureleftout:toolarge]").count(), 3, "{words}");
}

#[test]
fn many_pictures_of_few_bytes_end_at_the_allowance() {
    struct Many;
    impl Pictures for Many {
        /// A GIF of 43 bytes that claims 40 million pixels and has one; each address has another file.
        fn find(&self, address: &str) -> Option<Vec<u8>> {
            let number: u16 = address.strip_prefix("cid:")?.parse().ok()?;
            let mut file = b"GIF89a\x40\x1f\x88\x13\x80\0\0".to_vec();
            file.extend([0; 4].into_iter().chain(number.to_le_bytes()));
            file.extend(b",\0\0\0\0\x01\0\x01\0\0\x02\x02\x4c\x01\0;");
            Some(file)
        }
    }
    let html: String = (0..1000).map(|at| format!("<img src='cid:{at}'>")).collect();
    let content = Content { pictures: &Many, ..content(&html) };
    let all = Allowance::for_a_mail();
    let pdf = to_pdf(&FlowEngine, &content, Paper::A4, Document::new((), all), &About::default());
    assert_eq!((pdf.too_large, all.pixels - pdf.allowance.pixels), (998, 80_000_000));
}
