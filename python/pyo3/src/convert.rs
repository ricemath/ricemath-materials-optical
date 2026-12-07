//! Conversion of Python arguments to core inputs and of core results to Python values.
//!
//! Slice inputs come through the buffer protocol when the object is a C-contiguous buffer of
//! the element type (`array.array('d')`, `memoryview`); any other sequence of numbers is read
//! item by item, as the ctypes layer reads it.

use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use ricemath_materials_optical::{Complex, Float};

/// The float types of the two forms: `f64` (no suffix) and `f32` (suffix `_f32`).
pub(crate) trait Real: Float + Element + Into<f64> + Send + Sync {}
impl Real for f64 {}
impl Real for f32 {}

/// The flat values of a buffer of `T`, or of a sequence of numbers.
pub(crate) fn flat<T: Real>(o: &Bound<'_, PyAny>) -> PyResult<Vec<T>> {
    if let Ok(buffer) = PyBuffer::<T>::get(o)
        && buffer.is_c_contiguous()
    {
        return buffer.to_vec(o.py());
    }
    let values: Vec<f64> = o.extract()?;
    Ok(values.into_iter().map(T::from_f64).collect())
}

/// Exactly `N` values, as the ctypes layer requires (`zip(..., strict=True)`).
pub(crate) fn array<T: Real, const N: usize>(o: &Bound<'_, PyAny>) -> PyResult<[T; N]> {
    let values = flat::<T>(o)?;
    let len = values.len();
    <[T; N]>::try_from(values)
        .map_err(|_| PyValueError::new_err(format!("expected {N} values, found {len}")))
}

/// Rows of `N` values: a flat buffer of `T` with a length that is a multiple of `N`, or a
/// sequence of rows. A short row is padded with zeros and a long row is refused, as a ctypes
/// array of `N` values does.
pub(crate) fn rows<T: Real, const N: usize>(o: &Bound<'_, PyAny>) -> PyResult<Vec<[T; N]>> {
    let pad = |c: &[T]| core::array::from_fn(|i| c.get(i).copied().unwrap_or(T::ZERO));
    if let Ok(buffer) = PyBuffer::<T>::get(o)
        && buffer.is_c_contiguous()
    {
        let values = buffer.to_vec(o.py())?;
        if values.len() % N != 0 {
            return Err(PyValueError::new_err(format!(
                "length is not a multiple of {N}"
            )));
        }
        return Ok(values.chunks_exact(N).map(pad).collect());
    }
    let mut out = Vec::new();
    for row in o.try_iter()? {
        let values = flat::<T>(&row?)?;
        if values.len() > N {
            return Err(PyValueError::new_err(format!(
                "a row has more than {N} values"
            )));
        }
        out.push(pad(&values));
    }
    Ok(out)
}

/// A complex argument: an object with the attributes `re` and `im`.
pub(crate) fn complex<T: Real>(o: &Bound<'_, PyAny>) -> PyResult<Complex<T>> {
    let part = |name: &str| -> PyResult<T> { Ok(T::from_f64(o.getattr(name)?.extract()?)) };
    Ok(Complex::new(part("re")?, part("im")?))
}

/// A complex result, as the module class `Complex`.
pub(crate) fn to_complex<T: Real>(py: Python<'_>, v: Complex<T>) -> PyResult<Py<PyAny>> {
    let class = py.import(crate::MODULE)?.getattr("Complex")?;
    let parts: (f64, f64) = (v.re.into(), v.im.into());
    Ok(class.call1(parts)?.unbind())
}
