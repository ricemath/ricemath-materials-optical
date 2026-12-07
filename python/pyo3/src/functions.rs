//! The public functions of the ctypes layer, in the f64 form and the `_f32` form, with the
//! parameter names of `PROTOTYPES` in `python/pyrmmaterialsoptical/_native.py` (`lambda_` for
//! the wavelength). Each wrapper converts its arguments, releases the GIL around the core
//! call (pure math, no Python callback) and converts the result or the error.

use pyo3::prelude::*;
use ricemath_materials_optical as rmo;

use crate::convert::{self, Real};

/// How a converted argument goes to the core function: scalars by value, slices by reference.
macro_rules! pass {
    (r, $x:ident) => {
        $x
    };
    (u, $x:ident) => {
        $x
    };
    (z, $x:ident) => {
        $x
    };
    ($k:ident, $x:ident) => {
        &$x
    };
}

/// One wrapper per form, and `register` that adds all of them to the module.
macro_rules! wrap {
    ($( $py:ident, $py32:ident = $core:path, ($($arg:ident : $kind:ident),*) -> $out:ident; )*) => {
        $(
            wrap!(@one $py, f64, $core, ($($arg : $kind),*), $out);
            wrap!(@one $py32, f32, $core, ($($arg : $kind),*), $out);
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
    (@one $py:ident, $t:ty, $core:path, ($($arg:ident : $kind:ident),*), $out:ident) => {
        #[doc = concat!("Call `", stringify!($core), "` in ", stringify!($t), "; lambda_ denotes wavelength.")]
        #[pyfunction]
        fn $py(py: Python<'_>, $($arg: &Bound<'_, PyAny>),*) -> PyResult<Py<PyAny>> {
            const NAMES: &[&str] = &[$(stringify!($arg)),*];
            $( let $arg = <$t as Real>::$kind($arg)?; )*
            let result = py.detach(|| $core($(pass!($kind, $arg)),*));
            convert::$out(py, result, NAMES)
        }
    };
}

wrap! {
    // brendel_bormann
    brendel_bormann, brendel_bormann_f32 = rmo::brendel_bormann::brendel_bormann,
        (omega: r, omega_p: r, f0: r, gamma0: r, oscillators: rows4) -> c;
    // cauchy
    cauchy, cauchy_f32 = rmo::cauchy::cauchy, (lambda_: r, a: r, terms: rows2) -> o;
    conrady, conrady_f32 = rmo::cauchy::conrady, (lambda_: r, a: r, b: r, c: r) -> o;
    herzberger, herzberger_f32 = rmo::cauchy::herzberger, (lambda_: r, c: arr6) -> o;
    cauchy_derivatives, cauchy_derivatives_f32 = rmo::cauchy::cauchy_derivatives,
        (lambda_: r, a: r, terms: rows2) -> d3;
    conrady_derivatives, conrady_derivatives_f32 = rmo::cauchy::conrady_derivatives,
        (lambda_: r, a: r, b: r, c: r) -> d3;
    herzberger_derivatives, herzberger_derivatives_f32 = rmo::cauchy::herzberger_derivatives,
        (lambda_: r, c: arr6) -> d3;
    // derived
    group_index, group_index_f32 = rmo::derived::group_index,
        (lambda_: r, n: r, dn_dlambda: r) -> o;
    group_velocity_dispersion, group_velocity_dispersion_f32 =
        rmo::derived::group_velocity_dispersion, (lambda_: r, d2n_dlambda2: r) -> o;
    dispersion_parameter, dispersion_parameter_f32 = rmo::derived::dispersion_parameter,
        (lambda_: r, d2n_dlambda2: r) -> o;
    abbe_number, abbe_number_f32 = rmo::derived::abbe_number, (n_d: r, n_f: r, n_c: r) -> o;
    // forms
    gas, gas_f32 = rmo::forms::gas, (lambda_: r, a: r, terms: rows2) -> o;
    retro, retro_f32 = rmo::forms::retro, (lambda_: r, c: arr4) -> o;
    exotic, exotic_f32 = rmo::forms::exotic, (lambda_: r, c: arr6) -> o;
    gas_derivatives, gas_derivatives_f32 = rmo::forms::gas_derivatives,
        (lambda_: r, a: r, terms: rows2) -> d3;
    retro_derivatives, retro_derivatives_f32 = rmo::forms::retro_derivatives,
        (lambda_: r, c: arr4) -> d3;
    exotic_derivatives, exotic_derivatives_f32 = rmo::forms::exotic_derivatives,
        (lambda_: r, c: arr6) -> d3;
    // optical
    nk_from_permittivity, nk_from_permittivity_f32 = rmo::optical::nk_from_permittivity,
        (eps: z) -> c;
    permittivity_from_nk, permittivity_from_nk_f32 = rmo::optical::permittivity_from_nk,
        (n: r, k: r) -> c;
    absorption_coefficient, absorption_coefficient_f32 = rmo::optical::absorption_coefficient,
        (k: r, lambda_: r) -> o;
    photon_energy_ev, photon_energy_ev_f32 = rmo::optical::photon_energy_ev,
        (lambda_um: r) -> o;
    wavelength_um, wavelength_um_f32 = rmo::optical::wavelength_um, (energy_ev: r) -> o;
    extinction_coefficient, extinction_coefficient_f32 = rmo::optical::extinction_coefficient,
        (alpha: r, lambda_: r) -> o;
    wavenumber_per_cm, wavenumber_per_cm_f32 = rmo::optical::wavenumber_per_cm,
        (lambda_um: r) -> o;
    wavelength_from_wavenumber_um, wavelength_from_wavenumber_um_f32 =
        rmo::optical::wavelength_from_wavenumber_um, (wavenumber_per_cm: r) -> o;
    frequency_thz, frequency_thz_f32 = rmo::optical::frequency_thz, (lambda_um: r) -> o;
    wavelength_from_frequency_um, wavelength_from_frequency_um_f32 =
        rmo::optical::wavelength_from_frequency_um, (frequency_thz: r) -> o;
    // oscillator
    drude, drude_f32 = rmo::oscillator::drude,
        (omega: r, eps_inf: r, omega_p: r, gamma: r) -> c;
    tauc_lorentz, tauc_lorentz_f32 = rmo::oscillator::tauc_lorentz,
        (energy: r, eps_inf: r, a: r, e0: r, c: r, eg: r) -> c;
    lorentz, lorentz_f32 = rmo::oscillator::lorentz,
        (omega: r, eps_inf: r, oscillators: rows3) -> c;
    drude_lorentz, drude_lorentz_f32 = rmo::oscillator::drude_lorentz,
        (omega: r, omega_p: r, f0: r, gamma0: r, oscillators: rows3) -> c;
    // polynomial
    polynomial, polynomial_f32 = rmo::polynomial::polynomial,
        (lambda_: r, a: r, terms: rows2) -> o;
    polynomial_derivatives, polynomial_derivatives_f32 = rmo::polynomial::polynomial_derivatives,
        (lambda_: r, a: r, terms: rows2) -> d3;
    formula4, formula4_f32 = rmo::polynomial::formula4, (lambda_: r, c: arr17) -> o;
    formula4_derivatives, formula4_derivatives_f32 = rmo::polynomial::formula4_derivatives,
        (lambda_: r, c: arr17) -> d3;
    // sellmeier
    sellmeier, sellmeier_f32 = rmo::sellmeier::sellmeier, (lambda_: r, a: r, terms: rows2) -> o;
    sellmeier2, sellmeier2_f32 = rmo::sellmeier::sellmeier2,
        (lambda_: r, a: r, terms: rows2) -> o;
    sellmeier_derivatives, sellmeier_derivatives_f32 = rmo::sellmeier::sellmeier_derivatives,
        (lambda_: r, a: r, terms: rows2) -> d3;
    // formula
    evaluate, evaluate_f32 = rmo::formula::evaluate,
        (formula: u, coefficients: values, lambda_: r) -> o;
    // tabulated
    interpolate_nk, interpolate_nk_f32 = rmo::tabulated::interpolate_nk,
        (lambda_: r, table: rows3) -> c;
    kk_eps1, kk_eps1_f32 = rmo::tabulated::kk_eps1, (energy: r, eps_inf: r, table: rows2) -> o;
}
