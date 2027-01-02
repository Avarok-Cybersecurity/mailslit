//! Where things stand on the strip, and how the strip becomes pages.

use mail_layout::pdf_pages::{About, Allowance, Document};
use mail_layout::{to_pdf, Content, Engine, FlowEngine, Item, Paper, Pdf, Pictures, Strip, Text};
use std::time::{Duration, Instant};

const PICTURE: &[u8] = include_bytes!("../../pdf-pages/tests/data/rgba.png");

struct Logo;

impl Pictures for Logo {
    fn find(&self, address: &str) -> Option<Vec<u8>> {
        assert!(!address.starts_with("data:"));
        (address == "cid:logo").then(|| PICTURE.to_vec())
    }
}

fn content(html: &str) -> Content<'_> {
    Content { html, header: "", pictures: &Logo, page_height: 785.0 }
}

fn strip(html: &str) -> Strip {
    FlowEngine.lay_out(&content(html), 500.0, &mut Document::new((), Allowance::for_a_mail()))
}

fn texts(strip: &Strip) -> Vec<(String, &Text)> {
    let words = |text: &Text| text.glyphs.iter().map(|glyph| glyph.character()).collect();
    strip
        .items
        .iter()
        .filter_map(
            |item| if let Item::Text(text) = item { Some((words(text), text)) } else { None },
        )
        .collect()
}

fn seen(html: &str) -> String {
    texts(&strip(html)).into_iter().map(|(text, _)| text).collect::<Vec<_>>().join("|")
}

fn pdf(html: &str) -> Pdf {
    to_pdf(
        &FlowEngine,
        &content(html),
        Paper::A4,
        Document::new((), Allowance::for_a_mail()),
        &About::default(),
    )
}

fn pages(pdf: &Pdf) -> usize {
    pdf.file.windows(11).filter(|part| *part == b"/Type/Page/").count()
}

#[test]
fn text_comes_in_order_and_without_what_is_hidden() {
    for (html, expected) in [
        ("<p>one  <b>two</b>\n three</p><p>four<br>five</p>", "one |two| three|four|five"),
        ("<style>.x{display:none}</style>a<span class=x>b</span><!-- c --><script>d</script>", "a"),
        ("<ul><li>a<li>b</ul><ol start=3><li>c</ol>", "\u{2022}|a|\u{2022}|b|3.|c"),
        ("<span style='font-family:Symbol'>\u{b7}</span> x", "\u{2022}| x"),
        ("<pre>a  b\nc</pre>", "a  b|c"),
        // Signs in front of a headline are text like any other, lines for the list of an inbox are not shown.
        ("<a><span>\u{1f607}</span><span>\u{1f607}</span>News</a>", "\u{1f607}|\u{1f607}|News"),
        ("<div style='max-height:0;overflow:hidden'>inbox</div><div style='max-height:0'>b</div>", "b"),
        ("<img src='http://example.org/x.png' alt='Logo'><img src='http://example.org/1.gif' width=1 height=1 alt='no'>", "Logo"),
        ("<![if !supportLists]><span>1.</span><![endif]>item<o:p></o:p>", "1.|item"),
    ] {
        assert_eq!(seen(html), expected, "{html}");
    }
}

#[test]
fn paragraphs_wrap_and_stand_apart() {
    let long = "word ".repeat(200);
    let strip = strip(&format!("<div style='width:200pt'>{long}</div><p>x</p><p>y</p>"));
    let lines = texts(&strip);
    assert!(lines.len() > 20 && lines.iter().all(|(_, text)| text.x + text.width() <= 200.1));
    assert!(lines.windows(2).all(|two| two[1].1.y > two[0].1.y));
    // One line of 12 points and one margin of 12 points: margins that touch count once.
    let [.., (_, x), (_, y)] = &lines[..] else { panic!() };
    assert!((y.y - x.y - 25.8).abs() < 0.2, "{}", y.y - x.y);
}

#[test]
fn cells_stand_beside_each_other() {
    let html = "<table width=100%><tr><td width=100>a<td align=right>b<tr><td colspan=2 bgcolor=red>c</table>";
    let strip = strip(html);
    let [(_, a), (_, b), (_, c)] = &texts(&strip)[..] else { panic!() };
    assert_eq!(a.y, b.y);
    assert!(b.x > 480.0 && b.x + b.width() < 500.0 && c.y > a.y);
    let red = strip.items.iter().find_map(|item| {
        if let Item::Rect(rect, [255, 0, 0]) = item {
            Some(rect)
        } else {
            None
        }
    });
    assert!(red.unwrap().width > 490.0);
}

#[test]
fn pictures_have_their_size_and_are_never_fetched() {
    let html =
        "<img src='cid:logo' width=26><img src='cid:other'><img src='data:image/png;base64,AAAA'>";
    let found: Vec<_> = strip(html)
        .items
        .into_iter()
        .filter_map(|item| {
            if let Item::Picture(rect, _) = item {
                Some((rect.rect.width, rect.rect.height))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(found, [(19.5, 16.5)]);
}

#[test]
fn links_lead_only_to_places_on_the_network() {
    let links =
        |html: &str| strip(html).items.iter().filter(|item| matches!(item, Item::Link(..))).count();
    assert_eq!(links("<a href='https://example.org'>x</a>"), 1);
    assert_eq!(links("<a href='javascript:alert(1)'>x</a><a href='file:///etc/passwd'>y</a><a href='#z'>z</a>"), 0);
}

#[test]
fn only_links_look_like_links() {
    let blue = |html: &str| {
        let strip = strip(&format!("<style>a:link {{color:#0563C1}}</style>{html}"));
        texts(&strip).iter().filter(|(_, text)| text.color == [5, 0x63, 0xc1]).count()
    };
    assert_eq!(blue("<a name=x>y</a>"), 0);
    assert_eq!(blue("<a href='https://example.org'>y</a>"), 1);
}

#[test]
fn pages_cut_no_line() {
    assert_eq!(pages(&pdf("x")), 1);
    assert_eq!(pages(&pdf("")), 1);
    let many = pdf(&"<p>line</p>".repeat(100));
    assert_eq!(pages(&many), 4);
    // A line that is too wide makes the page smaller and not the text shorter.
    assert_eq!(pages(&pdf("<div style='width:900px;background:#eee'>wide</div>")), 1);
}

#[test]
fn lines_set_close_fill_every_page() {
    // 150 lines of 12 points on pages of 785 points, behind a line that could stand alone.
    let many = "x<br>".repeat(150);
    let pdf = pdf(&format!("<p>first</p><div style='font-size:12pt;line-height:1'>{many}</div>"));
    assert_eq!(pages(&pdf), 3);
}

#[test]
fn what_no_font_has_is_told() {
    assert_eq!(pdf("\u{4f60}\u{597d}, \u{17c}\u{f3}\u{142}w").missing, ['\u{4f60}', '\u{597d}']);
}

#[test]
fn hostile_mails_take_no_time() {
    let cases = [
        "<table><tr><td>".repeat(20_000),
        "<table>".to_string() + &"<tr><td colspan=1000 rowspan=1000>x".repeat(2_000),
        "<div style='margin:-9999999px;width:1e30px;height:1e30px;font-size:1e30px'>x".repeat(500),
        "<style>".to_string()
            + &"a b c d e{color:red}".repeat(5_000)
            + "</style>"
            + &"<a><b><c><d><e>x".repeat(5_000),
        "<style>".to_string()
            + &"*{color:red}".repeat(20_000)
            + "</style>"
            + &"<i>x</i>".repeat(20_000),
        "x".repeat(300_000),
        "<ul><li>".repeat(20_000),
        "&".repeat(300_000),
        "<p style='".to_string() + &"a:b;".repeat(100_000) + "'>x",
        "<div style='height:99999999pt'>x</div>".repeat(200),
        "\u{5d0} a ".repeat(50_000),
        "<td style='padding:50%'>".repeat(3_000),
        "<style>".to_string() + &"{".repeat(100_000),
        "<!--".repeat(100_000),
    ];
    for (at, html) in cases.iter().enumerate() {
        let start = Instant::now();
        let pdf = pdf(html);
        assert!(start.elapsed() < Duration::from_secs(20), "case {at}: {:?}", start.elapsed());
        assert!(
            pdf.file.len() < 40_000_000 && pages(&pdf) < 20_000,
            "case {at}: {} {}",
            pdf.file.len(),
            pages(&pdf)
        );
        println!("case {at}: {:?}, {} pages", start.elapsed(), pages(&pdf));
    }
}

/// From left to right: where every picture begins, and how high it stands.
fn places(html: &str) -> Vec<(i32, i32)> {
    let place = |item: &Item| match item {
        Item::Picture(shape, _) => Some((shape.rect.x.round() as i32, shape.rect.y.round() as i32)),
        _ => None,
    };
    strip(html).items.iter().filter_map(place).collect()
}

#[test]
fn pictures_that_are_blocks_stand_alone() {
    let picture = |style: &str| format!("<img src='cid:logo' width=40 height=40 style='{style}'>");
    // The picture is 30 points wide and high, the page 500 wide.
    let block = picture("display:block");
    assert_eq!(places(&format!("{block}{block}")), [(0, 0), (0, 30)]);
    assert_eq!(places(&picture("display:block;margin:0 auto")), [(235, 0)]);
    assert_eq!(places(&picture("display:block;margin-left:auto")), [(470, 0)]);
    assert_eq!(places(&format!("<div style='text-align:center'>{block}</div>")), [(0, 0)]);
    assert_eq!(places(&format!("<div align=center>{block}</div>")), [(235, 0)]);
    let cell = format!("<table cellpadding=0 cellspacing=0><tr><td>{block}<td>{block}</table>");
    assert_eq!(places(&cell), [(0, 0), (30, 0)]);
    assert_eq!(seen("a<img alt='Poster' width=90 style='display:block'>b"), "a|Poster|b");
}

#[test]
fn align_moves_blocks_and_text_align_does_not() {
    let box_ = "<table width=100 cellpadding=0 cellspacing=0><tr><td>x</table>";
    let at = |html: &str| texts(&strip(html))[0].1.x.round();
    for (outer, left) in [
        ("<div align=center>", 212.0),
        ("<center>", 212.0),
        ("<div align=right>", 425.0),
        ("<div style='text-align:center'>", 0.0),
        ("<div align=center><div style='text-align:left'>", 0.0),
        ("<table width=100%><tr><td align=center style='padding:0'>", 212.0),
        // A limit inside counts for the width of what is around it: here 200 points.
        ("<center><table cellpadding=0 cellspacing=0><tr><td><div style='max-width:200pt'>many words and many more words in a text that is longer than the limit</div>", 150.0),
    ] {
        assert!((at(&format!("{outer}{box_}")) - left).abs() <= 2.0, "{outer}");
    }
}
