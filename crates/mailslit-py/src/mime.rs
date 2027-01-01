//! The parts of a mail as Python objects.

use crate::raise;
use mailslit::mime::{parts, FileName};
use pyo3::prelude::*;
use pyo3::types::PyBytes;

/// The name of a file: text, or bytes and their character set.
#[derive(IntoPyObject)]
pub enum Name<'py> {
    Text(String),
    Bytes((Bound<'py, PyBytes>, Option<String>)),
}

/// Type, disposition, character set, file name, content, and where the part is in the mail. The
/// content is None when it has an encoding that is not read here, or when it is a mail itself.
type Row<'py> = (
    String,
    Option<String>,
    Option<String>,
    Option<Name<'py>>,
    Option<Bound<'py, PyBytes>>,
    (usize, usize),
);

/// Older encodings, which are not read here.
const UUENCODE: [&str; 4] = ["x-uuencode", "uuencode", "uue", "x-uue"];

/// Every part of a mail that has no parts itself, those of the outer levels first.
#[pyfunction]
pub fn mime_parts<'py>(py: Python<'py>, mail: &[u8]) -> PyResult<Vec<Row<'py>>> {
    let found = parts(mail).map_err(|e| raise(py, e))?;
    Ok(found
        .iter()
        .map(|part| {
            let kind = part.content_type();
            let known = !UUENCODE.contains(&part.transfer_encoding().as_str());
            let content =
                (known && !kind.starts_with("message/")).then(|| PyBytes::new(py, &part.content()));
            let name = part.file_name().map(|name| match name {
                FileName::Text(text) => Name::Text(text),
                FileName::Bytes(bytes, charset) => Name::Bytes((PyBytes::new(py, &bytes), charset)),
            });
            let place = (part.start(), part.start() + part.raw().len());
            (kind, part.disposition(), part.charset(), name, content, place)
        })
        .collect())
}
