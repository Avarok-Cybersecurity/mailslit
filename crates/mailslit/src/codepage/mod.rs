//! Windows code pages: what the bytes of a string mean that is not stored as Unicode.

use alloc::borrow::Cow;
use alloc::string::String;
use core::ops::Range;

mod names;

/// The code pages of `data/single.bin`, in its order: 128 characters each, for the bytes from 0x80 on.
const SINGLE: [u16; 38] = [
    437, 737, 775, 850, 852, 855, 857, 860, 861, 862, 863, 865, 866, 869, 874, 1250, 1251, 1252,
    1253, 1254, 1255, 1256, 1257, 1258, 10000, 20866, 21866, 28591, 28592, 28593, 28594, 28595,
    28596, 28597, 28598, 28599, 28603, 28605,
];
static SINGLE_TABLE: &[u8] = include_bytes!("../../data/single.bin");
const HIGH_HALF: usize = 256;
/// The bytes that can come first and second in a pair.
const LEADS: Range<u8> = 0x81..0xFF;
const TRAILS: Range<u8> = 0x40..0xFF;

/// How to read bytes as text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodePage(Kind);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Ascii,
    Utf8,
    Utf16 {
        big_endian: bool,
    },
    /// The code page with this index in `SINGLE`.
    Single(u8),
    /// A code page whose characters take one byte or two.
    Double(u16),
}

impl CodePage {
    /// Western European, which everything falls back to.
    pub const WINDOWS_1252: Self = Self(Kind::Single(17));
    /// UTF-8.
    pub const UTF_8: Self = Self(Kind::Utf8);
    /// UTF-16, little-endian, as Windows writes it.
    pub const UTF_16: Self = Self(Kind::Utf16 { big_endian: false });

    /// The code page with this number of Windows, if this library knows it.
    ///
    /// Not known are 7-bit and stateful encodings (UTF-7, ISO-2022), EUC and GB 18030. With
    /// the feature `cjk` turned off, 932, 936, 949 and 950 are not known either.
    pub fn from_number(number: u32) -> Option<Self> {
        Some(match number {
            1200 => Self::UTF_16,
            1201 => Self(Kind::Utf16 { big_endian: true }),
            20127 => Self(Kind::Ascii),
            65001 => Self::UTF_8,
            932 if cfg!(feature = "cjk") => Self(Kind::Double(932)),
            936 if cfg!(feature = "cjk") => Self(Kind::Double(936)),
            949 if cfg!(feature = "cjk") => Self(Kind::Double(949)),
            950 if cfg!(feature = "cjk") => Self(Kind::Double(950)),
            _ => {
                let index = SINGLE.iter().position(|&page| u32::from(page) == number)?;
                Self(Kind::Single(index as u8))
            }
        })
    }

    /// Whether a byte below 0x80 always means that ASCII character.
    pub(crate) fn is_ascii_compatible(self) -> bool {
        !matches!(self.0, Kind::Utf16 { .. })
    }

    /// The text, or `None` when some bytes mean nothing in this code page.
    pub fn decode(self, bytes: &[u8]) -> Option<Cow<'_, str>> {
        let mut clean = true;
        let text = self.decode_with(bytes, &mut |_| clean = false);
        clean.then_some(text)
    }

    /// The text, with U+FFFD for what means nothing.
    pub fn decode_lossy(self, bytes: &[u8]) -> Cow<'_, str> {
        self.decode_with(bytes, &mut |out| out.push(char::REPLACEMENT_CHARACTER))
    }

    fn decode_with<'a>(self, bytes: &'a [u8], bad: &mut dyn FnMut(&mut String)) -> Cow<'a, str> {
        if self.is_ascii_compatible() {
            if let (true, Ok(text)) = (bytes.is_ascii(), core::str::from_utf8(bytes)) {
                return Cow::Borrowed(text);
            }
        }
        let mut out = String::with_capacity(bytes.len() + bytes.len() / 4);
        match self.0 {
            Kind::Ascii => bytes.iter().for_each(|&b| push_or(&mut out, ascii(b), bad)),
            Kind::Utf8 => return utf8(bytes, bad),
            Kind::Utf16 { big_endian } => utf16(bytes, big_endian, &mut out, bad),
            Kind::Single(index) => {
                let table = &SINGLE_TABLE[usize::from(index) * HIGH_HALF..][..HIGH_HALF];
                bytes
                    .iter()
                    .for_each(|&b| push_or(&mut out, ascii(b).or_else(|| high(table, b)), bad));
            }
            Kind::Double(number) => double(bytes, pairs(number), &mut out, bad),
        }
        Cow::Owned(out)
    }
}

/// The characters for 0x80..=0xFF, then a grid of pairs.
#[cfg(feature = "cjk")]
fn pairs(number: u16) -> &'static [u8] {
    match number {
        932 => include_bytes!("../../data/cp932.bin"),
        936 => include_bytes!("../../data/cp936.bin"),
        949 => include_bytes!("../../data/cp949.bin"),
        _ => include_bytes!("../../data/cp950.bin"),
    }
}

#[cfg(not(feature = "cjk"))]
fn pairs(_: u16) -> &'static [u8] {
    &[]
}

fn push_or(out: &mut String, c: Option<char>, bad: &mut dyn FnMut(&mut String)) {
    match c {
        Some(c) => out.push(c),
        None => bad(out),
    }
}

fn ascii(b: u8) -> Option<char> {
    b.is_ascii().then_some(char::from(b))
}

/// The character number `index` of a table; zero marks a hole.
fn lookup(table: &[u8], index: usize) -> Option<char> {
    let unit = crate::bytes::u16_at(table, index * 2)?;
    char::from_u32(u32::from(unit)).filter(|&c| c != '\0')
}

fn high(table: &[u8], b: u8) -> Option<char> {
    lookup(table, usize::from(b.checked_sub(0x80)?))
}

fn double(bytes: &[u8], table: &[u8], out: &mut String, bad: &mut dyn FnMut(&mut String)) {
    let mut at = 0;
    while let Some(&b) = bytes.get(at) {
        at += 1;
        if let Some(c) = ascii(b).or_else(|| high(table, b)) {
            out.push(c);
            continue;
        }
        let pair =
            bytes.get(at).filter(|t| LEADS.contains(&b) && TRAILS.contains(t)).and_then(|&t| {
                let row = usize::from(b - LEADS.start) * TRAILS.len();
                lookup(table, 128 + row + usize::from(t - TRAILS.start))
            });
        // After a byte that means nothing, reading goes on with the next one.
        at += usize::from(pair.is_some());
        push_or(out, pair, bad);
    }
}

fn utf8<'a>(bytes: &'a [u8], bad: &mut dyn FnMut(&mut String)) -> Cow<'a, str> {
    if let Ok(text) = core::str::from_utf8(bytes) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(bytes.len() + 8);
    for chunk in bytes.utf8_chunks() {
        out.push_str(chunk.valid());
        if !chunk.invalid().is_empty() {
            bad(&mut out);
        }
    }
    Cow::Owned(out)
}

fn utf16(bytes: &[u8], big_endian: bool, out: &mut String, bad: &mut dyn FnMut(&mut String)) {
    let pairs = bytes.chunks_exact(2);
    let odd = !pairs.remainder().is_empty();
    let units = pairs.map(|p| {
        let p = [p[0], p[1]];
        if big_endian {
            u16::from_be_bytes(p)
        } else {
            u16::from_le_bytes(p)
        }
    });
    for c in char::decode_utf16(units) {
        push_or(out, c.ok(), bad);
    }
    if odd {
        bad(out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(number: u32, bytes: &[u8]) -> Option<String> {
        CodePage::from_number(number).unwrap().decode(bytes).map(Cow::into_owned)
    }

    #[test]
    fn one_word_in_several_code_pages() {
        assert_eq!(CodePage::from_number(1252), Some(CodePage::WINDOWS_1252));
        assert_eq!(text(1252, b"\x80 caf\xe9").unwrap(), "€ café");
        assert_eq!(text(1251, b"\xcf\xf0\xe8\xe2\xe5\xf2").unwrap(), "Привет");
        assert_eq!(text(866, b"\x8f\xe0\xa8\xa2\xa5\xe2").unwrap(), "Привет");
        assert_eq!(text(28605, b"\xa4").unwrap(), "€");
        assert_eq!(text(65001, "Привет".as_bytes()).unwrap(), "Привет");
        assert_eq!(text(1200, b"\x1f\x04\x40\x04").unwrap(), "Пр");
        assert_eq!(text(1201, b"\x04\x1f\x04\x40").unwrap(), "Пр");
    }

    #[test]
    #[cfg(feature = "cjk")]
    fn pairs_of_bytes() {
        assert_eq!(text(932, b"\x93\xfa\x96\x7b \xb1").unwrap(), "日本 ｱ");
        assert_eq!(text(936, b"\xd6\xd0\xce\xc4").unwrap(), "中文");
        assert_eq!(text(949, b"\xc7\xd1\xb1\xdb").unwrap(), "한글");
        assert_eq!(text(950, b"\xa4\xa4\xa4\xe5").unwrap(), "中文");
    }

    #[test]
    fn what_means_nothing_is_told() {
        assert_eq!(text(1252, b"a\x81"), None);
        assert_eq!(text(20127, b"\xff"), None);
        assert_eq!(text(1200, b"a\0b"), None);
        assert_eq!(text(1200, b"\x00\xd8"), None);
        assert_eq!(CodePage::UTF_8.decode_lossy(b"a\xffb"), "a\u{FFFD}b");
        assert_eq!(CodePage::from_number(1252).unwrap().decode_lossy(b"a\x81"), "a\u{FFFD}");
        assert_eq!(CodePage::from_number(65000), None);
    }
}
