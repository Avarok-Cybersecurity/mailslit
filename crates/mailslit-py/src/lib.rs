//! The extension module behind the Python package `mailslit`: the reader of the crate `mailslit`,
//! with Python objects at its edges. What the package makes of them is written in Python.
#![forbid(unsafe_code)]

mod file;
mod fonts;
mod mime;
mod pdf;
mod text;
mod write;

use mailslit::Error;
use pyo3::prelude::*;

/// Every error of the reader becomes one of the exceptions in `mailslit.exceptions`.
fn raise(py: Python<'_>, error: Error) -> PyErr {
    let name = match error {
        Error::BadCompressedRtf(_) | Error::BadRtf(_) => "DeencapMalformedData",
        Error::LimitExceeded(_) => "LimitExceededError",
        Error::UnknownCodePage(_) => "UnknownCodepageError",
        _ => "InvalidFileFormatError",
    };
    let class = py.import("mailslit.exceptions").and_then(|module| module.getattr(name));
    match class.and_then(|class| class.call1((error.to_string(),))) {
        Ok(exception) => PyErr::from_value(exception),
        Err(error) => error,
    }
}

/// The reader of `.msg` files.
#[pymodule(gil_used = false)]
mod _mailslit {
    #[pymodule_export]
    use super::file::{File, Properties};
    #[pymodule_export]
    use super::mime::mime_parts;
    #[pymodule_export]
    use super::pdf::{html_to_pdf, picture_allowance};
    #[pymodule_export]
    use super::text::{
        addressees, decode, header_field, html_from_text, rtf_unpack, rtf_unwrap, sender,
    };
    #[pymodule_export]
    use super::write::write_compound;
}
