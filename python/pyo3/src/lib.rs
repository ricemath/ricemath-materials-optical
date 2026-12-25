//! The pyo3 module `pyrmathmaterialsoptical._native_pyo3`.
//!
//! Part (a) of the pyo3 route: the exception classes of `pyrmathmaterialsoptical._errors` (same
//! names, bases, fields and status numbers) and the map from a core [`Error`] to the class that
//! the ctypes layer raises for the same C status.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyList;
use ricemath_materials_optical::Error;

mod convert;
mod functions;
mod keep;

/// The module name, as Python imports it.
pub(crate) const MODULE: &str = "pyrmathmaterialsoptical._native_pyo3";

/// The exception classes. They follow `python/pyrmathmaterialsoptical/_errors.py`: the status
/// layout of the C library (kind in the low byte, argument position plus one above it) and
/// the detail fields, given here as keyword arguments instead of a C detail structure.
const ERRORS_SOURCE: &core::ffi::CStr = cr#"
from dataclasses import make_dataclass
from enum import IntEnum

Complex = make_dataclass("Complex", [("re", float), ("im", float)], frozen=True)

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
const EXPORTS: [&str; 9] = [
    "Complex",
    "ErrorKind",
    "MaterialsOpticalError",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
    "_CLASSES",
];

/// The C status of a core error: the codes of `capi` (`fault_of`). An invalid input carries
/// the position plus one of its parameter in `names` above the kind byte (`lambda_` stands
/// for the core name `lambda`).
fn status(e: &Error, names: &[&str]) -> i32 {
    match *e {
        Error::InvalidInput { name, .. } => names
            .iter()
            .position(|n| n.trim_end_matches('_') == name)
            .and_then(|p| i32::try_from(p).ok())
            .and_then(|p| p.checked_add(1))
            .and_then(|p| p.checked_mul(256))
            .map_or(1, |p| p + 1),
        Error::NoValue { .. } => 2,
        _ => 5,
    }
}

/// The Python exception for a core error: the class at index `status & 255` of `_CLASSES`.
pub(crate) fn to_pyerr(py: Python<'_>, e: &Error, names: &[&str]) -> PyResult<PyErr> {
    let code = status(e, names);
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
#[pyfunction]
fn raise_core_error(py: Python<'_>, kind: &str) -> PyResult<()> {
    let e = match kind {
        "invalid_input" => Error::InvalidInput {
            name: "probe",
            reason: "probe",
        },
        "no_value" => Error::NoValue { reason: "probe" },
        _ => return Err(PyValueError::new_err(format!("unknown kind {kind}"))),
    };
    Err(to_pyerr(py, &e, &[])?)
}

/// The exception class for a C status, as the ctypes layer picks it.
#[pyfunction(name = "class_for_status")]
fn status_class(py: Python<'_>, code: i32) -> PyResult<Bound<'_, PyAny>> {
    class_for_status(py, code)
}

/// The module `pyrmathmaterialsoptical._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let errors = PyModule::from_code(
        py,
        ERRORS_SOURCE,
        c"pyrmathmaterialsoptical/_native_pyo3_errors.py",
        c"pyrmathmaterialsoptical._native_pyo3_errors",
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
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    functions::register(m)
}
