//! One page with text in many writing systems: `sampler OUT.pdf [FONT...]`. The fonts are tried in this order.
//! Prints the lines that a reader has to find in the file.

use pdf_pages::{About, Allowance, Document, Family, Font, FontSource, Rect, Shape, Stored, Style};

struct Files(Vec<String>);

impl FontSource for Files {
    fn candidates(&self, _: char, _: Style) -> Vec<u32> {
        (0..self.0.len() as u32).collect()
    }

    fn load(&self, number: u32) -> Option<Font> {
        Font::read_all(std::fs::read(&self.0[number as usize]).ok()?).into_iter().next()
    }
}

const LINES: [(&str, bool); 14] = [
    ("English: The quick brown fox jumps over the lazy dog. \u{201c}Quotes\u{201d} \u{2013} 12 \u{20ac}", true),
    ("Deutsch: Zw\u{f6}lf Boxk\u{e4}mpfer jagen Viktor quer \u{fc}ber den gro\u{df}en Sylter Deich", true),
    ("Polski: Za\u{17c}\u{f3}\u{142}\u{107} g\u{119}\u{15b}l\u{105} ja\u{17a}\u{144}; \u{141}\u{f3}d\u{17a}", true),
    ("\u{10c}e\u{161}tina: P\u{159}\u{ed}li\u{161} \u{17e}lu\u{165}ou\u{10d}k\u{fd} k\u{16f}\u{148}; \u{10e}\u{e1}blick\u{e9}", true),
    ("T\u{fc}rk\u{e7}e: \u{11f}\u{131}\u{15f} \u{130}stanbul; Magyar: \u{151}\u{171} \u{150}\u{170}; Rom\u{e2}n\u{103}: \u{219}\u{21b}", true),
    ("Signs: \u{2192} \u{2190} \u{2264} \u{2260} \u{221e} \u{2713} \u{2717} \u{2605} \u{25cf} \u{25a0} \u{2714}", true),
    ("\u{420}\u{443}\u{441}\u{441}\u{43a}\u{438}\u{439}: \u{421}\u{44a}\u{435}\u{448}\u{44c} \u{436}\u{435} \u{435}\u{449}\u{451}", true),
    ("\u{395}\u{3bb}\u{3bb}\u{3b7}\u{3bd}\u{3b9}\u{3ba}\u{3ac}: \u{3ba}\u{3b1}\u{3bb}\u{3b7}\u{3bc}\u{3ad}\u{3c1}\u{3b1}", true),
    ("\u{4e2d}\u{6587}: \u{4f60}\u{597d}\u{ff0c}\u{4e16}\u{754c}", true),
    ("\u{65e5}\u{672c}\u{8a9e}: \u{3053}\u{3093}\u{306b}\u{3061}\u{306f} \u{30bb}\u{30ab}\u{30a4}", true),
    ("\u{d55c}\u{ad6d}\u{c5b4}: \u{c548}\u{b155}\u{d558}\u{c138}\u{c694}", true),
    ("\u{627}\u{644}\u{633}\u{644}\u{627}\u{645} \u{639}\u{644}\u{64a}\u{643}\u{645}", false),
    ("\u{5e9}\u{5dc}\u{5d5}\u{5dd} (\u{5e2}\u{5d5}\u{5dc}\u{5dd})", false),
    ("Emoji: \u{1f600} \u{1f44d} \u{1f680}", true),
];

fn main() -> std::io::Result<()> {
    let mut arguments = std::env::args().skip(1);
    let out = arguments.next().ok_or_else(|| std::io::Error::other("sampler OUT.pdf [FONT...]"))?;
    let mut document = Document::new(Files(arguments.collect()), Allowance::for_a_mail());
    document.add_page(595.28, 841.89);
    let mut y = 60.0;
    for (line, rightwards) in LINES {
        let style = Style::default();
        let glyphs = document.glyphs(line, style, rightwards);
        document.text(50.0, y, 14.0, [0, 0, 0], &glyphs);
        println!("{line}");
        y += 24.0;
    }
    for family in [Family::Sans, Family::Serif, Family::Mono] {
        for (bold, italic) in [(false, false), (true, false), (false, true), (true, true)] {
            let style = Style { family, bold, italic };
            let text = "Hamburgefonts \u{11b} \u{11e} \u{15e} \u{416}\u{436} 0123 \u{20ac}";
            let glyphs = document.glyphs(text, style, true);
            document.text(50.0, y, 12.0, [30, 30, 120], &glyphs);
            let width = glyphs.iter().map(|glyph| glyph.advance).sum::<f32>() * 12.0;
            document.rect(Rect { x: 50.0, y: y + 3.0, width, height: 0.6 }, [200, 60, 60]);
            y += 19.0;
        }
    }
    document.link(Rect { x: 50.0, y: 46.0, width: 300.0, height: 18.0 }, "https://example.org/a b");
    for (at, file) in
        [&include_bytes!("../tests/data/rgba.png")[..], include_bytes!("../tests/data/photo.jpg")]
            .into_iter()
            .enumerate()
    {
        if let Stored::Picture { id: picture, .. } = document.add_picture(file.to_vec()) {
            document.picture(
                picture,
                &Shape::new(
                    Rect { x: 50.0 + 120.0 * at as f32, y, width: 104.0, height: 88.0 },
                    Default::default(),
                ),
            );
        }
    }
    let about = About {
        title: Some("Sampler \u{2013} \u{43f}\u{440}\u{43e}\u{431}\u{430}".into()),
        ..About::default()
    };
    std::fs::write(out, document.finish(&about))
}
