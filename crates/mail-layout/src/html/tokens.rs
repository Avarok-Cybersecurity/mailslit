//! Tags, texts and comments (HTML Living Standard, 13.2.5, without the states that no mail needs).

use super::references::decode;
use alloc::borrow::Cow;
use alloc::string::String;
use alloc::vec::Vec;

pub(super) enum Token<'a> {
    Text(&'a str),
    Start { name: String, attributes: Vec<(String, String)>, closed: bool },
    End(String),
}

pub(super) struct Tokens<'a> {
    rest: &'a str,
}

impl<'a> Tokens<'a> {
    pub fn new(text: &'a str) -> Self {
        Tokens { rest: text }
    }

    /// The text up to the end tag of this element, which is taken too.
    pub fn raw(&mut self, name: &str) -> &'a str {
        let mut from = 0;
        while let Some(at) = self.rest[from..].find("</").map(|at| at + from) {
            let after = &self.rest.as_bytes()[at + 2..];
            if after.len() >= name.len()
                && after[..name.len()].eq_ignore_ascii_case(name.as_bytes())
            {
                let text = &self.rest[..at];
                let end = self.rest[at..].find('>').map_or(self.rest.len(), |end| at + end + 1);
                self.rest = &self.rest[end..];
                return text;
            }
            from = at + 2;
        }
        core::mem::take(&mut self.rest)
    }

    fn cut(&mut self, at: usize) -> &'a str {
        let (text, rest) = self.rest.split_at(at);
        self.rest = rest;
        text
    }

    /// Takes everything up to and with `end`, or all that is left.
    fn skip(&mut self, end: &str) {
        let at = self.rest.find(end).map_or(self.rest.len(), |at| at + end.len());
        self.cut(at);
    }

    fn start(&mut self) -> Token<'a> {
        self.cut(1);
        let name = self.name();
        let mut attributes = Vec::new();
        loop {
            self.cut(
                self.rest.len()
                    - self.rest.trim_start_matches([' ', '\t', '\r', '\n', '\x0c']).len(),
            );
            match self.rest.as_bytes() {
                [] => return Token::Start { name, attributes, closed: false },
                [b'>', ..] => {
                    self.cut(1);
                    return Token::Start { name, attributes, closed: false };
                }
                [b'/', b'>', ..] => {
                    self.cut(2);
                    return Token::Start { name, attributes, closed: true };
                }
                [b'/', ..] => drop(self.cut(1)),
                _ => {
                    let (name, value) = self.attribute();
                    if !attributes.iter().any(|(other, _)| *other == name) {
                        attributes.push((name, value.into_owned()));
                    }
                }
            }
        }
    }

    fn name(&mut self) -> String {
        let end =
            self.rest.find([' ', '\t', '\r', '\n', '\x0c', '/', '>']).unwrap_or(self.rest.len());
        self.cut(end).to_ascii_lowercase()
    }

    fn attribute(&mut self) -> (String, Cow<'a, str>) {
        let first = self.rest.chars().next().map_or(0, char::len_utf8);
        let end = self.rest[first..]
            .find([' ', '\t', '\r', '\n', '\x0c', '/', '>', '='])
            .map_or(self.rest.len(), |at| at + first);
        let name = self.cut(end).to_ascii_lowercase();
        let after = self.rest.trim_start();
        let Some(value) = after.strip_prefix('=') else { return (name, Cow::Borrowed("")) };
        self.rest = value.trim_start();
        let value = match self.rest.chars().next() {
            Some(quote @ ('"' | '\'')) => {
                self.cut(1);
                let end = self.rest.find(quote).unwrap_or(self.rest.len());
                let value = self.cut(end);
                self.cut(self.rest.len().min(1));
                value
            }
            _ => {
                let end =
                    self.rest.find([' ', '\t', '\r', '\n', '\x0c', '>']).unwrap_or(self.rest.len());
                self.cut(end)
            }
        };
        (name, decode(value))
    }
}

impl<'a> Iterator for Tokens<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Token<'a>> {
        loop {
            match self.rest.as_bytes() {
                [] => return None,
                [b'<', b'!', b'-', b'-', ..] => {
                    self.cut(4);
                    if let [b'>', ..] | [b'-', b'>', ..] = self.rest.as_bytes() {
                        self.skip(">");
                    } else {
                        self.skip("-->");
                    }
                }
                // Also the conditions of Word: `<![if !supportLists]>`.
                [b'<', b'!' | b'?', ..] => self.skip(">"),
                [b'<', b'/', first, ..] => {
                    if first.is_ascii_alphabetic() {
                        self.cut(2);
                        let name = self.name();
                        self.skip(">");
                        return Some(Token::End(name));
                    }
                    self.skip(">");
                }
                [b'<', first, ..] if first.is_ascii_alphabetic() => return Some(self.start()),
                bytes => {
                    let from = usize::from(bytes[0] == b'<');
                    let end = self.rest[from..].find('<').map_or(self.rest.len(), |at| at + from);
                    return Some(Token::Text(self.cut(end)));
                }
            }
        }
    }
}
