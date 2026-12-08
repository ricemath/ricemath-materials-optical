//! The public functions of the ctypes layer, in the f64 form and the `_f32` form, with the
//! parameter names of `PROTOTYPES` in `python/pyrmathmaterialsoptical/_native.py` (`lambda_` for
//! the wavelength). Each wrapper converts its arguments, releases the GIL around the core
//! call (pure math, no Python callback) and converts the result or the error.

use pyo3::prelude::*;
use pyo3::types::PyFloat;
use ricemath_materials_optical::Float;

use crate::convert;

/// The core functions, by their Python names.
mod rmo {
    pub(crate) use ricemath_materials_optical::{
        brendel_bormann::*, cauchy::*, derived::*, forms::*, formula::*, optical::*, oscillator::*,
        polynomial::*, sellmeier::*, tabulated::*,
    };
}

/// One argument of input kind `r` (real), `u` (byte), `z` (complex), `v` (values), `n` (rows
/// of values) or `a` (a fixed number of values); slices are passed by reference.
macro_rules! arg {
    (r, $t:ty, $x:ident) => {
        <$t>::from_f64($x.extract::<f64>()?)
    };
    (u, $t:ty, $x:ident) => {
        $x.extract::<u8>()?
    };
    (z, $t:ty, $x:ident) => {
        convert::complex::<$t>($x)?
    };
    (v, $t:ty, $x:ident) => {
        &convert::flat::<$t>($x)?
    };
    (n, $t:ty, $x:ident) => {
        &convert::rows::<$t, _>($x)?
    };
    (a, $t:ty, $x:ident) => {
        &convert::array::<$t, _>($x)?
    };
}

/// The C parameter slots of one argument of input kind `v` or `n` (a pointer and its length)
/// or of any other kind (one slot), so an error status names the same position as the C library.
macro_rules! slots {
    (v, $x:ident) => {
        &[stringify!($x), ""][..]
    };
    (n, $x:ident) => {
        &[stringify!($x), ""][..]
    };
    ($kind:ident, $x:ident) => {
        &[stringify!($x)][..]
    };
}

/// The Python value of a result of kind `o` (real), `d3` (value and two derivatives, a tuple)
/// or `c` (complex, the module class `Complex`).
macro_rules! out {
    (o, $py:ident, $v:ident) => {
        PyFloat::new($py, $v.into()).into_any().unbind()
    };
    (d3, $py:ident, $v:ident) => {{
        let [a, b, c] = $v.map(Into::<f64>::into);
        (a, b, c).into_pyobject($py)?.into_any().unbind()
    }};
    (c, $py:ident, $v:ident) => {
        convert::to_complex($py, $v)?
    };
}

/// One wrapper per form, and `register` that adds all of them to the module.
macro_rules! wrap {
    ($( $py:ident $py32:ident ($($arg:ident : $kind:ident),*) $out:ident; )*) => {
        $(
            one!($py, $py, f64, ($($arg : $kind),*), $out);
            one!($py32, $py, f32, ($($arg : $kind),*), $out);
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

/// The wrapper `$py` of the core function `$core` in the float type `$t`.
macro_rules! one {
    ($py:ident, $core:ident, $t:ty, ($($arg:ident : $kind:ident),*), $out:ident) => {
        #[doc = concat!("Call `", stringify!($core), "` in ", stringify!($t), "; lambda_ denotes wavelength.")]
        #[pyfunction]
        fn $py(py: Python<'_>, $($arg: &Bound<'_, PyAny>),*) -> PyResult<Py<PyAny>> {
            $( let $arg = arg!($kind, $t, $arg); )*
            match py.detach(|| rmo::$core($($arg),*)) {
                Ok(v) => Ok(out!($out, py, v)),
                Err(e) => Err(crate::to_pyerr(py, &e, &[$(slots!($kind, $arg)),*].concat())?),
            }
        }
    };
}

wrap! {
    brendel_bormann brendel_bormann_f32 (omega: r, omega_p: r, f0: r, gamma0: r, oscillators: n) c;
    cauchy cauchy_f32 (lambda_: r, a: r, terms: n) o;
    conrady conrady_f32 (lambda_: r, a: r, b: r, c: r) o;
    herzberger herzberger_f32 (lambda_: r, c: a) o;
    cauchy_derivatives cauchy_derivatives_f32 (lambda_: r, a: r, terms: n) d3;
    conrady_derivatives conrady_derivatives_f32 (lambda_: r, a: r, b: r, c: r) d3;
    herzberger_derivatives herzberger_derivatives_f32 (lambda_: r, c: a) d3;
    group_index group_index_f32 (lambda_: r, n: r, dn_dlambda: r) o;
    group_velocity_dispersion group_velocity_dispersion_f32 (lambda_: r, d2n_dlambda2: r) o;
    dispersion_parameter dispersion_parameter_f32 (lambda_: r, d2n_dlambda2: r) o;
    abbe_number abbe_number_f32 (n_d: r, n_f: r, n_c: r) o;
    gas gas_f32 (lambda_: r, a: r, terms: n) o;
    retro retro_f32 (lambda_: r, c: a) o;
    exotic exotic_f32 (lambda_: r, c: a) o;
    gas_derivatives gas_derivatives_f32 (lambda_: r, a: r, terms: n) d3;
    retro_derivatives retro_derivatives_f32 (lambda_: r, c: a) d3;
    exotic_derivatives exotic_derivatives_f32 (lambda_: r, c: a) d3;
    nk_from_permittivity nk_from_permittivity_f32 (eps: z) c;
    permittivity_from_nk permittivity_from_nk_f32 (n: r, k: r) c;
    absorption_coefficient absorption_coefficient_f32 (k: r, lambda_: r) o;
    photon_energy_ev photon_energy_ev_f32 (lambda_um: r) o;
    wavelength_um wavelength_um_f32 (energy_ev: r) o;
    extinction_coefficient extinction_coefficient_f32 (alpha: r, lambda_: r) o;
    wavenumber_per_cm wavenumber_per_cm_f32 (lambda_um: r) o;
    wavelength_from_wavenumber_um wavelength_from_wavenumber_um_f32 (wavenumber_per_cm: r) o;
    frequency_thz frequency_thz_f32 (lambda_um: r) o;
    wavelength_from_frequency_um wavelength_from_frequency_um_f32 (frequency_thz: r) o;
    drude drude_f32 (omega: r, eps_inf: r, omega_p: r, gamma: r) c;
    tauc_lorentz tauc_lorentz_f32 (energy: r, eps_inf: r, a: r, e0: r, c: r, eg: r) c;
    lorentz lorentz_f32 (omega: r, eps_inf: r, oscillators: n) c;
    drude_lorentz drude_lorentz_f32 (omega: r, omega_p: r, f0: r, gamma0: r, oscillators: n) c;
    polynomial polynomial_f32 (lambda_: r, a: r, terms: n) o;
    polynomial_derivatives polynomial_derivatives_f32 (lambda_: r, a: r, terms: n) d3;
    formula4 formula4_f32 (lambda_: r, c: a) o;
    formula4_derivatives formula4_derivatives_f32 (lambda_: r, c: a) d3;
    sellmeier sellmeier_f32 (lambda_: r, a: r, terms: n) o;
    sellmeier2 sellmeier2_f32 (lambda_: r, a: r, terms: n) o;
    sellmeier_derivatives sellmeier_derivatives_f32 (lambda_: r, a: r, terms: n) d3;
    evaluate evaluate_f32 (formula: u, coefficients: v, lambda_: r) o;
    interpolate_nk interpolate_nk_f32 (lambda_: r, table: n) c;
    kk_eps1 kk_eps1_f32 (energy: r, eps_inf: r, table: n) o;
}
