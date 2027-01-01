//! What stands in front of the items of a list.

use crate::css::Marker;
use alloc::string::{String, ToString};

pub(crate) fn text(marker: Marker, number: i32) -> String {
    let text = match marker {
        Marker::None => return String::new(),
        Marker::Disc => return "\u{2022}".into(),
        Marker::Circle => return "\u{274d}".into(),
        Marker::Square => return "\u{25a0}".into(),
        Marker::LowerAlpha => letters(number).to_lowercase(),
        Marker::UpperAlpha => letters(number),
        Marker::LowerRoman => roman(number).to_lowercase(),
        Marker::UpperRoman => roman(number),
        Marker::Decimal => number.to_string(),
    };
    text + "."
}

fn letters(number: i32) -> String {
    let mut out = String::new();
    let mut rest = number;
    while rest > 0 {
        rest -= 1;
        out.insert(0, char::from(b'A' + (rest % 26) as u8));
        rest /= 26;
    }
    if out.is_empty() {
        number.to_string()
    } else {
        out
    }
}

fn roman(number: i32) -> String {
    const PARTS: [(i32, &str); 13] = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    if !(1..4000).contains(&number) {
        return number.to_string();
    }
    let (mut out, mut rest) = (String::new(), number);
    for (value, letters) in PARTS {
        while rest >= value {
            out.push_str(letters);
            rest -= value;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_in_letters() {
        let all = [
            (Marker::LowerAlpha, 28, "ab."),
            (Marker::UpperRoman, 1994, "MCMXCIV."),
            (Marker::Decimal, -3, "-3."),
        ];
        for (marker, number, expected) in all {
            assert_eq!(text(marker, number), expected);
        }
        assert_eq!(text(Marker::UpperRoman, 0), "0.");
    }
}
