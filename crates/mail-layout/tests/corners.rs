//! Round corners: of backgrounds, borders and pictures, and of what lies in them.

use mail_layout::pdf_pages::{Allowance, Document, Shape};
use mail_layout::{Content, Engine, FlowEngine, Item, Pictures};

const PICTURE: &[u8] = include_bytes!("../../pdf-pages/tests/data/rgba.png");

struct Logo;

impl Pictures for Logo {
    fn find(&self, _: &str) -> Option<Vec<u8>> {
        Some(PICTURE.to_vec())
    }
}

/// Every shape and picture with its radii in points, rounded.
fn corners(html: &str) -> Vec<[i32; 4]> {
    let content = Content { html, header: "", pictures: &Logo, page_height: 785.0 };
    let strip =
        FlowEngine.lay_out(&content, 500.0, &mut Document::new((), Allowance::for_a_mail()));
    let round = |shape: &Shape| shape.corners.map(|corner| corner[0].round() as i32);
    strip
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Shape(shape, _) | Item::Picture(shape, _) => Some(round(shape)),
            _ => None,
        })
        .collect()
}

#[test]
fn backgrounds_borders_and_pictures_are_round() {
    for (style, expected) in [
        ("background:red", vec![]),
        ("background:red;border-radius:8px", vec![[6; 4]]),
        ("height:40pt;background:red;border-radius:0 0 20px 20px", vec![[0, 0, 15, 15]]),
        ("background:red;border-top-left-radius:4pt", vec![[4, 0, 0, 0]]),
        ("height:20pt;background:red;border-radius:10pt/2pt", vec![[10; 4]]),
        ("border:1px solid red;border-radius:4pt", vec![[4; 4]]),
        ("background:red;border:1px solid blue;border-radius:4pt", vec![[4; 4]; 2]),
        // Borders that differ are drawn straight.
        ("border-bottom:1px solid red;border-radius:4pt", vec![]),
        ("width:20pt;height:20pt;background:red;border-radius:50%", vec![[10; 4]]),
    ] {
        assert_eq!(corners(&format!("<div style='{style}'>x</div>")), expected, "{style}");
    }
    assert_eq!(corners("<img src=cid:a width=40 height=40 style='border-radius:50%'>"), [[15; 4]]);
    let cell = "<table><tr><td style='background:red;border-radius:5px'>Buy</td></tr></table>";
    assert_eq!(corners(cell), [[4; 4]]);
}

#[test]
fn what_lies_in_a_corner_is_cut_where_the_mail_says_so() {
    let card = |more: &str| {
        let (head, foot) =
            ("<div style='background:red'>a</div>", "<div style='background:blue'>b</div>");
        format!("<div style='border-radius:10pt;{more}'>{head}{foot}</div>")
    };
    assert_eq!(corners(&card("")), Vec::<[i32; 4]>::new());
    assert_eq!(corners(&card("overflow:hidden")), [[10, 10, 0, 0], [0, 0, 10, 10]]);
}
