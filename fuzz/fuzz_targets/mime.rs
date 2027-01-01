//! Mails in parts, as signed messages hold them.
#![no_main]

use libfuzzer_sys::fuzz_target;
use mailslit::mime::parts;

fuzz_target!(|data: &[u8]| {
    let Ok(found) = parts(data) else { return };
    // Parts do not overlap, so together they are no longer than the mail.
    let sum: usize = found.iter().map(|part| part.raw().len()).sum();
    assert!(sum <= data.len());
    for part in found {
        assert_eq!(&data[part.start()..part.start() + part.raw().len()], part.raw());
        assert!(part.content().len() <= part.raw().len());
        let _ = (part.content_type(), part.charset(), part.file_name(), part.disposition());
    }
});
