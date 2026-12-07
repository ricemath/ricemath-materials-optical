//! The pyo3 module `pyrmmaterialsoptical._native_pyo3`.
//!
//! Part (a) of the pyo3 route: the exception classes of `pyrmmaterialsoptical._errors` (same
//! names, bases, fields and status numbers) and the map from a core [`Error`] to the class that
//! the ctypes layer raises for the same C status.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyList;
use ricemath_materials_optical::Error;

/// The module name, as Python imports it.
const MODULE: &str = "pyrmmaterialsoptical._native_pyo3";

/// The exception classes. They follow `python/pyrmmaterialsoptical/_errors.py`: the status
/// layout of the C library (kind in the low byte, argument position plus one above it) and
/// the detail fields, given here as keyword arguments instead of a C detail structure.
const ERRORS_SOURCE: &core::ffi::CStr = cr#"
from enum import IntEnum

_KINDS = "OK INVALID_INPUT NO_VALUE NULL_POINTER PANIC UNKNOWN_ERROR"
ErrorKind = IntEnum("ErrorKind", _KINDS.split(), start=0)
_KIND_NAMES = ("ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error")
_FIELDS = ("expected", "found", "index", "expected_value", "found_value")


class MaterialsOpticalError(Exception):
    """A core failure with independent detail attributes for this call."""

    def __init__(self, status, name="", reason="", **fields):
        self.status, self.kind = status, ErrorKind(status & 255)
        self.kind_name = _KIND_NAMES[status & 255]
        self.name, self.reason = name, reason
        self.position = (status >> 8) - 1 if status >> 8 else None
        for field in _FIELDS:
            if field in fields:
                setattr(self, field, fields[field])
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


_CLASSES = [MaterialsOpticalError]
_NAMES = "InvalidInput NoValue NullPointer Panic Unknown"
for _stem in _NAMES.split():
    _name = _stem + "Error"
    _base = {"InvalidInput": ValueError, "NoValue": ArithmeticError}.get(_stem, Exception)
    _class = type(_name, (MaterialsOpticalError, _base), {"__doc__": f"C {_name} failure."})
    globals()[_name] = _class
    _CLASSES.append(_class)
"#;

/// The names that the module takes from [`ERRORS_SOURCE`].
const EXPORTS: [&str; 8] = [
    "ErrorKind",
    "MaterialsOpticalError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
    "_CLASSES",
];

/// The C status of a core error: the codes of `capi` (`fault_of`) without an argument position.
const fn status(e: &Error) -> i32 {
    match e {
        Error::InvalidInput { .. } => 1,
        Error::NoValue { .. } => 2,
        _ => 5,
    }
}

/// The Python exception for a core error: the class at index `status & 255` of `_CLASSES`.
fn to_pyerr(py: Python<'_>, e: &Error) -> PyResult<PyErr> {
    let code = status(e);
    let (name, reason) = match *e {
        Error::InvalidInput { name, reason } => (name, reason),
        Error::NoValue { reason } => ("", reason),
        _ => ("", "unknown error"),
    };
    let class = class_for_status(py, code)?;
    let value = class.call1((code, name, reason))?;
    Ok(PyErr::from_value(value))
}

/// The class of `_CLASSES` for the kind byte of `code`.
fn class_for_status(py: Python<'_>, code: i32) -> PyResult<Bound<'_, PyAny>> {
    let module = py.import(MODULE)?;
    let classes = module.getattr("_CLASSES")?.cast_into::<PyList>()?;
    classes.get_item(usize::try_from(code & 255)?)
}

/// Test probe: raise the exception of a core error of the kind `kind` (`"invalid_input"` or
/// `"no_value"`), with the fixed argument name `"probe"` and reason `"probe"`.
#[pyfunction(name = "_raise_core_error")]
fn raise_core_error(py: Python<'_>, kind: &str) -> PyResult<()> {
    let e = match kind {
        "invalid_input" => Error::InvalidInput {
            name: "probe",
            reason: "probe",
        },
        "no_value" => Error::NoValue { reason: "probe" },
        _ => return Err(PyValueError::new_err(format!("unknown kind {kind}"))),
    };
    Err(to_pyerr(py, &e)?)
}

/// The exception class for a C status, as the ctypes layer picks it.
#[pyfunction(name = "_class_for_status")]
fn status_class(py: Python<'_>, code: i32) -> PyResult<Bound<'_, PyAny>> {
    class_for_status(py, code)
}

/// The module `pyrmmaterialsoptical._native_pyo3`.
#[pymodule(name = "_native_pyo3")]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let errors = PyModule::from_code(
        py,
        ERRORS_SOURCE,
        c"pyrmmaterialsoptical/_native_pyo3_errors.py",
        c"pyrmmaterialsoptical._native_pyo3_errors",
    )?;
    for name in EXPORTS {
        let item = errors.getattr(name)?;
        if item.is_instance_of::<PyList>() {
            for class in item.cast::<PyList>()?.iter() {
                class.setattr("__module__", MODULE)?;
            }
        } else {
            item.setattr("__module__", MODULE)?;
        }
        m.add(name, item)?;
    }
    m.add_function(wrap_pyfunction!(raise_core_error, m)?)?;
    m.add_function(wrap_pyfunction!(status_class, m)?)?;
    Ok(())
}
