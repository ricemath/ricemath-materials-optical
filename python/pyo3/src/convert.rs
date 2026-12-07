//! Conversion of Python arguments to core inputs and of core results to Python values.
//!
//! Slice inputs come through the buffer protocol when the object is a C-contiguous buffer of
//! the element type (`array.array('d')`, `memoryview`); any other sequence of numbers is read
//! item by item, as the ctypes layer reads it.

use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyFloat, PyTuple};
use ricemath_materials_optical::{Complex, Error, Float};

use crate::to_pyerr;

/// The flat values of a buffer of `T`, or of a sequence of numbers.
fn flat<T: Real>(o: &Bound<'_, PyAny>) -> PyResult<Vec<T>> {
    if let Ok(buffer) = PyBuffer::<T>::get(o)
        && buffer.is_c_contiguous()
    {
        return buffer.to_vec(o.py());
    }
    let values: Vec<f64> = o.extract()?;
    Ok(values.into_iter().map(T::from_f64).collect())
}

/// Exactly `N` values, as the ctypes layer requires (`zip(..., strict=True)`).
fn array<T: Real, const N: usize>(o: &Bound<'_, PyAny>) -> PyResult<[T; N]> {
    let values = flat::<T>(o)?;
    let len = values.len();
    <[T; N]>::try_from(values)
        .map_err(|_| PyValueError::new_err(format!("expected {N} values, found {len}")))
}

/// Rows of `N` values: a flat buffer of `T` with a length that is a multiple of `N`, or a
/// sequence of rows. A short row is padded with zeros and a long row is refused, as a ctypes
/// array of `N` values does.
fn rows<T: Real, const N: usize>(o: &Bound<'_, PyAny>) -> PyResult<Vec<[T; N]>> {
    if let Ok(buffer) = PyBuffer::<T>::get(o)
        && buffer.is_c_contiguous()
    {
        let values = buffer.to_vec(o.py())?;
        if values.len() % N != 0 {
            return Err(PyValueError::new_err(format!(
                "buffer length is not a multiple of {N}"
            )));
        }
        return Ok(values
            .chunks_exact(N)
            .map(|c| core::array::from_fn(|i| c.get(i).copied().unwrap_or(T::ZERO)))
            .collect());
    }
    let mut out = Vec::new();
    for row in o.try_iter()? {
        let values = flat::<T>(&row?)?;
        if values.len() > N {
            return Err(PyValueError::new_err(format!(
                "a row has more than {N} values"
            )));
        }
        out.push(core::array::from_fn(|i| {
            values.get(i).copied().unwrap_or(T::ZERO)
        }));
    }
    Ok(out)
}

/// The float types of the two forms: `f64` (no suffix) and `f32` (suffix `_f32`). The
/// methods convert one Python argument of each input kind of the ctypes table.
pub(crate) trait Real: Float + Element + Into<f64> + Send + Sync {
    /// A real scalar.
    fn r(o: &Bound<'_, PyAny>) -> PyResult<Self> {
        Ok(Self::from_f64(o.extract::<f64>()?))
    }
    /// A formula number (a byte).
    fn u(o: &Bound<'_, PyAny>) -> PyResult<u8> {
        o.extract()
    }
    /// A complex value: an object with the attributes `re` and `im`.
    fn z(o: &Bound<'_, PyAny>) -> PyResult<Complex<Self>> {
        Ok(Complex::new(
            Self::r(&o.getattr("re")?)?,
            Self::r(&o.getattr("im")?)?,
        ))
    }
    /// Any number of values.
    fn values(o: &Bound<'_, PyAny>) -> PyResult<Vec<Self>> {
        flat(o)
    }
    /// Rows of two values.
    fn rows2(o: &Bound<'_, PyAny>) -> PyResult<Vec<[Self; 2]>> {
        rows(o)
    }
    /// Rows of three values.
    fn rows3(o: &Bound<'_, PyAny>) -> PyResult<Vec<[Self; 3]>> {
        rows(o)
    }
    /// Rows of four values.
    fn rows4(o: &Bound<'_, PyAny>) -> PyResult<Vec<[Self; 4]>> {
        rows(o)
    }
    /// Exactly four values.
    fn arr4(o: &Bound<'_, PyAny>) -> PyResult<[Self; 4]> {
        array(o)
    }
    /// Exactly six values.
    fn arr6(o: &Bound<'_, PyAny>) -> PyResult<[Self; 6]> {
        array(o)
    }
    /// Exactly seventeen values.
    fn arr17(o: &Bound<'_, PyAny>) -> PyResult<[Self; 17]> {
        array(o)
    }
}

impl Real for f64 {}
impl Real for f32 {}

/// The error of a failed call, with the argument position of `names` as the C status has it.
fn fail<V>(py: Python<'_>, result: Result<V, Error>, names: &[&str]) -> PyResult<V> {
    match result {
        Ok(v) => Ok(v),
        Err(e) => Err(to_pyerr(py, &e, names)?),
    }
}

/// A real result.
pub(crate) fn o<T: Real>(
    py: Python<'_>,
    result: Result<T, Error>,
    names: &[&str],
) -> PyResult<Py<PyAny>> {
    let v = fail(py, result, names)?;
    Ok(PyFloat::new(py, v.into()).into_any().unbind())
}

/// A value and its first and second derivatives, as a tuple.
pub(crate) fn d3<T: Real>(
    py: Python<'_>,
    result: Result<[T; 3], Error>,
    names: &[&str],
) -> PyResult<Py<PyAny>> {
    let v = fail(py, result, names)?;
    Ok(PyTuple::new(py, v.map(Into::<f64>::into))?
        .into_any()
        .unbind())
}

/// A complex result, as the module class `Complex`.
pub(crate) fn c<T: Real>(
    py: Python<'_>,
    result: Result<Complex<T>, Error>,
    names: &[&str],
) -> PyResult<Py<PyAny>> {
    let v = fail(py, result, names)?;
    let class = py.import(crate::MODULE)?.getattr("Complex")?;
    let re: f64 = v.re.into();
    let im: f64 = v.im.into();
    Ok(class.call1((re, im))?.unbind())
}
