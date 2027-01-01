//! Whole files: everything that can be read from them is read.
#![no_main]

#[path = "../../crates/mailslit/tests/common/mod.rs"]
mod common;

use libfuzzer_sys::fuzz_target;
use mailslit::Limits;

fuzz_target!(|data: &[u8]| {
    if let Ok(total) = common::read_file(data, &Limits::default()) {
        assert!(total <= data.len() * 400, "{total} bytes out of {}", data.len());
    }
});
