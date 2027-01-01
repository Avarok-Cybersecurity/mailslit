//! The font table: which code page the text in a font uses ([MSFT-RTF], "Font table").

use crate::CodePage;
use alloc::collections::BTreeMap;

/// The code pages that matter in one document.
#[derive(Debug)]
pub(super) struct Fonts {
    /// What `\ansicpg` says; Western European without it.
    pub default_page: CodePage,
    /// The font that applies until another is chosen.
    pub default_font: i32,
    pages: BTreeMap<i32, CodePage>,
    /// The font that is being described.
    current: i32,
    /// The font that was described last. An earlier one is never changed again.
    last: Option<i32>,
}

impl Fonts {
    pub fn new() -> Self {
        let default_page = CodePage::WINDOWS_1252;
        Self { default_page, default_font: 0, pages: BTreeMap::new(), current: 0, last: None }
    }

    /// Takes in a control word of the font table.
    pub fn describe(&mut self, word: &[u8], number: Option<i32>) {
        let Some(number) = number else { return };
        let number = match word {
            b"f" => {
                self.current = number;
                return;
            }
            b"fcharset" => charset(number),
            b"cpg" => Some(number),
            _ => return,
        };
        let Some(page) = number.and_then(page) else { return };
        if self.last == Some(self.current) || !self.pages.contains_key(&self.current) {
            self.pages.insert(self.current, page);
            self.last = Some(self.current);
        }
    }

    /// The code page of a font. One that the table does not describe uses the default.
    pub fn page(&self, font: i32) -> CodePage {
        self.pages.get(&font).copied().unwrap_or(self.default_page)
    }
}

/// The code page of a character set. None for "default", and for the symbol fonts.
fn charset(number: i32) -> Option<i32> {
    Some(match number {
        0 | 2 => 1252,
        77 => 10000,
        128 => 932,
        129 => 949,
        134 => 936,
        136 => 950,
        161 => 1253,
        162 => 1254,
        163 => 1258,
        177 => 1255,
        178 => 1256,
        186 => 1257,
        204 => 1251,
        222 => 874,
        238 => 1250,
        254 => 437,
        255 => 850,
        _ => return None,
    })
}

/// A code page that RTF can use: one whose low half is ASCII.
pub(super) fn page(number: i32) -> Option<CodePage> {
    CodePage::from_number(u32::try_from(number).ok()?).filter(|page| *page != CodePage::UTF_16)
}
