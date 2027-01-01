use super::values::color;
use super::*;
use crate::html::parse;
use pdf_pages::Family;

fn look(css: &str) -> Look {
    let around = Look::page();
    let mut look = around.inherit();
    let all: alloc::vec::Vec<_> = declarations(css).collect();
    apply_all(
        &mut look,
        &around,
        all.iter().map(|(name, value, important)| (name.as_str(), *value, *important)),
    );
    look
}

#[test]
fn colors_in_all_their_forms() {
    for (text, expected) in [
        ("red", Some(Some([255, 0, 0]))),
        ("#1f497D", Some(Some([0x1f, 0x49, 0x7d]))),
        ("#abc", Some(Some([0xaa, 0xbb, 0xcc]))),
        ("rgb(1, 2,3)", Some(Some([1, 2, 3]))),
        ("rgba(0,0,0,0.5)", Some(Some([128; 3]))),
        ("transparent", Some(None)),
        ("FFFFFF", Some(Some([255; 3]))),
        ("url(x)", None),
    ] {
        assert_eq!(color(text), expected, "{text}");
    }
}

#[test]
fn declarations_change_the_look() {
    let found = look("margin:0in 1em 7.5pt;font: bold italic 10pt/1.5 'Courier New', serif; color:#00F !important");
    let points = Length::Points;
    assert_eq!(found.margin, [points(0.0), points(10.0), points(7.5), points(10.0)]);
    assert_eq!((found.font.bold, found.font.italic, found.font.family), (true, true, Family::Mono));
    assert_eq!((found.size, found.line, found.color), (10.0, LineHeight::Times(1.5), [0, 0, 255]));
    let found =
        look("border:none;border-top:solid #E1E1E1 1.0pt;padding:3.0pt 0in 0in 0in;width:50%");
    assert_eq!(found.border[0], Border { width: 1.0, color: Some([0xe1; 3]), visible: true });
    assert_eq!((found.border[1].size(), found.width), (0.0, Length::Part(0.5)));
    assert_eq!(
        look("font-family:\"Segoe UI\",Times;color:nothing;width:x").font.family,
        Family::Sans
    );
    assert_eq!(look("background:url(a;b) #fff").background, Some([255; 3]));
}

#[test]
fn rules_are_weighed() {
    let sheet = Sheet::read(
        "<!-- /* x */ @font-face {font-family:X;} p.MsoNormal, li.MsoNormal {color:red}
         p {color:green} #a {color:blue} div > p {color:gray} table p {color:black}
         @media (max-width:480px) { p {color:white !important} } @media screen { p {margin:0} } a:hover{color:red} -->",
    );
    let document = parse("<div><p class='msonormal x' id=a>t</p></div><p>u</p>");
    let found = |path: &[usize], at: usize| {
        let all = sheet.matching(&document, path, document.element(at).unwrap());
        all.iter().map(|(_, value, _)| *value).collect::<alloc::vec::Vec<_>>().join(" ")
    };
    assert_eq!(found(&[0, 1], 2), "green 0 gray red blue");
    assert_eq!(found(&[0], 4), "green 0");
}
