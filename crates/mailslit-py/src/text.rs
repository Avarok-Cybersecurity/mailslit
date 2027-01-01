//! Functions from text to text.

use crate::raise;
use mailslit::msg::{compose, header};
use mailslit::rtf::{self, Wrapped};
use mailslit::{CodePage, Limits};
use pyo3::prelude::*;
use pyo3::types::PyBytes;
use std::borrow::Cow;

/// Asks Python about a charset that the library does not know, and that the file names.
fn python_codec(py: Python<'_>, charset: &str, bytes: &[u8]) -> Option<String> {
    let codecs = py.import("mailslit._codecs").ok()?;
    codecs.call_method1("named_text", (PyBytes::new(py, bytes), charset)).ok()?.extract().ok()
}

fn words(py: Python<'_>, value: &str) -> String {
    header::decode_words(value, &|charset, bytes| python_codec(py, charset, bytes))
}

/// The text in a code page of Windows; None when the library does not know the code page.
#[pyfunction]
pub fn decode(data: &[u8], code_page: u32) -> Option<Cow<'_, str>> {
    CodePage::from_number(code_page).map(|page| page.decode_lossy(data))
}

/// The value of a header field, its encoded words decoded.
#[pyfunction]
pub fn header_field(py: Python<'_>, headers: &str, name: &str) -> Option<String> {
    header::field(headers, name).map(|value| words(py, &value))
}

/// Who sent a message.
#[pyfunction]
pub fn sender(
    py: Python<'_>,
    headers: Option<&str>,
    name: Option<&str>,
    address: Option<&str>,
) -> Option<String> {
    compose::sender(headers, name, address, &|value| words(py, value))
}

/// The addressees of one kind in one line.
#[pyfunction]
pub fn addressees(
    py: Python<'_>,
    headers: Option<&str>,
    name: &str,
    separator: &str,
    recipients: Vec<String>,
) -> Option<String> {
    let decode = |value: &str| words(py, value);
    compose::addressees(headers, name, separator, &decode, recipients.into_iter())
}

/// A page that shows plain text.
#[pyfunction]
pub fn html_from_text<'py>(py: Python<'py>, text: &str) -> Bound<'py, PyBytes> {
    PyBytes::new(py, compose::html_from_text(text).as_bytes())
}

/// Unpacks compressed RTF.
#[pyfunction]
pub fn rtf_unpack<'py>(py: Python<'py>, data: &[u8]) -> PyResult<Bound<'py, PyBytes>> {
    let rtf = rtf::decompress(data, &Limits::default()).map_err(|e| raise(py, e))?;
    Ok(PyBytes::new(py, &rtf))
}

/// The HTML or text that RTF wraps, as `(is_html, utf8)`; None for ordinary RTF.
#[pyfunction]
pub fn rtf_unwrap<'py>(
    py: Python<'py>,
    rtf: &[u8],
) -> PyResult<Option<(bool, Bound<'py, PyBytes>)>> {
    let found = py.detach(|| rtf::unwrap(rtf, &Limits::default())).map_err(|e| raise(py, e))?;
    Ok(found.map(|wrapped| match wrapped {
        Wrapped::Html(html) => (true, PyBytes::new(py, html.as_bytes())),
        Wrapped::Text(text) => (false, PyBytes::new(py, text.as_bytes())),
    }))
}
