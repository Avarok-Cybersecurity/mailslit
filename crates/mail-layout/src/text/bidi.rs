//! The order of text that is read from right to left (Unicode Standard Annex 9), without its embedding marks.

use alloc::vec::Vec;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Class {
    Left,
    Right,
    Arabic,
    /// European digits, what stands at numbers, and what stands between them.
    Digit,
    Sign,
    Unit,
    Comma,
    ArabicDigit,
    Mark,
    Neutral,
}

fn class(c: char) -> Class {
    match c {
        '0'..='9' => Class::Digit,
        '+' | '-' | '\u{2212}' => Class::Sign,
        '#' | '$' | '%' | '\u{a2}'..='\u{a5}' | '\u{b0}' | '\u{b1}' | '\u{20a0}'..='\u{20cf}' => {
            Class::Unit
        }
        ',' | '.' | '/' | ':' | '\u{a0}' => Class::Comma,
        '\u{660}'..='\u{669}' | '\u{66b}' | '\u{66c}' => Class::ArabicDigit,
        '\u{300}'..='\u{36f}'
        | '\u{591}'..='\u{5bd}'
        | '\u{610}'..='\u{61a}'
        | '\u{64b}'..='\u{65f}'
        | '\u{670}' => Class::Mark,
        '\u{5be}'..='\u{5ff}' | '\u{7c0}'..='\u{85f}' | '\u{200f}' | '\u{fb1d}'..='\u{fb4f}' => {
            Class::Right
        }
        '\u{600}'..='\u{7bf}'
        | '\u{860}'..='\u{8ff}'
        | '\u{fb50}'..='\u{fdff}'
        | '\u{fe70}'..='\u{fefc}' => Class::Arabic,
        _ if c.is_alphabetic() || c == '\u{200e}' => Class::Left,
        _ => Class::Neutral,
    }
}

/// Whether anything in the text is read from right to left.
pub(crate) fn is_needed(text: &[char]) -> bool {
    text.iter().any(|&c| {
        c >= '\u{590}' && matches!(class(c), Class::Right | Class::Arabic | Class::ArabicDigit)
    })
}

/// The level of each character: even ones are read from left to right, odd ones from right to left.
pub(crate) fn levels(text: &[char], leftwards: bool) -> Vec<u8> {
    let base = u8::from(leftwards);
    let start = if leftwards { Class::Right } else { Class::Left };
    let mut classes: Vec<Class> = text.iter().map(|&c| class(c)).collect();
    weak(&mut classes, start);
    neutral(&mut classes, start);
    classes
        .iter()
        .map(|class| match class {
            Class::Right => 1,
            Class::Digit | Class::ArabicDigit => base + 2 - base % 2,
            _ => base + base % 2,
        })
        .map(|level| if base == 0 { level } else { level.max(1) })
        .collect()
}

/// Rules W1 to W7: numbers and what belongs to them.
fn weak(classes: &mut [Class], start: Class) {
    let (mut before, mut strong) = (start, start);
    for class in classes.iter_mut() {
        match *class {
            Class::Mark => *class = before,
            Class::Digit if strong == Class::Arabic => *class = Class::ArabicDigit,
            Class::Left | Class::Right | Class::Arabic => strong = *class,
            _ => {}
        }
        before = *class;
    }
    for at in 0..classes.len() {
        let next = classes.get(at + 1).copied();
        let before = at.checked_sub(1).map(|at| classes[at]);
        if matches!(classes[at], Class::Sign | Class::Comma) {
            let number = before.filter(|class| Some(*class) == next);
            classes[at] = match number {
                Some(Class::Digit) => Class::Digit,
                Some(Class::ArabicDigit) if classes[at] == Class::Comma => Class::ArabicDigit,
                _ => Class::Neutral,
            };
        }
    }
    let mut at = 0;
    while at < classes.len() {
        let length = classes[at..].iter().take_while(|class| **class == Class::Unit).count();
        if length > 0 {
            let number = at.checked_sub(1).is_some_and(|at| classes[at] == Class::Digit)
                || classes.get(at + length) == Some(&Class::Digit);
            classes[at..at + length].fill(if number { Class::Digit } else { Class::Neutral });
        }
        at += length.max(1);
    }
    let mut strong = start;
    for class in classes {
        match *class {
            Class::Arabic => (*class, strong) = (Class::Right, Class::Right),
            Class::Left | Class::Right => strong = *class,
            Class::Digit if strong == Class::Left => *class = Class::Left,
            _ => {}
        }
    }
}

/// Rules N1 and N2: what has no direction takes that of its neighbours, if both have the same one.
fn neutral(classes: &mut [Class], start: Class) {
    let side = |class: Class| if class == Class::Left { Class::Left } else { Class::Right };
    let mut before = start;
    let mut at = 0;
    while at < classes.len() {
        let length = classes[at..].iter().take_while(|class| **class == Class::Neutral).count();
        if length == 0 {
            before = side(classes[at]);
            at += 1;
            continue;
        }
        let after = classes.get(at + length).map_or(start, |&class| side(class));
        classes[at..at + length].fill(if before == after { before } else { start });
        at += length;
    }
}

/// Rule L2: the order in which the parts of a line stand, from left to right.
pub(crate) fn order(levels: &[u8]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..levels.len()).collect();
    for level in (1..=levels.iter().copied().max().unwrap_or(0)).rev() {
        let mut at = 0;
        while at < order.len() {
            let length = order[at..].iter().take_while(|&&part| levels[part] >= level).count();
            order[at..at + length].reverse();
            at += length.max(1);
        }
    }
    order
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;

    fn seen(text: &str, leftwards: bool) -> String {
        let text: Vec<char> = text.chars().collect();
        order(&levels(&text, leftwards)).into_iter().map(|at| text[at]).collect()
    }

    #[test]
    fn text_is_put_in_the_order_of_the_page() {
        // A, B, C for Hebrew letters make the cases easy to read.
        let hebrew = |text: &str| -> String {
            text.chars()
                .map(|c| {
                    if c.is_ascii_uppercase() {
                        char::from_u32(c as u32 - 65 + 0x5d0).unwrap()
                    } else {
                        c
                    }
                })
                .collect()
        };
        for (text, leftwards, expected) in [
            ("abc", false, "abc"),
            ("ABC", false, "CBA"),
            ("a BC d", false, "a CB d"),
            ("A 123 B", false, "B 123 A"),
            ("ab AB 12.5% c", false, "ab 12.5% BA c"),
            ("AB cd", true, "cd BA"),
            ("AB, cd.", true, ".cd ,BA"),
        ] {
            assert_eq!(seen(&hebrew(text), leftwards), hebrew(expected), "{text}");
        }
        assert!(!is_needed(&['a', '\u{416}', '\u{4e2d}']));
    }
}
