//! The outer form of a PDF file (ISO 32000-1, 7.5): numbered objects and the table of their places.

use crate::flate::zlib;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

/// The number of an object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Ref(pub u32);

impl core::fmt::Display for Ref {
    fn fmt(&self, out: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(out, "{} 0 R", self.0)
    }
}

pub(crate) struct Objects {
    out: Vec<u8>,
    places: Vec<usize>,
}

impl Objects {
    pub fn new() -> Self {
        // Four bytes above 127 tell programs that the file is not text.
        Objects { out: b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n".to_vec(), places: Vec::new() }
    }

    /// The number that the next object gets.
    pub fn next(&self) -> u32 {
        self.places.len() as u32 + 1
    }

    /// A number for an object that is written later.
    pub fn reserve(&mut self) -> Ref {
        self.places.push(0);
        Ref(self.places.len() as u32)
    }

    pub fn write(&mut self, at: Ref, body: &str) {
        self.begin(at);
        self.out.extend_from_slice(body.as_bytes());
        self.out.extend_from_slice(b"\nendobj\n");
    }

    pub fn add(&mut self, body: &str) -> Ref {
        let at = self.reserve();
        self.write(at, body);
        at
    }

    /// A stream that is packed here.
    pub fn stream(&mut self, entries: &str, data: &[u8]) -> Ref {
        let mut all = String::from("/Filter/FlateDecode");
        all.push_str(entries);
        self.packed_stream(&all, &zlib(data))
    }

    /// A stream whose entries already say how it is packed.
    pub fn packed_stream(&mut self, entries: &str, data: &[u8]) -> Ref {
        let at = self.reserve();
        self.begin(at);
        let mut head = String::new();
        let _ = writeln!(head, "<<{entries}/Length {}>>stream", data.len());
        self.out.extend_from_slice(head.as_bytes());
        self.out.extend_from_slice(data);
        self.out.extend_from_slice(b"\nendstream\nendobj\n");
        at
    }

    fn begin(&mut self, at: Ref) {
        self.places[at.0 as usize - 1] = self.out.len();
        let mut head = String::new();
        let _ = writeln!(head, "{} 0 obj", at.0);
        self.out.extend_from_slice(head.as_bytes());
    }

    pub fn finish(mut self, catalog: Ref, info: Ref) -> Vec<u8> {
        let (start, id) = (self.out.len(), mark(&self.out));
        debug_assert!(!self.places.contains(&0), "a reserved object was not written");
        let mut end = String::new();
        let _ = write!(end, "xref\n0 {}\n0000000000 65535 f \n", self.places.len() + 1);
        for place in &self.places {
            let _ = writeln!(end, "{place:010} 00000 n ");
        }
        let count = self.places.len() + 1;
        let _ = write!(
            end,
            "trailer\n<</Size {count}/Root {catalog}/Info {info}/ID[<{id:032x}><{id:032x}>]>>\nstartxref\n{start}\n%%EOF\n"
        );
        self.out.extend_from_slice(end.as_bytes());
        self.out
    }
}

/// The mark of a file, made from nothing but its content (FNV-1a of 128 bits).
fn mark(data: &[u8]) -> u128 {
    let start = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
    data.iter().fold(start, |mark: u128, &byte| {
        (mark ^ u128::from(byte)).wrapping_mul(0x0000_0000_0100_0000_0000_0000_0000_013b)
    })
}

/// A text as UTF-16, or as it is if it is plain.
pub(crate) fn text(value: &str) -> String {
    let mut out = String::new();
    if value.bytes().all(|byte| (32..127).contains(&byte)) {
        out.push('(');
        for c in value.chars() {
            if matches!(c, '(' | ')' | '\\') {
                out.push('\\');
            }
            out.push(c);
        }
        out.push(')');
        return out;
    }
    out.push_str("<FEFF");
    for unit in value.encode_utf16() {
        let _ = write!(out, "{unit:04X}");
    }
    out.push('>');
    out
}

/// A number with at most three digits behind the point.
pub(crate) fn number(out: &mut Vec<u8>, value: f32) {
    let value = f64::from(value) * 1000.0;
    let rounded = (if value < 0.0 { value - 0.5 } else { value + 0.5 }) as i64;
    if rounded < 0 {
        out.push(b'-');
    }
    let (whole, mut part) = (rounded.unsigned_abs() / 1000, rounded.unsigned_abs() % 1000);
    let mut digits = [0u8; 20];
    let (mut at, mut rest) = (digits.len(), whole);
    loop {
        at -= 1;
        digits[at] = b'0' + (rest % 10) as u8;
        rest /= 10;
        if rest == 0 {
            break;
        }
    }
    out.extend_from_slice(&digits[at..]);
    if part > 0 {
        out.push(b'.');
        let mut unit = 100;
        while part > 0 {
            out.push(b'0' + (part / unit) as u8);
            part %= unit;
            unit /= 10;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_short() {
        for (value, expected) in [
            (0.0, "0"),
            (1.5, "1.5"),
            (-0.25, "-0.25"),
            (100.0, "100"),
            (0.0004, "0"),
            (-3.007, "-3.007"),
        ] {
            let mut out = Vec::new();
            number(&mut out, value);
            assert_eq!(out, expected.as_bytes());
        }
    }

    #[test]
    fn texts_are_closed() {
        assert_eq!(text("a (b) \\"), "(a \\(b\\) \\\\)");
        assert_eq!(text("\u{e9}\u{1f600}"), "<FEFF00E9D83DDE00>");
    }
}
