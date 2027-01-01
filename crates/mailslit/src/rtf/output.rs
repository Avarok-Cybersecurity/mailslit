//! Collects the text that comes out of RTF.

use super::wrapped::Source;
use crate::CodePage;
use alloc::string::String;
use alloc::vec::Vec;

pub(super) struct Output {
    text: String,
    source: Source,
    /// Bytes that were not decoded yet, because one character can take two of them.
    pending: Vec<u8>,
    page: CodePage,
    /// The first half of a character beyond U+FFFF.
    high: Option<u16>,
}

impl Output {
    pub fn new(size: usize, source: Source) -> Self {
        let (text, pending) = (String::with_capacity(size), Vec::new());
        Self { text, source, pending, page: CodePage::WINDOWS_1252, high: None }
    }

    /// Text in a code page.
    pub fn bytes(&mut self, bytes: &[u8], page: CodePage) {
        self.drop_half();
        if self.pending.is_empty() || self.page != page {
            self.flush();
            if let (true, Ok(text)) = (bytes.is_ascii(), core::str::from_utf8(bytes)) {
                self.text.push_str(text);
                return;
            }
            self.page = page;
        }
        self.pending.extend_from_slice(bytes);
    }

    /// A character that says what it is.
    pub fn character(&mut self, c: char) {
        self.drop_half();
        self.flush();
        self.text.push(c);
    }

    /// The one character that HTML writes with a name; every other stands for itself.
    pub fn no_break_space(&mut self) {
        self.drop_half();
        self.flush();
        self.push('\u{A0}');
    }

    /// The number of a `\u`: a character, or half of one.
    pub fn unit(&mut self, unit: u16) {
        self.flush();
        let high = self.high.take();
        match unit {
            0xD800..=0xDBFF => {
                if high.is_some() {
                    self.text.push(char::REPLACEMENT_CHARACTER);
                }
                self.high = Some(unit);
            }
            0xDC00..=0xDFFF => {
                let pair = char::decode_utf16(high.into_iter().chain([unit])).next();
                self.text.push(pair.and_then(Result::ok).unwrap_or(char::REPLACEMENT_CHARACTER));
            }
            _ => {
                if high.is_some() {
                    self.text.push(char::REPLACEMENT_CHARACTER);
                }
                self.push(char::from_u32(u32::from(unit)).unwrap_or(char::REPLACEMENT_CHARACTER));
            }
        }
    }

    pub fn finish(mut self) -> String {
        self.drop_half();
        self.flush();
        self.text
    }

    /// Something else follows the first half of a character.
    fn drop_half(&mut self) {
        if self.high.take().is_some() {
            self.text.push(char::REPLACEMENT_CHARACTER);
        }
    }

    fn flush(&mut self) {
        if self.pending.is_empty() {
            return;
        }
        for c in self.page.decode_lossy(&self.pending).chars() {
            push(&mut self.text, self.source, c);
        }
        self.pending.clear();
    }

    fn push(&mut self, c: char) {
        push(&mut self.text, self.source, c);
    }
}

fn push(out: &mut String, source: Source, c: char) {
    if c == '\u{A0}' && source == Source::Html {
        out.push_str("&nbsp;");
    } else {
        out.push(c);
    }
}
