//! Gets back the HTML or the plain text that RTF was made from ([MS-OXRTFEX] 2.2).

use super::fonts::{page, Fonts};
use super::lexer::{Lexer, Token};
use super::output::Output;
use crate::{Error, Limits, Result};
use alloc::string::String;
use alloc::vec::Vec;

/// What an RTF body was made from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wrapped {
    /// HTML. Line breaks are single line feeds.
    Html(String),
    /// Plain text. Line breaks are single line feeds.
    Text(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Source {
    Html,
    Text,
}

/// How many control words may come before the one that tells the source (2.2.3.1).
const HEADER_WORDS: usize = 10;

/// What the groups around the present place have set.
#[derive(Debug, Clone, Copy)]
struct Group {
    /// Nothing in here is part of the result.
    skipped: bool,
    /// Between `\htmlrtf` and `\htmlrtf0`: RTF that was not in the HTML.
    rtf_only: bool,
    /// In an `\*\htmltag` group, whose text is in the default code page.
    tag: bool,
    in_font_table: bool,
    font: i32,
    /// How many characters follow a `\u` for readers that do not know it.
    fallback: u16,
}

/// Gets back the HTML or text that `rtf` wraps. `None` when it is ordinary RTF.
///
/// # Errors
/// When the bytes are no RTF, or when groups are nested deeper than `limits.rtf_depth`.
pub fn unwrap(rtf: &[u8], limits: &Limits) -> Result<Option<Wrapped>> {
    let rtf = rtf.trim_ascii_start();
    if !rtf.starts_with(b"{\\rtf") {
        return Err(Error::BadRtf("it does not start with {\\rtf"));
    }
    let Some(source) = source_of(rtf) else { return Ok(None) };
    let text = Reader::new(rtf.len(), source).read(rtf, limits)?;
    Ok(Some(match source {
        Source::Html => Wrapped::Html(text),
        Source::Text => Wrapped::Text(text),
    }))
}

fn source_of(rtf: &[u8]) -> Option<Source> {
    let words = Lexer::new(rtf).filter(|t| *t != Token::Open).take(HEADER_WORDS);
    for token in words {
        match token {
            Token::Word(b"fromhtml", Some(1)) => return Some(Source::Html),
            Token::Word(b"fromtext", None) => return Some(Source::Text),
            Token::Word(..) => {}
            _ => return None,
        }
    }
    None
}

struct Reader {
    out: Output,
    fonts: Fonts,
    groups: Vec<Group>,
    now: Group,
    /// Characters still to be passed over after a `\u`.
    passing: u16,
    /// The last token was `\*`.
    optional: bool,
}

impl Reader {
    fn new(size: usize, source: Source) -> Self {
        let now = Group {
            skipped: false,
            rtf_only: false,
            tag: false,
            in_font_table: false,
            font: 0,
            fallback: 1,
        };
        let (out, fonts) = (Output::new(size, source), Fonts::new());
        Self { out, fonts, groups: Vec::new(), now, passing: 0, optional: false }
    }

    fn read(mut self, rtf: &[u8], limits: &Limits) -> Result<String> {
        for token in Lexer::new(rtf) {
            match token {
                Token::Open => {
                    if self.groups.len() >= limits.rtf_depth {
                        return Err(Error::LimitExceeded("groups inside groups in RTF"));
                    }
                    self.groups.push(self.now);
                    (self.passing, self.optional) = (0, false);
                }
                Token::Close => {
                    self.passing = 0;
                    let Some(outer) = self.groups.pop() else { break };
                    self.now = outer;
                    // What follows the document is not part of it.
                    if self.groups.is_empty() {
                        break;
                    }
                }
                Token::Symbol(b'*') => self.optional = true,
                Token::Word(word, number) => self.word(word, number),
                Token::Symbol(symbol) => self.symbol(symbol),
                Token::Hex(byte) => self.text(&[byte]),
                Token::Text(text) => self.text(text),
            }
        }
        Ok(self.out.finish())
    }

    fn visible(&self) -> bool {
        !self.now.skipped && !self.now.rtf_only
    }

    fn text(&mut self, text: &[u8]) {
        let pass = text.len().min(usize::from(self.passing));
        self.passing -= pass as u16;
        if self.visible() && pass < text.len() {
            let page =
                if self.now.tag { self.fonts.default_page } else { self.fonts.page(self.now.font) };
            self.out.bytes(&text[pass..], page);
        }
    }

    fn symbol(&mut self, symbol: u8) {
        if self.passing > 0 {
            self.passing -= 1;
        } else if self.visible() {
            match symbol {
                b'\\' | b'{' | b'}' => self.out.character(char::from(symbol)),
                // A backslash before the end of a line is a \par.
                b'\r' | b'\n' => self.out.character('\n'),
                b'~' => self.out.no_break_space(),
                b'_' | b'-' => self.out.character('\u{AD}'),
                // A formula and an index entry; neither has anything to show.
                b'|' | b':' => {}
                // No such symbol exists: whoever wrote it forgot to escape the backslash.
                _ => {
                    self.out.character('\\');
                    self.out.character(char::from(symbol));
                }
            }
        }
    }

    fn word(&mut self, word: &[u8], number: Option<i32>) {
        let optional = core::mem::take(&mut self.optional);
        if self.now.in_font_table {
            return self.fonts.describe(word, number);
        }
        if optional {
            self.now.tag = word == b"htmltag";
            self.now.skipped |= !self.now.tag;
            return;
        }
        match word {
            b"htmlrtf" => self.now.rtf_only = number != Some(0),
            b"f" => self.now.font = number.unwrap_or(self.fonts.default_font),
            b"plain" => self.now.font = self.fonts.default_font,
            b"uc" => self.now.fallback = number.and_then(|n| u16::try_from(n).ok()).unwrap_or(1),
            b"deff" => {
                self.fonts.default_font = number.unwrap_or(0);
                self.now.font = self.fonts.default_font;
            }
            b"ansicpg" => {
                self.fonts.default_page =
                    number.and_then(page).unwrap_or(crate::CodePage::WINDOWS_1252);
            }
            b"fonttbl" => (self.now.in_font_table, self.now.skipped) = (true, true),
            _ if is_invisible(word) => self.now.skipped = true,
            // Never the fallback of the \u before it: then a character would be lost.
            b"u" if self.visible() => self.visible_word(word, number),
            _ if self.passing > 0 => self.passing -= 1,
            _ if self.visible() => self.visible_word(word, number),
            _ => {}
        }
    }

    fn visible_word(&mut self, word: &[u8], number: Option<i32>) {
        match (word, number) {
            (b"u", Some(number)) => {
                self.out.unit(number as u16);
                self.passing = self.now.fallback;
            }
            (_, Some(_)) => {}
            (b"par" | b"line", _) => self.out.character('\n'),
            (b"tab", _) => self.out.character('\t'),
            (b"lquote", _) => self.out.character('\u{2018}'),
            (b"rquote", _) => self.out.character('\u{2019}'),
            (b"ldblquote", _) => self.out.character('\u{201C}'),
            (b"rdblquote", _) => self.out.character('\u{201D}'),
            (b"bullet", _) => self.out.character('\u{2022}'),
            (b"endash", _) => self.out.character('\u{2013}'),
            (b"emdash", _) => self.out.character('\u{2014}'),
            _ => {}
        }
    }
}

/// Destinations whose content never shows, and that are not marked with `\*`.
fn is_invisible(word: &[u8]) -> bool {
    matches!(
        word,
        b"colortbl"
            | b"stylesheet"
            | b"info"
            | b"pict"
            | b"header"
            | b"headerl"
            | b"headerr"
            | b"headerf"
            | b"footer"
            | b"footerl"
            | b"footerr"
            | b"footerf"
            | b"filetbl"
    )
}
