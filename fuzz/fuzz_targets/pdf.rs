#![no_main]
//! Pictures and fonts of strangers, put into a document.

use libfuzzer_sys::fuzz_target;
use pdf_pages::{About, Document, Font, FontSource, Picture, Rect, Shape, Style};

struct One(Vec<u8>);

impl FontSource for One {
    fn candidates(&self, _: char, _: Style) -> Vec<u32> {
        vec![0]
    }

    fn load(&self, _: u32) -> Option<Font> {
        Font::read_all(self.0.clone()).into_iter().next()
    }
}

fuzz_target!(|data: &[u8]| {
    let mut document = Document::new(One(data.to_vec()));
    document.add_page(100.0, 100.0);
    if let Some(picture) = Picture::read(data)
        .filter(|picture| picture.width as u64 * picture.height as u64 <= 1 << 20)
    {
        let picture = document.add_picture(&picture);
        let place = Rect { x: 0.0, y: 0.0, width: 9.0, height: 9.0 };
        document.picture(picture, &Shape::new(place, [[3.0; 2]; 4]));
    }
    let glyphs = document.glyphs("AB\u{1f600}\u{416}", Style::default(), true);
    document.text(0.0, 50.0, 10.0, [0, 0, 0], &glyphs);
    assert!(document.finish(&About::default()).ends_with(b"%%EOF\n"));
});
