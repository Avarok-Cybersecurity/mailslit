//! Arabic letters take the shape that their neighbours ask for.
//!
//! The shapes have characters of their own in Unicode, which nearly every font with Arabic letters holds.

use super::letters::{ARABIC, LAM_ALEF};
use alloc::vec::Vec;

/// A character as it is drawn, and the one or two that were written.
pub(crate) type Shaped = (char, (char, Option<char>));

fn shapes(c: char) -> Option<&'static [u16; 4]> {
    let code = u16::try_from(u32::from(c)).ok()?;
    ARABIC.binary_search_by_key(&code, |letter| letter.0).ok().map(|at| &ARABIC[at].1)
}

fn is_mark(c: char) -> bool {
    matches!(c, '\u{610}'..='\u{61a}' | '\u{64b}'..='\u{65f}' | '\u{670}' | '\u{6d6}'..='\u{6dc}'
        | '\u{6df}'..='\u{6e4}' | '\u{6e7}' | '\u{6e8}' | '\u{6ea}'..='\u{6ed}')
}

/// Whether a letter reaches to the next one, and to the one before it.
fn joins(c: char) -> (bool, bool) {
    if matches!(c, '\u{640}' | '\u{200d}') {
        return (true, true);
    }
    shapes(c).map_or((false, false), |shapes| (shapes[2] != 0, shapes[1] != 0))
}

/// The text in the shapes that are drawn, in the order in which it is read.
pub(crate) fn shape(text: &str) -> Vec<Shaped> {
    let letters: Vec<char> = text.chars().collect();
    let mut out = Vec::with_capacity(letters.len());
    let mut before = false;
    let mut at = 0;
    while at < letters.len() {
        let c = letters[at];
        at += 1;
        if is_mark(c) {
            out.push((c, (c, None)));
            continue;
        }
        if let ('\u{644}', Some(&next)) = (c, letters.get(at)) {
            if let Some((_, pair)) =
                LAM_ALEF.iter().find(|(second, _)| u32::from(*second) == u32::from(next))
            {
                let drawn = char::from_u32(u32::from(pair[usize::from(before)])).unwrap_or(c);
                out.push((drawn, (c, Some(next))));
                before = false;
                at += 1;
                continue;
            }
        }
        let (forward, backward) = joins(c);
        let next = letters[at..].iter().find(|c| !is_mark(**c)).is_some_and(|&next| joins(next).1);
        let drawn = shapes(c).map_or(0, |shapes| {
            let wanted = usize::from(before && backward) + 2 * usize::from(next && forward);
            if shapes[wanted] == 0 {
                shapes[0]
            } else {
                shapes[wanted]
            }
        });
        let drawn = char::from_u32(u32::from(drawn)).filter(|&drawn| drawn != '\0').unwrap_or(c);
        out.push((drawn, (c, None)));
        before = forward;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;

    fn drawn(text: &str) -> String {
        shape(text).into_iter().map(|(drawn, _)| drawn).collect()
    }

    #[test]
    fn letters_join() {
        // "salam": seen at the beginning, lam with alef at the end, meem alone.
        assert_eq!(drawn("\u{633}\u{644}\u{627}\u{645}"), "\u{feb3}\u{fefc}\u{fee1}");
        // "kitab": kaf, teh, alef, beh.
        assert_eq!(drawn("\u{643}\u{62a}\u{627}\u{628}"), "\u{fedb}\u{fe98}\u{fe8e}\u{fe8f}");
    }

    #[test]
    fn marks_and_spaces() {
        assert_eq!(drawn("\u{628}\u{64e}\u{628}"), "\u{fe91}\u{64e}\u{fe90}");
        assert_eq!(drawn("\u{628} \u{628}"), "\u{fe8f} \u{fe8f}");
        assert_eq!(drawn("plain"), "plain");
    }
}
