#![no_main]
//! HTML of strangers, set on pages, with the pictures that are written into it.

use libfuzzer_sys::fuzz_target;
use mail_layout::pdf_pages::{About, Allowance, Document};
use mail_layout::{to_pdf, Content, FlowEngine, Paper};

fuzz_target!(|data: &[u8]| {
    let html = String::from_utf8_lossy(data);
    let content =
        Content { html: &html, header: "<p>From: x</p>", pictures: &(), page_height: 0.0 };
    let allowance = Allowance { pixels: 1 << 20, beyond: 1 << 18 };
    let document = Document::new((), allowance);
    let pdf = to_pdf(&FlowEngine, &content, Paper::A4, document, &About::default());
    assert!(pdf.allowance.pixels <= allowance.pixels && pdf.allowance.beyond <= allowance.beyond);
    assert!(pdf.file.ends_with(b"%%EOF\n"));
});
