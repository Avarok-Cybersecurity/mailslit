//! Files as a whole. What independent readers see in them is checked in CI.

use pdf_pages::{About, Allowance, Document, Family, Font, FontSource, Rect, Shape, Stored, Style};
use std::cell::RefCell;
use std::rc::Rc;

struct Squares(Rc<RefCell<Vec<char>>>, &'static [u8]);

impl FontSource for Squares {
    fn candidates(&self, c: char, _: Style) -> Vec<u32> {
        self.0.borrow_mut().push(c);
        vec![7]
    }

    fn load(&self, number: u32) -> Option<Font> {
        assert_eq!(number, 7);
        Font::read_all(self.1.to_vec()).pop()
    }
}

fn written(document: &mut Document, text: &str) -> usize {
    let glyphs = document.glyphs(text, Style::default(), true);
    document.text(50.0, 50.0, 10.0, [0, 0, 0], &glyphs);
    glyphs.iter().filter(|glyph| glyph.is_missing()).count()
}

fn count(file: &[u8], what: &str) -> usize {
    file.windows(what.len()).filter(|part| *part == what.as_bytes()).count()
}

#[test]
fn the_same_input_gives_the_same_bytes() {
    let make = || {
        let mut document = Document::new((), Allowance::for_a_mail());
        document.add_page(595.0, 842.0);
        written(&mut document, "Plain text, \u{11b} and \u{416}");
        let stored = document.add_picture(include_bytes!("data/rgba.png").to_vec());
        let Stored::Picture { id: picture, width: 13, height: 11 } = stored else { panic!() };
        assert_eq!(document.add_picture(include_bytes!("data/rgba.png").to_vec()), stored);
        let place = Rect { x: 1.0, y: 1.0, width: 20.0, height: 20.0 };
        document.picture(picture, &Shape::new(place, [[4.0; 2]; 4]));
        document.link(
            Rect { x: 1.0, y: 1.0, width: 20.0, height: 20.0 },
            "https://example.org/\u{e9} (1)",
        );
        document.finish(&About { title: Some("A".into()), ..About::default() })
    };
    let file = make();
    assert_eq!(file, make());
    assert!(file.starts_with(b"%PDF-1.7") && file.ends_with(b"%%EOF\n"));
    assert_eq!((count(&file, "/Type/Page/"), count(&file, "/SMask")), (1, 1));
    assert_eq!(count(&file, "(https://example.org/%C3%A9%20\\(1\\))"), 1);
}

#[test]
fn places_in_the_file_are_right() {
    let mut document = Document::new((), Allowance::for_a_mail());
    for _ in 0..3 {
        document.add_page(100.0, 100.0);
        written(&mut document, "x");
    }
    assert_eq!(document.pages(), 3);
    let file = document.finish(&About::default());
    let text = String::from_utf8_lossy(&file[file.len() - 200..]).into_owned();
    let start: usize =
        text.split("startxref\n").nth(1).unwrap().lines().next().unwrap().parse().unwrap();
    let table = std::str::from_utf8(&file[start..]).unwrap();
    for (number, line) in table.lines().skip(3).take_while(|line| line.ends_with("n ")).enumerate()
    {
        let place: usize = line[..10].parse().unwrap();
        assert!(file[place..].starts_with(format!("{} 0 obj\n", number + 1).as_bytes()));
    }
}

#[test]
fn the_host_is_asked_only_for_what_is_needed() {
    for (font, kind) in [
        (&include_bytes!("data/squares.ttf")[..], "/CIDFontType2"),
        (include_bytes!("data/squares.otf"), "/CIDFontType0C"),
    ] {
        let asked = Rc::default();
        let mut document = Document::new(Squares(Rc::clone(&asked), font), Allowance::for_a_mail());
        document.add_page(100.0, 100.0);
        assert_eq!(
            written(
                &mut document,
                "Za\u{17c}\u{f3}\u{142}\u{107} \u{2192} \u{1f600}\u{1f600}\u{200d}"
            ),
            0
        );
        assert_eq!(*asked.borrow(), ['\u{1f600}']);
        assert_eq!(written(&mut document, "\u{4e2d}"), 1);
        let file = document.finish(&About::default());
        assert_eq!((count(&file, kind), count(&file, "/Type3")), (1, 1));
    }
}

#[test]
fn nothing_is_lost_without_a_font() {
    let mut document = Document::new((), Allowance::for_a_mail());
    document.add_page(100.0, 100.0);
    assert_eq!(written(&mut document, "\u{416}\u{4e2d}\u{5d0}"), 3);
    // More different characters than one font of drawings holds.
    let many: String = ('\u{4e00}'..'\u{4f40}').collect();
    assert_eq!(written(&mut document, &many), 320);
    assert_eq!(count(&document.finish(&About::default()), "/Type3"), 2);
}

#[test]
fn widths_follow_the_design() {
    let mut document = Document::new((), Allowance::for_a_mail());
    let mut width = |text: &str, family, bold| {
        let glyphs = document.glyphs(text, Style { family, bold, italic: false }, true);
        glyphs.iter().map(|glyph| glyph.advance).sum::<f32>()
    };
    assert_eq!(width("iiii", Family::Mono, false), width("MMMM", Family::Mono, true));
    assert!(width("Mail", Family::Sans, false) < width("Mail", Family::Sans, true));
}

#[test]
fn corners_that_are_too_round_become_smaller_together() {
    let rect = Rect { x: 10.0, y: 10.0, width: 40.0, height: 20.0 };
    let shape = Shape::new(rect, [[30.0; 2], [10.0; 2], [0.0; 2], [0.0; 2]]);
    assert_eq!(shape.corners[0], [20.0, 20.0]);
    assert!((shape.corners[1][0] - 20.0 / 3.0).abs() < 0.001);
    let inner = shape.inner([5.0, 5.0, 5.0, 25.0]);
    assert_eq!(inner.rect, Rect { x: 35.0, y: 15.0, width: 10.0, height: 10.0 });
    assert_eq!(inner.corners[0], [0.0, 15.0]);
    assert!(!Shape::new(rect, Default::default()).is_round());
}
