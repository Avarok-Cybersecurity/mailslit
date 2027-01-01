//! The container and the property streams in it.

use crate::raise;
use mailslit::cfb::{Container, EntryId, EntryKind};
use mailslit::msg::{self, NamedProperties, Owner, PropertyNameKind, StringEncoding, Value};
use mailslit::{CodePage, Limits};
use pyo3::prelude::*;
use pyo3::pybacked::PyBackedBytes;
use pyo3::types::{PyBytes, PyList};

/// An open compound file. Storages and streams go by their number in the directory; 0 is the root.
#[pyclass(frozen, module = "mailslit._mailslit")]
pub struct File(Container<PyBackedBytes>);

/// The properties of one storage.
#[pyclass(frozen, module = "mailslit._mailslit")]
pub struct Properties {
    inner: msg::Properties,
    /// Whether texts are UTF-16, and else in which code page.
    encoding: StringEncoding,
}

/// Number, type, flags, value (None unless it has a fixed length), and the eight bytes of it.
type Row<'py> = (u16, u16, u32, Option<Bound<'py, PyAny>>, Bound<'py, PyBytes>);

impl File {
    fn id(&self, number: u32) -> PyResult<EntryId> {
        let id = self.0.entry_id(number);
        id.ok_or_else(|| pyo3::exceptions::PyIndexError::new_err("no such entry"))
    }
}

#[pymethods]
impl File {
    #[new]
    fn new(py: Python<'_>, data: PyBackedBytes) -> PyResult<Self> {
        Container::open(data, &Limits::default()).map(Self).map_err(|e| raise(py, e))
    }

    /// The number of the child with this name.
    fn find(&self, storage: u32, name: &str) -> PyResult<Option<u32>> {
        Ok(self.0.find(self.id(storage)?, name).map(EntryId::number))
    }

    /// Whether the entry is a storage.
    fn is_storage(&self, entry: u32) -> PyResult<bool> {
        Ok(matches!(self.0.entry(self.id(entry)?).kind, EntryKind::Storage | EntryKind::Root))
    }

    /// Name and number of everything that lies directly in a storage.
    fn children(&self, storage: u32) -> PyResult<Vec<(&str, u32)>> {
        let children = &self.0.entry(self.id(storage)?).children;
        Ok(children.iter().map(|&id| (self.0.entry(id).name.as_str(), id.number())).collect())
    }

    /// Class, state bits, and the times when it was made and changed, of a storage.
    fn about<'py>(
        &self,
        py: Python<'py>,
        entry: u32,
    ) -> PyResult<(Bound<'py, PyBytes>, u32, u64, u64)> {
        let entry = self.0.entry(self.id(entry)?);
        let class_id = PyBytes::new(py, &entry.class_id);
        Ok((class_id, entry.state_bits, entry.created, entry.modified))
    }

    /// The bytes of a stream.
    fn read<'py>(&self, py: Python<'py>, entry: u32) -> PyResult<Bound<'py, PyBytes>> {
        let bytes = self.0.stream(self.id(entry)?).map_err(|e| raise(py, e))?;
        Ok(PyBytes::new(py, &bytes))
    }

    /// The bytes of the child stream with this name; None when there is none.
    fn stream<'py>(
        &self,
        py: Python<'py>,
        storage: u32,
        name: &str,
    ) -> PyResult<Option<Bound<'py, PyBytes>>> {
        match self.0.find(self.id(storage)?, name) {
            Some(id) if self.0.entry(id).kind == EntryKind::Stream => {
                self.read(py, id.number()).map(Some)
            }
            _ => Ok(None),
        }
    }

    /// The property stream of a storage: 0 for the file itself, 1 for an attached message, 2 for a
    /// recipient or an attachment. None when it has none.
    fn properties(&self, py: Python<'_>, storage: u32, owner: u8) -> PyResult<Option<Properties>> {
        let owner = match owner {
            0 => Owner::TopLevel,
            1 => Owner::Embedded,
            _ => Owner::RecipientOrAttachment,
        };
        let storage = self.id(storage)?;
        let read = msg::Properties::read(&self.0, storage, owner).map_err(|e| raise(py, e))?;
        Ok(read.map(|inner| {
            let encoding = StringEncoding::of(&self.0, storage, &inner);
            Properties { inner, encoding }
        }))
    }

    /// The names of the named properties: number, set, and a number or a text.
    #[allow(clippy::type_complexity, reason = "three values that Python unpacks at once")]
    fn named(&self, py: Python<'_>) -> PyResult<Vec<(u16, Option<String>, Py<PyAny>)>> {
        let names = NamedProperties::read(&self.0).map_err(|e| raise(py, e))?;
        names
            .iter()
            .map(|name| {
                let key = match &name.name {
                    PropertyNameKind::Number(n) => n.into_pyobject(py)?.into_any().unbind(),
                    PropertyNameKind::Text(text) => text.into_pyobject(py)?.into_any().unbind(),
                };
                Ok((name.id, name.set.map(|set| set.to_string()), key))
            })
            .collect()
    }
}

#[pymethods]
impl Properties {
    /// The code page of 8-bit texts; None when texts are UTF-16.
    #[getter]
    fn code_page(&self) -> Option<u32> {
        match self.encoding {
            StringEncoding::Unicode => None,
            StringEncoding::CodePage(page) => Some(page),
        }
    }

    /// What precedes the entries.
    #[getter]
    fn header<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, self.inner.header())
    }

    /// Type and value of the first property with this number that has a fixed length.
    fn get<'py>(
        &self,
        py: Python<'py>,
        id: u16,
        kind: Option<u16>,
    ) -> PyResult<Option<(u16, Bound<'py, PyAny>)>> {
        for entry in self.inner.entries() {
            if entry.id == id && kind.is_none_or(|kind| kind == entry.kind) {
                if let Some(value) = entry.fixed() {
                    return Ok(number(py, &value)?.map(|value| (entry.kind, value)));
                }
            }
        }
        Ok(None)
    }

    /// Type and value of the first property with this number that holds numbers or a GUID, also when
    /// it holds several or keeps them in a stream.
    fn value<'py>(
        &self,
        py: Python<'py>,
        file: &File,
        id: u16,
    ) -> PyResult<Option<(u16, Bound<'py, PyAny>)>> {
        let Some(entry) = self.inner.get(id) else { return Ok(None) };
        let read = self.inner.value(&file.0, entry, CodePage::UTF_16);
        Ok(match read.map_err(|e| raise(py, e))? {
            Some(Value::Multiple(values)) => {
                let values: PyResult<Vec<_>> = values.iter().map(|v| number(py, v)).collect();
                Some((entry.kind, PyList::new(py, values?.into_iter().flatten())?.into_any()))
            }
            Some(value) => number(py, &value)?.map(|value| (entry.kind, value)),
            None => None,
        })
    }

    /// Every entry.
    fn entries<'py>(&self, py: Python<'py>) -> PyResult<Vec<Row<'py>>> {
        let row = |p: &msg::Property| {
            let value = p.fixed().map(|v| number(py, &v)).transpose()?.flatten();
            Ok((p.id, p.kind, p.flags, value, PyBytes::new(py, &p.raw)))
        };
        self.inner.entries().iter().map(row).collect()
    }
}

/// A value of fixed length as a Python number: integers unsigned, times and money still raw.
fn number<'py>(py: Python<'py>, value: &Value) -> PyResult<Option<Bound<'py, PyAny>>> {
    Ok(Some(match *value {
        Value::I16(n) => (n as u16).into_pyobject(py)?.into_any(),
        Value::I32(n) => (n as u32).into_pyobject(py)?.into_any(),
        Value::ErrorCode(n) => n.into_pyobject(py)?.into_any(),
        Value::I64(n) => (n as u64).into_pyobject(py)?.into_any(),
        Value::Time(t) => t.0.into_pyobject(py)?.into_any(),
        Value::Currency(n) => n.into_pyobject(py)?.into_any(),
        Value::F32(n) => n.into_pyobject(py)?.into_any(),
        Value::F64(n) | Value::FloatingTime(n) => n.into_pyobject(py)?.into_any(),
        Value::Guid(guid) => guid.to_string().into_pyobject(py)?.into_any(),
        Value::Bool(b) => b.into_pyobject(py)?.to_owned().into_any(),
        _ => return Ok(None),
    }))
}
