//! From HTML to a PDF file.

use crate::fonts::SystemFonts;
use mail_layout::pdf_pages::{About, Document};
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

/// The file, and the characters that no font had. Without `fonts` those of the system are looked for.
#[pyfunction]
pub fn html_to_pdf<'py>(
    py: Python<'py>,
    html: &str,
    header: &str,
    pictures: HashMap<String, Vec<u8>>,
    fonts: Option<Vec<String>>,
    title: Option<String>,
    created: Option<String>,
) -> (Bound<'py, PyBytes>, String) {
    let pdf = py.detach(|| {
        let fonts = fonts.map_or_else(SystemFonts::find, SystemFonts::only);
        let content = Content { html, header, pictures: &Given(pictures), page_height: 0.0 };
        let about = About { title, created, producer: Some("mailslit".into()), ..About::default() };
        to_pdf(&FlowEngine, &content, Paper::A4, Document::new(fonts), &about)
    });
    (PyBytes::new(py, &pdf.file), pdf.missing.into_iter().collect())
}
