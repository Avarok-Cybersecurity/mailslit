//! Compound files from Python objects.

use crate::raise;
use mailslit::cfb::{write, NewEntry};
use pyo3::prelude::*;
use pyo3::pybacked::{PyBackedBytes, PyBackedStr};
use pyo3::types::PyBytes;

/// Name, number of the storage in the list, bytes (None for a storage), class, state bits, and the
/// times when it was made and changed.
type Row = (PyBackedStr, usize, Option<PyBackedBytes>, [u8; 16], u32, u64, u64);

/// The bytes of a compound file with these entries. The first is the root.
#[pyfunction]
pub fn write_compound<'py>(py: Python<'py>, rows: Vec<Row>) -> PyResult<Bound<'py, PyBytes>> {
    let entries: Vec<NewEntry<'_>> = rows
        .iter()
        .map(|(name, parent, data, class_id, state_bits, created, modified)| NewEntry {
            name,
            parent: *parent,
            data: data.as_deref(),
            class_id: *class_id,
            state_bits: *state_bits,
            created: *created,
            modified: *modified,
        })
        .collect();
    write(&entries).map(|file| PyBytes::new(py, &file)).map_err(|e| raise(py, e))
}
