//! RTF, packed and plain, and the functions that read headers.
#![no_main]

use libfuzzer_sys::fuzz_target;
use mailslit::msg::{compose, header};
use mailslit::rtf::{decompress, unwrap, Wrapped};
use mailslit::Limits;

/// A packed file with the right checksum: a change to a file almost never has it, and would be refused
/// before it is unpacked.
fn packed(data: &[u8]) -> Vec<u8> {
    let contents =
        if data.get(8..12) == Some(b"LZFu") { data.get(16..).unwrap_or_default() } else { data };
    let checksum = contents.iter().fold(0_u32, |sum, &byte| {
        (0..8).fold(sum ^ u32::from(byte), |sum, _| sum >> 1 ^ 0xEDB8_8320 * (sum & 1))
    });
    let size = contents.len() as u32;
    let header = [size + 12, size, u32::from_le_bytes(*b"LZFu"), checksum];
    let mut file: Vec<u8> = header.iter().flat_map(|number| number.to_le_bytes()).collect();
    file.extend_from_slice(contents);
    file
}

fuzz_target!(|data: &[u8]| {
    let limits = Limits::default();
    for file in [data, &packed(data)] {
        if let Ok(rtf) = decompress(file, &limits) {
            assert!(rtf.len() <= file.len() * 9);
            let _ = unwrap(&rtf, &limits);
        }
    }
    if let Ok(Some(Wrapped::Html(text) | Wrapped::Text(text))) = unwrap(data, &limits) {
        // The longest answer to one byte: a byte that stands for a no-break space.
        assert!(text.len() <= data.len() * 6);
    }
    let text = String::from_utf8_lossy(data);
    let decode = |value: &str| header::decode_words(value, &|_, _| None);
    let _ = header::field(&text, "From").map(|value| decode(&value));
    let _ = compose::sender(Some(&text), None, None, &decode);
    let _ = compose::addressees(Some(&text), "To", ";", &decode, core::iter::empty());
    assert!(compose::html_from_text(&text).len() <= text.len() * 8 + 64);
});
