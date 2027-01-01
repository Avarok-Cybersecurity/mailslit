#![no_main]
//! HTML of strangers, set on pages.

use libfuzzer_sys::fuzz_target;
use mail_layout::pdf_pages::{About, Document};
use mail_layout::{to_pdf, Content, FlowEngine, Paper};

fuzz_target!(|data: &[u8]| {
    let html = String::from_utf8_lossy(data);
    let content =
        Content { html: &html, header: "<p>From: x</p>", pictures: &(), page_height: 0.0 };
    let pdf = to_pdf(&FlowEngine, &content, Paper::A4, Document::new(()), &About::default());
    assert!(pdf.file.ends_with(b"%%EOF\n"));
});
