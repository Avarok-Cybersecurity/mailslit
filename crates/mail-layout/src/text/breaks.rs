//! Where a line may end (the part of Unicode Standard Annex 14 that mails need).

fn is_wide(c: char) -> bool {
    matches!(c, '\u{2e80}'..='\u{a4cf}' | '\u{ac00}'..='\u{d7a3}' | '\u{f900}'..='\u{faff}' | '\u{fe30}'..='\u{fe4f}'
        | '\u{ff00}'..='\u{ffef}' | '\u{1f300}'..='\u{1faff}' | '\u{20000}'..='\u{3fffd}')
}

/// Signs that close something, and small kana: they never begin a line.
fn closes(c: char) -> bool {
    matches!(
        c,
        ')' | ']'
            | '}'
            | '!'
            | '?'
            | ','
            | '.'
            | ':'
            | ';'
            | '%'
            | '\u{2019}'
            | '\u{201d}'
            | '\u{2026}'
            | '\u{3001}'
            ..='\u{3003}'
                | '\u{3005}'
                | '\u{3009}'
                | '\u{300b}'
                | '\u{300d}'
                | '\u{300f}'
                | '\u{3011}'
                | '\u{3015}'
                | '\u{3017}'
                | '\u{301c}'
                | '\u{3041}'
                | '\u{3043}'
                | '\u{3045}'
                | '\u{3047}'
                | '\u{3049}'
                | '\u{3063}'
                | '\u{3083}'
                | '\u{3085}'
                | '\u{3087}'
                | '\u{30a1}'
                | '\u{30a3}'
                | '\u{30a5}'
                | '\u{30a7}'
                | '\u{30a9}'
                | '\u{30c3}'
                | '\u{30e3}'
                | '\u{30e5}'
                | '\u{30e7}'
                | '\u{30fb}'
                | '\u{30fc}'
                | '\u{ff01}'
                | '\u{ff09}'
                | '\u{ff0c}'
                | '\u{ff0e}'
                | '\u{ff1a}'
                | '\u{ff1b}'
                | '\u{ff1f}'
                | '\u{ff3d}'
                | '\u{ff5d}'
    )
}

/// Signs that open something: they never end a line.
fn opens(c: char) -> bool {
    matches!(
        c,
        '(' | '['
            | '{'
            | '\u{2018}'
            | '\u{201c}'
            | '\u{3008}'
            | '\u{300a}'
            | '\u{300c}'
            | '\u{300e}'
            | '\u{3010}'
            | '\u{3014}'
            | '\u{3016}'
            | '\u{ff08}'
            | '\u{ff3b}'
            | '\u{ff5b}'
    )
}

/// Whether a line may end between two characters. Spaces belong to the line that they end.
pub(crate) fn between(before: char, after: char) -> bool {
    if after == ' ' || after == '\u{a0}' || before == '\u{a0}' {
        return false;
    }
    match before {
        ' ' | '\u{200b}' | '\u{2014}' => true,
        // A picture or another box within the line.
        '\u{fffc}' => !closes(after),
        '-' | '\u{2010}' | '\u{2013}' | '\u{ad}' => after.is_alphabetic(),
        '/' => after.is_alphabetic(),
        _ if after == '\u{fffc}' => !opens(before),
        _ => (is_wide(before) || is_wide(after)) && !closes(after) && !opens(before),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;
    use alloc::vec::Vec;

    #[test]
    fn lines_end_where_people_end_them() {
        for (text, expected) in [
            ("one two  three", "one |two  |three"),
            ("well-known 5-3 -x", "well-|known |5-3 |-|x"),
            ("a\u{a0}b (c)", "a\u{a0}b |(c)"),
            (
                "\u{4f60}\u{597d}\u{3002}\u{300c}\u{4e16}\u{300d}",
                "\u{4f60}|\u{597d}\u{3002}|\u{300c}\u{4e16}\u{300d}",
            ),
            ("x\u{200b}y", "x\u{200b}|y"),
        ] {
            let letters: Vec<char> = text.chars().collect();
            let mut out = String::new();
            for (at, &c) in letters.iter().enumerate() {
                if at > 0 && between(letters[at - 1], c) {
                    out.push('|');
                }
                out.push(c);
            }
            assert_eq!(out, expected);
        }
    }
}
