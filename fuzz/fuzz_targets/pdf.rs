#![no_main]
//! Pictures and fonts of strangers, put into a document.

use libfuzzer_sys::fuzz_target;
use pdf_pages::{About, Allowance, Document, Font, FontSource, Rect, Shape, Stored, Style};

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
    let all = Allowance { pixels: 1 << 20, beyond: 1 << 18 };
    let mut document = Document::new(One(data.to_vec()), all);
    document.add_page(100.0, 100.0);
    let stored = document.add_picture(data.to_vec());
    let left = document.allowance();
    if let Stored::Picture { id, width, height } = stored {
        let pixels = u64::from(width) * u64::from(height);
        // JPEG files are passed on as they are; everything else is counted.
        assert!(data.starts_with(&[0xff, 0xd8]) || left.pixels == all.pixels - pixels);
        let place = Rect { x: 0.0, y: 0.0, width: 9.0, height: 9.0 };
        document.picture(id, &Shape::new(place, [[3.0; 2]; 4]));
    }
    assert_eq!(document.add_picture(data.to_vec()), stored);
    assert_eq!(document.allowance(), left);
    assert_eq!(document.too_large(), usize::from(stored == Stored::TooLarge));
    let glyphs = document.glyphs("AB\u{1f600}\u{416}", Style::default(), true);
    document.text(0.0, 50.0, 10.0, [0, 0, 0], &glyphs);
    assert!(document.finish(&About::default()).ends_with(b"%%EOF\n"));
});
