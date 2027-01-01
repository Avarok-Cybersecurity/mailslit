//! RTF, packed and plain, and the functions that read headers.
#![no_main]

use libfuzzer_sys::fuzz_target;
use mailslit::msg::{compose, header};
use mailslit::rtf::{decompress, unwrap, Wrapped};
use mailslit::Limits;

fuzz_target!(|data: &[u8]| {
    let limits = Limits::default();
    if let Ok(rtf) = decompress(data, &limits) {
        assert!(rtf.len() <= data.len() * 9);
        let _ = unwrap(&rtf, &limits);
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
