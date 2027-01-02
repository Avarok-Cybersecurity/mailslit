//! From HTML to a PDF file.

use crate::fonts::SystemFonts;
use mail_layout::pdf_pages::{About, Allowance, Document};
use mail_layout::{to_pdf, Content, FlowEngine, Paper, Pictures};
use pyo3::prelude::*;
use pyo3::types::PyBytes;
use std::collections::HashMap;

struct Given(HashMap<String, Vec<u8>>);

impl Pictures for Given {
    fn find(&self, address: &str) -> Option<Vec<u8>> {
        self.0.get(address).cloned()
    }
}

/// What the pictures of one mail, with all mails in it, may unpack.
#[pyfunction]
pub fn picture_allowance() -> (u64, u64) {
    let Allowance { pixels, beyond } = Allowance::for_a_mail();
    (pixels, beyond)
}

/// The file, the characters that no font had, the number of pictures that were too large, and what is left of the
/// allowance. Without `fonts` those of the system are looked for.
#[allow(clippy::too_many_arguments)]
#[pyfunction]
pub fn html_to_pdf<'py>(
    py: Python<'py>,
    html: &str,
    header: &str,
    pictures: HashMap<String, Vec<u8>>,
    fonts: Option<Vec<String>>,
    title: Option<String>,
    created: Option<String>,
    allowance: (u64, u64),
) -> (Bound<'py, PyBytes>, String, usize, (u64, u64)) {
    let pdf = py.detach(|| {
        let fonts = fonts.map_or_else(SystemFonts::find, SystemFonts::only);
        let content = Content { html, header, pictures: &Given(pictures), page_height: 0.0 };
        let about = About { title, created, producer: Some("mailslit".into()), ..About::default() };
        let allowance = Allowance { pixels: allowance.0, beyond: allowance.1 };
        to_pdf(&FlowEngine, &content, Paper::A4, Document::new(fonts, allowance), &about)
    });
    let left = (pdf.allowance.pixels, pdf.allowance.beyond);
    (PyBytes::new(py, &pdf.file), pdf.missing.into_iter().collect(), pdf.too_large, left)
}
