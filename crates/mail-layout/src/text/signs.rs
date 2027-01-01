//! Word writes bullets as letters of the fonts Symbol and Wingdings. Here they become the signs that are meant.

use crate::css::Signs;

pub(crate) fn meant(c: char, signs: Signs) -> char {
    // The fonts also answer to the codes from U+F000 on.
    let code = match u32::from(c) {
        code @ 0xf020..=0xf0ff => code - 0xf000,
        code => code,
    };
    match signs {
        Signs::Symbol => match code {
            0xb7 => '\u{2022}',
            0xa8 => '\u{2666}',
            0xa7 => '\u{2663}',
            0xd8 => '\u{ac}',
            0xae | 0xe0 => '\u{2192}',
            0xac => '\u{2190}',
            0xb0 => '\u{b0}',
            0xa3 => '\u{2264}',
            0xb3 => '\u{2265}',
            0xb9 => '\u{2260}',
            0x2d => '\u{2212}',
            _ => greek(code).unwrap_or(c),
        },
        Signs::Wingdings => match code {
            0xa7 | 0x6e | 0xa8 | 0x71 => '\u{25a0}',
            0x6c | 0x9f => '\u{25cf}',
            0x75..=0x77 => '\u{2756}',
            0xd8 => '\u{27a2}',
            0xe0 | 0xe8 | 0xf0 => '\u{2192}',
            0xdf | 0xef => '\u{2190}',
            0xfc => '\u{2713}',
            0xfb => '\u{2717}',
            0xab => '\u{2605}',
            0x4a => '\u{263a}',
            0x4c => '\u{2639}',
            0x28 => '\u{260e}',
            0x2a => '\u{2709}',
            _ => c,
        },
    }
}

fn greek(code: u32) -> Option<char> {
    const LETTERS: &str = "\u{391}\u{392}\u{3a7}\u{394}\u{395}\u{3a6}\u{393}\u{397}\u{399}\u{3d1}\u{39a}\u{39b}\u{39c}\
        \u{39d}\u{39f}\u{3a0}\u{398}\u{3a1}\u{3a3}\u{3a4}\u{3a5}\u{3c2}\u{3a9}\u{39e}\u{3a8}\u{396}";
    const SMALL: &str = "\u{3b1}\u{3b2}\u{3c7}\u{3b4}\u{3b5}\u{3c6}\u{3b3}\u{3b7}\u{3b9}\u{3d5}\u{3ba}\u{3bb}\u{3bc}\
        \u{3bd}\u{3bf}\u{3c0}\u{3b8}\u{3c1}\u{3c3}\u{3c4}\u{3c5}\u{3d6}\u{3c9}\u{3be}\u{3c8}\u{3b6}";
    match code {
        0x41..=0x5a => LETTERS.chars().nth(code as usize - 0x41),
        0x61..=0x7a => SMALL.chars().nth(code as usize - 0x61),
        _ => None,
    }
}
