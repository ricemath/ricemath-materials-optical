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
    (r2, $t:ty, $x:ident) => {
        &convert::rows::<$t, 2>($x)?
    };
    (r3, $t:ty, $x:ident) => {
        &convert::rows::<$t, 3>($x)?
    };
    (r4, $t:ty, $x:ident) => {
        &convert::rows::<$t, 4>($x)?
    };
    (a4, $t:ty, $x:ident) => {
        &convert::array::<$t, 4>($x)?
    };
    (a6, $t:ty, $x:ident) => {
        &convert::array::<$t, 6>($x)?
    };
    (a17, $t:ty, $x:ident) => {
        &convert::array::<$t, 17>($x)?
    };
}

/// The Python value of a result of kind `o` (real), `d3` (value and two derivatives, a tuple)
/// or `c` (complex, the module class `Complex`).
macro_rules! out {
    (o, $py:ident, $v:ident) => {
        Into::<f64>::into($v)
            .into_pyobject($py)?
            .into_any()
            .unbind()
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

wrap! {
    brendel_bormann brendel_bormann_f32 = brendel_bormann::brendel_bormann
        (omega: r, omega_p: r, f0: r, gamma0: r, oscillators: r4) c;
    cauchy cauchy_f32 = cauchy::cauchy (lambda_: r, a: r, terms: r2) o;
    conrady conrady_f32 = cauchy::conrady (lambda_: r, a: r, b: r, c: r) o;
    herzberger herzberger_f32 = cauchy::herzberger (lambda_: r, c: a6) o;
    cauchy_derivatives cauchy_derivatives_f32 = cauchy::cauchy_derivatives
        (lambda_: r, a: r, terms: r2) d3;
    conrady_derivatives conrady_derivatives_f32 = cauchy::conrady_derivatives
        (lambda_: r, a: r, b: r, c: r) d3;
    herzberger_derivatives herzberger_derivatives_f32 = cauchy::herzberger_derivatives
        (lambda_: r, c: a6) d3;
    group_index group_index_f32 = derived::group_index (lambda_: r, n: r, dn_dlambda: r) o;
    group_velocity_dispersion group_velocity_dispersion_f32 = derived::group_velocity_dispersion
        (lambda_: r, d2n_dlambda2: r) o;
    dispersion_parameter dispersion_parameter_f32 = derived::dispersion_parameter
        (lambda_: r, d2n_dlambda2: r) o;
    abbe_number abbe_number_f32 = derived::abbe_number (n_d: r, n_f: r, n_c: r) o;
    gas gas_f32 = forms::gas (lambda_: r, a: r, terms: r2) o;
    retro retro_f32 = forms::retro (lambda_: r, c: a4) o;
    exotic exotic_f32 = forms::exotic (lambda_: r, c: a6) o;
    gas_derivatives gas_derivatives_f32 = forms::gas_derivatives (lambda_: r, a: r, terms: r2) d3;
    retro_derivatives retro_derivatives_f32 = forms::retro_derivatives (lambda_: r, c: a4) d3;
    exotic_derivatives exotic_derivatives_f32 = forms::exotic_derivatives (lambda_: r, c: a6) d3;
    nk_from_permittivity nk_from_permittivity_f32 = optical::nk_from_permittivity (eps: z) c;
    permittivity_from_nk permittivity_from_nk_f32 = optical::permittivity_from_nk (n: r, k: r) c;
    absorption_coefficient absorption_coefficient_f32 = optical::absorption_coefficient
        (k: r, lambda_: r) o;
    photon_energy_ev photon_energy_ev_f32 = optical::photon_energy_ev (lambda_um: r) o;
    wavelength_um wavelength_um_f32 = optical::wavelength_um (energy_ev: r) o;
    extinction_coefficient extinction_coefficient_f32 = optical::extinction_coefficient
        (alpha: r, lambda_: r) o;
    wavenumber_per_cm wavenumber_per_cm_f32 = optical::wavenumber_per_cm (lambda_um: r) o;
    wavelength_from_wavenumber_um wavelength_from_wavenumber_um_f32 =
        optical::wavelength_from_wavenumber_um (wavenumber_per_cm: r) o;
    frequency_thz frequency_thz_f32 = optical::frequency_thz (lambda_um: r) o;
    wavelength_from_frequency_um wavelength_from_frequency_um_f32 =
        optical::wavelength_from_frequency_um (frequency_thz: r) o;
    drude drude_f32 = oscillator::drude (omega: r, eps_inf: r, omega_p: r, gamma: r) c;
    tauc_lorentz tauc_lorentz_f32 = oscillator::tauc_lorentz
        (energy: r, eps_inf: r, a: r, e0: r, c: r, eg: r) c;
    lorentz lorentz_f32 = oscillator::lorentz (omega: r, eps_inf: r, oscillators: r3) c;
    drude_lorentz drude_lorentz_f32 = oscillator::drude_lorentz
        (omega: r, omega_p: r, f0: r, gamma0: r, oscillators: r3) c;
    polynomial polynomial_f32 = polynomial::polynomial (lambda_: r, a: r, terms: r2) o;
    polynomial_derivatives polynomial_derivatives_f32 = polynomial::polynomial_derivatives
        (lambda_: r, a: r, terms: r2) d3;
    formula4 formula4_f32 = polynomial::formula4 (lambda_: r, c: a17) o;
    formula4_derivatives formula4_derivatives_f32 = polynomial::formula4_derivatives
        (lambda_: r, c: a17) d3;
    sellmeier sellmeier_f32 = sellmeier::sellmeier (lambda_: r, a: r, terms: r2) o;
    sellmeier2 sellmeier2_f32 = sellmeier::sellmeier2 (lambda_: r, a: r, terms: r2) o;
    sellmeier_derivatives sellmeier_derivatives_f32 = sellmeier::sellmeier_derivatives
        (lambda_: r, a: r, terms: r2) d3;
    evaluate evaluate_f32 = formula::evaluate (formula: u, coefficients: v, lambda_: r) o;
    interpolate_nk interpolate_nk_f32 = tabulated::interpolate_nk (lambda_: r, table: r3) c;
    kk_eps1 kk_eps1_f32 = tabulated::kk_eps1 (energy: r, eps_inf: r, table: r2) o;
}
