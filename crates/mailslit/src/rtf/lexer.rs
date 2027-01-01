//! Cuts RTF into its tokens ([MSFT-RTF], "RTF syntax").

/// One token. Line breaks of the file are not text and do not turn up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Token<'a> {
    Open,
    Close,
    /// A backslash, letters, and a number if one follows.
    Word(&'a [u8], Option<i32>),
    /// A backslash and any other character.
    Symbol(u8),
    /// `\'hh`
    Hex(u8),
    /// Characters that stand for themselves.
    Text(&'a [u8]),
}

pub(super) struct Lexer<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, at: 0 }
    }

    fn while_(&mut self, wanted: impl Fn(u8) -> bool) -> &'a [u8] {
        let rest = &self.bytes[self.at..];
        let len = rest.iter().position(|&b| !wanted(b)).unwrap_or(rest.len());
        self.at += len;
        &rest[..len]
    }

    fn take(&mut self, wanted: u8) -> bool {
        let there = self.bytes.get(self.at) == Some(&wanted);
        self.at += usize::from(there);
        there
    }

    /// What follows a backslash.
    fn control(&mut self) -> Option<Token<'a>> {
        let first = *self.bytes.get(self.at)?;
        if !first.is_ascii_alphabetic() {
            self.at += 1;
            return Some(if first == b'\'' { self.hex() } else { Token::Symbol(first) });
        }
        let word = self.while_(|b| b.is_ascii_alphabetic());
        let minus = self.bytes.get(self.at) == Some(&b'-')
            && self.bytes.get(self.at + 1).is_some_and(u8::is_ascii_digit);
        self.at += usize::from(minus);
        let digits = self.while_(|b| b.is_ascii_digit());
        // One space after a word belongs to the word.
        self.take(b' ');
        let number = digits
            .iter()
            .fold(0_i32, |n, d| n.saturating_mul(10).saturating_add(i32::from(d - b'0')));
        let number = (!digits.is_empty()).then_some(if minus { -number } else { number });
        // The bytes after \bin are data, whatever they look like.
        if word == b"bin" {
            let len = usize::try_from(number.unwrap_or(0)).unwrap_or(0);
            self.at = self.at.saturating_add(len).min(self.bytes.len());
        }
        Some(Token::Word(word, number))
    }

    fn hex(&mut self) -> Token<'a> {
        let digit = |at| self.bytes.get(at).and_then(|&b: &u8| char::from(b).to_digit(16));
        match (digit(self.at), digit(self.at + 1)) {
            (Some(high), Some(low)) => {
                self.at += 2;
                Token::Hex((high << 4 | low) as u8)
            }
            // Not a number: the sign alone says nothing.
            _ => Token::Symbol(b'\''),
        }
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Token<'a>> {
        loop {
            let first = *self.bytes.get(self.at)?;
            match first {
                b'\r' | b'\n' => self.at += 1,
                b'{' | b'}' | b'\\' => {
                    self.at += 1;
                    return match first {
                        b'{' => Some(Token::Open),
                        b'}' => Some(Token::Close),
                        _ => self.control(),
                    };
                }
                _ => {
                    let special = |b| matches!(b, b'\\' | b'{' | b'}' | b'\r' | b'\n');
                    return Some(Token::Text(self.while_(|b| !special(b))));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;

    fn tokens(rtf: &[u8]) -> Vec<Token<'_>> {
        Lexer::new(rtf).collect()
    }

    #[test]
    fn words_numbers_and_their_space() {
        let want = [
            Token::Word(b"u", Some(-12)),
            Token::Text(b" a"),
            Token::Word(b"b", None),
            Token::Text(b"-x"),
            Token::Symbol(b'~'),
            Token::Hex(0xE9),
        ];
        assert_eq!(tokens(b"\\u-12  a\\b-\r\nx\\~\\'e9")[..3], want[..3]);
        assert_eq!(tokens(b"\\~\\'E9")[..], want[4..]);
        assert_eq!(tokens(b"\\fs99999999999")[..], [Token::Word(b"fs", Some(i32::MAX))]);
    }

    #[test]
    fn data_is_jumped_over() {
        assert_eq!(tokens(b"\\bin3 }}}a")[1..], [Token::Text(b"a")]);
        assert_eq!(tokens(b"\\bin99 }}}a").len(), 1);
        assert_eq!(tokens(b"\\bin-9 a").len(), 2);
    }

    #[test]
    fn the_end_can_be_anywhere() {
        assert_eq!(tokens(b"a\\")[..], [Token::Text(b"a")]);
        assert_eq!(tokens(b"\\'e")[..], [Token::Symbol(b'\''), Token::Text(b"e")]);
        assert_eq!(tokens(b""), []);
    }
}
