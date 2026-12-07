//! The public functions of the ctypes layer, in the f64 form and the `_f32` form, with the
//! parameter names of `PROTOTYPES` in `python/pyrmmaterialsoptical/_native.py` (`lambda_` for
//! the wavelength). Each wrapper converts its arguments, releases the GIL around the core
//! call (pure math, no Python callback) and converts the result or the error.

use pyo3::prelude::*;
use ricemath_materials_optical::{self as rmo, Float};

use crate::convert;

/// One argument of input kind `r` (real), `u` (byte), `z` (complex), `v` (values), `rN` (rows
/// of N values) or `aN` (exactly N values); slices are passed by reference.
macro_rules! arg {
    (r, $t:ty, $x:ident) => { <$t>::from_f64($x.extract::<f64>()?) };
    (u, $t:ty, $x:ident) => { $x.extract::<u8>()? };
    (z, $t:ty, $x:ident) => { convert::complex::<$t>($x)? };
    (v, $t:ty, $x:ident) => { &convert::flat::<$t>($x)? };
    (r2, $t:ty, $x:ident) => { &convert::rows::<$t, 2>($x)? };
    (r3, $t:ty, $x:ident) => { &convert::rows::<$t, 3>($x)? };
    (r4, $t:ty, $x:ident) => { &convert::rows::<$t, 4>($x)? };
    (a4, $t:ty, $x:ident) => { &convert::array::<$t, 4>($x)? };
    (a6, $t:ty, $x:ident) => { &convert::array::<$t, 6>($x)? };
    (a17, $t:ty, $x:ident) => { &convert::array::<$t, 17>($x)? };
}

/// The Python value of a result of kind `o` (real), `d3` (value and two derivatives, a tuple)
/// or `c` (complex, the module class `Complex`).
macro_rules! out {
    (o, $py:ident, $v:ident) => { Into::<f64>::into($v).into_pyobject($py)?.into_any().unbind() };
    (d3, $py:ident, $v:ident) => {{
        let [a, b, c] = $v.map(Into::<f64>::into);
        (a, b, c).into_pyobject($py)?.into_any().unbind()
    }};
    (c, $py:ident, $v:ident) => { convert::to_complex($py, $v)? };
}

/// One wrapper per form, and `register` that adds all of them to the module.
macro_rules! wrap {
    ($( $py:ident $py32:ident = $core:ident::$f:ident ($($arg:ident : $kind:ident),*) $out:ident; )*) => {
        $(
            one!($py, f64, rmo::$core::$f, ($($arg : $kind),*), $out);
            one!($py32, f32, rmo::$core::$f, ($($arg : $kind),*), $out);
        )*
        /// Add each wrapper of this module to the module `m`.
        pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
            $(
                m.add_function(wrap_pyfunction!($py, m)?)?;
                m.add_function(wrap_pyfunction!($py32, m)?)?;
            )*
            Ok(())
        }
    };
}

/// One wrapper of the float type `$t`.
macro_rules! one {
    ($py:ident, $t:ty, $core:path, ($($arg:ident : $kind:ident),*), $out:ident) => {
        #[doc = concat!("Call `", stringify!($core), "` in ", stringify!($t), "; lambda_ denotes wavelength.")]
        #[pyfunction]
        fn $py(py: Python<'_>, $($arg: &Bound<'_, PyAny>),*) -> PyResult<Py<PyAny>> {
            $( let $arg = arg!($kind, $t, $arg); )*
            match py.detach(|| $core($($arg),*)) {
                Ok(v) => Ok(out!($out, py, v)),
                Err(e) => Err(crate::to_pyerr(py, &e, &[$(stringify!($arg)),*])?),
            }
        }
    };
}
