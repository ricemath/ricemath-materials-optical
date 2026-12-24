//! Conversions: n and k from the permittivity and back, the absorption coefficient, photon energy
//! and wavelength.
//!
//! Status: implemented. Row `NK-AND-ENERGY-CONVERSIONS` supplies this module and its test file
//! `tests/optical.rs`, with `status: implemented` in `spec/optical.yaml`.
//!
//! Items to write (keep the signatures exactly; the spec file holds the formulas, the input rules,
//! the citations and the routes):
//!
//! ```text
//! pub fn nk_from_permittivity<T: Float>(eps: Complex<T>) -> Result<Complex<T>, Error>
//! pub fn permittivity_from_nk<T: Float>(n: T, k: T) -> Result<Complex<T>, Error>
//! pub fn absorption_coefficient<T: Float>(k: T, lambda: T) -> Result<T, Error>
//! pub fn photon_energy_ev<T: Float>(lambda_um: T) -> Result<T, Error>
//! pub fn wavelength_um<T: Float>(energy_ev: T) -> Result<T, Error>
//! ```
//!
//! Input rules and method (the exact text for the row; design point G4 of `PLAN.md`):
//!
//! ```text
//! Rules are checked first, in the order of the signature, with crate::error::check and
//! crate::error::check_rows: P finite and greater than 0, N finite and not negative, F finite. An
//! error of a slice or array names the slice (terms, oscillators, c, table). A zero test is x.abs()
//! <= T::ZERO (no == on floats, no negated comparison).
//!
//! nk_from_permittivity: n + i k = sqrt(eps), the root with k >= 0 (design point G2). Rules: eps.re
//! F, then eps.im N (name "eps" for both). Method: m = eps.re.hypot(eps.im); m = 0 gives (0, 0); if
//! eps.re >= 0: n = ((m + eps.re) * T::HALF).sqrt(), k = eps.im / (T::TWO * n); else: k = ((m -
//! eps.re) * T::HALF).sqrt(), n = eps.im / (T::TWO * k). The branch keeps the accuracy of the small
//! part of a metal (|eps1| >> eps2), where sqrt((m + eps1) / 2) cancels.
//!
//! permittivity_from_nk: eps = (n + i k)^2. Rules: n N, k N. Method: re = (n - k) * (n + k), im =
//! (T::TWO * n) * k.
//!
//! absorption_coefficient: alpha = 4 pi k / lambda (unit: 1 / the unit of lambda). Rules: k N,
//! lambda P. Method: T::from_f64(4.0) * T::PI * k / lambda (left to right).
//!
//! photon_energy_ev: E = hc / (e lambda), lambda in um. wavelength_um: lambda = hc / (e E). Rules:
//! the argument P. Method: T::from_f64(HC) / x with HC = 1.239_841_984_332_002_5 (h c / e in eV um
//! from the exact SI defining constants h = 6.626_070_15e-34 J s, c = 299_792_458 m/s, e =
//! 1.602_176_634e-19 C; a private const of this module).
//!
//! All: a result with a part that is not finite is NoValue.
//! ```
//!
//! Errors and values: `crate::error::no_value(reason)` and `crate::error::finite(v)` give
//! `Error::NoValue`. Copy the docs and tests of `crate::sellmeier` (seed): each public item has a
//! doc comment with the formula, the rules and an `# Errors` section.

use crate::complex::Complex;
use crate::error::{Error, Rule, check, finite};
use crate::float::Float;

const C_UM_THZ: f64 = 299.792_458;
const HC: f64 = 1.239_841_984_332_002_5;

/// Turns a relative permittivity into the refractive index `n` and the absorption number `k`. Use
/// it after a model of light and electrons.
///
/// The root `n + i k = sqrt(eps)` with nonnegative `n` and `k`.
///
/// Rules: `eps.re` finite, then `eps.im` finite and nonnegative (both named `eps`).
/// Branches by the sign of `eps.re` to preserve the small component of the root.
/// Zero permittivity gives exactly zero in both components.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::{Complex, optical::nk_from_permittivity};
/// let z = nk_from_permittivity(Complex::new(-4.0_f64, 0.0)).unwrap();
/// assert_eq!(z.re.to_bits(), 0.0_f64.to_bits());
/// assert_eq!(z.im.to_bits(), 2.0_f64.to_bits());
/// ```
///
/// # Errors
///
/// [`Error::InvalidInput`] if a component breaks its rule; [`Error::NoValue`] if
/// either result component is not finite.
///
/// # Usage
///
/// Use to turn a model permittivity into the complex index `n + i k`.
///
/// # How it fits
///
/// The inverse is [`permittivity_from_nk`]. Call it after
/// [`drude`](crate::oscillator::drude), [`lorentz`](crate::oscillator::lorentz),
/// [`drude_lorentz`](crate::oscillator::drude_lorentz) or
/// [`brendel_bormann`](crate::brendel_bormann::brendel_bormann). Pass `k` to
/// [`absorption_coefficient`]. Background:
/// [permittivity](https://en.wikipedia.org/wiki/Permittivity).
///
/// # See also
///
/// - [`permittivity_from_nk`]: the inverse conversion.
/// - [`absorption_coefficient`]: the absorption from `k`.
pub fn nk_from_permittivity<T: Float>(eps: Complex<T>) -> Result<Complex<T>, Error> {
    let re = check("eps", eps.re, Rule::Finite)?;
    let im = check("eps", eps.im, Rule::NonNegative)?;
    let m = re.hypot(im);
    if m.abs() <= T::ZERO {
        return Ok(Complex::new(T::ZERO, T::ZERO));
    }
    let (n, k) = if re >= T::ZERO {
        let n = ((m + re) * T::HALF).sqrt();
        (n, im / (T::TWO * n))
    } else {
        let k = ((m - re) * T::HALF).sqrt();
        (im / (T::TWO * k), k)
    };
    Ok(Complex::new(finite(n)?, finite(k)?))
}

/// Turns a refractive index `n` and an absorption number `k` into a relative permittivity. Use it
/// to go from measured data to a model.
///
/// The permittivity `eps = (n + i k)^2`, with real part `(n - k) * (n + k)`
/// and imaginary part `(2 * n) * k`.
///
/// Rules: `n` and then `k` must be finite and nonnegative.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument that breaks its rule;
/// [`Error::NoValue`] if either result component is not finite.
///
/// # Usage
///
/// Use to turn a measured `n` and `k` into the permittivity.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::optical::permittivity_from_nk;
/// // Test numbers: n = 2, k = 0 gives eps = 4.
/// let eps = permittivity_from_nk(2.0_f64, 0.0).unwrap();
/// assert_eq!((eps.re, eps.im), (4.0, 0.0));
/// ```
///
/// # How it fits
///
/// The inverse is [`nk_from_permittivity`]. Use this
/// function to compare measured `n` and `k` with a model such as
/// [`lorentz`](crate::oscillator::lorentz). Background:
/// [permittivity](https://en.wikipedia.org/wiki/Permittivity).
///
/// # See also
///
/// - [`nk_from_permittivity`]: the inverse conversion.
/// - [`absorption_coefficient`]: the absorption from `k`.
pub fn permittivity_from_nk<T: Float>(n: T, k: T) -> Result<Complex<T>, Error> {
    let n = check("n", n, Rule::NonNegative)?;
    let k = check("k", k, Rule::NonNegative)?;
    let re = finite((n - k) * (n + k))?;
    let im = finite((T::TWO * n) * k)?;
    Ok(Complex::new(re, im))
}

/// Tells you how fast light fades inside a material, per unit of length. Use it when you know `k`
/// and the wavelength.
///
/// The absorption coefficient `alpha = 4 pi k / lambda`, in the inverse unit of `lambda`.
///
/// Rules: `k` finite and nonnegative, then `lambda` finite and greater than zero.
/// The products and division are evaluated from left to right.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument that breaks its rule;
/// [`Error::NoValue`] if the result is not finite.
///
/// # Usage
///
/// Use with `k` and `lambda` in the same unit; the result is per that unit of length.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::optical::absorption_coefficient;
/// // Test numbers: a medium with k = 0 does not absorb.
/// assert_eq!(absorption_coefficient(0.0_f64, 1.0).unwrap(), 0.0);
/// ```
///
/// # How it fits
///
/// Get `k` from [`nk_from_permittivity`] or
/// [`interpolate_nk`](crate::tabulated::interpolate_nk). For many values at once, use
/// [`absorption_coefficient_batch`](crate::batch::absorption_coefficient_batch). Background:
/// [Beer-Lambert law](https://en.wikipedia.org/wiki/Beer%E2%80%93Lambert_law).
///
/// # See also
///
/// - [`nk_from_permittivity`]: get `k` from a permittivity.
/// - [`photon_energy_ev`]: the energy of the same wavelength.
pub fn absorption_coefficient<T: Float>(k: T, lambda: T) -> Result<T, Error> {
    let k = check("k", k, Rule::NonNegative)?;
    let lambda = check("lambda", lambda, Rule::Positive)?;
    finite(T::from_f64(4.0) * T::PI * k / lambda)
}

/// Tells you the energy of one light particle (photon) in electron volts (eV), when you know the
/// wavelength.
///
/// The photon energy in eV, `E = HC / lambda_um`, where `HC` is `h c / e` in eV um.
///
/// Rule: `lambda_um` must be finite and greater than zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `lambda_um` breaks its rule;
/// [`Error::NoValue`] if the result is not finite.
///
/// # Usage
///
/// Use to convert a vacuum wavelength in micrometres to a photon energy in eV.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::optical::{photon_energy_ev, wavelength_um};
/// // Test numbers: the round trip returns the wavelength.
/// let lambda = wavelength_um(photon_energy_ev(1.0_f64).unwrap()).unwrap();
/// assert!((lambda - 1.0).abs() <= 1e-12);
/// ```
///
/// # How it fits
///
/// The inverse is [`wavelength_um`]. For many values at once, use
/// [`photon_energy_ev_batch`](crate::batch::photon_energy_ev_batch). Background:
/// [photon](https://en.wikipedia.org/wiki/Photon).
///
/// # See also
///
/// - [`wavelength_um`]: the inverse conversion.
/// - [`absorption_coefficient`]: absorption at a wavelength.
pub fn photon_energy_ev<T: Float>(lambda_um: T) -> Result<T, Error> {
    let lambda_um = check("lambda_um", lambda_um, Rule::Positive)?;
    finite(T::from_f64(HC) / lambda_um)
}

/// Tells you the wavelength of light in micrometres (um), when you know the photon energy.
///
/// The wavelength in um, `lambda = HC / energy_ev`, where `HC` is `h c / e` in eV um.
///
/// Rule: `energy_ev` must be finite and greater than zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `energy_ev` breaks its rule;
/// [`Error::NoValue`] if the result is not finite.
///
/// # Usage
///
/// Use to convert a photon energy in eV to a vacuum wavelength in micrometres.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::optical::{photon_energy_ev, wavelength_um};
/// // Test numbers: the round trip returns the energy.
/// let energy = photon_energy_ev(wavelength_um(2.0_f64).unwrap()).unwrap();
/// assert!((energy - 2.0).abs() <= 1e-12);
/// ```
///
/// # How it fits
///
/// The inverse is [`photon_energy_ev`]. Use the result as the
/// wavelength for [`refractive_index`](crate::materials::refractive_index) or
/// [`sellmeier`](crate::sellmeier::sellmeier). Background:
/// [photon](https://en.wikipedia.org/wiki/Photon).
///
/// # See also
///
/// - [`photon_energy_ev`]: the inverse conversion.
/// - [`absorption_coefficient`]: absorption at a wavelength.
pub fn wavelength_um<T: Float>(energy_ev: T) -> Result<T, Error> {
    let energy_ev = check("energy_ev", energy_ev, Rule::Positive)?;
    finite(T::from_f64(HC) / energy_ev)
}

/// Turns an absorption coefficient into the extinction coefficient `k`. Use it when you measured
/// absorption per length and need `k`.
///
/// The extinction coefficient `k = alpha lambda / (4 pi)`.
/// Rules: `alpha` finite and nonnegative, then `lambda` finite and positive.
/// # Errors
/// [`Error::InvalidInput`] for invalid input; [`Error::NoValue`] for nonfinite output.
/// # Usage
/// Use with absorption per the length unit of `lambda` to recover dimensionless `k`.
/// # Examples
/// ```
/// use ricemath_materials_optical::optical::extinction_coefficient;
/// assert_eq!(extinction_coefficient(0.0_f64, 1.0).unwrap(), 0.0);
/// ```
///
/// # How it fits
///
/// This is the inverse of [`absorption_coefficient`].
///
/// # See also
/// [`absorption_coefficient`]: the inverse conversion.
pub fn extinction_coefficient<T: Float>(alpha: T, lambda: T) -> Result<T, Error> {
    let alpha = check("alpha", alpha, Rule::NonNegative)?;
    let lambda = check("lambda", lambda, Rule::Positive)?;
    finite((alpha * lambda) / (T::from_f64(4.0) * T::PI))
}

/// Turns a vacuum wavelength in micrometres into a wavenumber in 1/cm. Spectroscopists use this
/// unit.
///
/// Convert vacuum wavelength in um to wavenumber per cm: `1e4 / lambda_um`.
/// # Errors
/// [`Error::InvalidInput`] unless `lambda_um` is finite and positive; [`Error::NoValue`] for nonfinite output.
/// # Usage
/// Use to convert vacuum wavelength in um to wavenumber per cm.
/// # Examples
/// ```
/// use ricemath_materials_optical::optical::wavenumber_per_cm;
/// assert!(wavenumber_per_cm(1.0_f64).unwrap() > 0.0);
/// ```
///
/// # How it fits
///
/// The inverse is
/// [`wavelength_from_wavenumber_um`]. See
/// [wavenumber](https://en.wikipedia.org/wiki/Wavenumber).
///
/// # See also
/// [`wavelength_from_wavenumber_um`]: the inverse conversion.
pub fn wavenumber_per_cm<T: Float>(lambda_um: T) -> Result<T, Error> {
    let value = check("lambda_um", lambda_um, Rule::Positive)?;
    finite(T::from_f64(10_000.0) / value)
}

/// Turns a wavenumber in 1/cm into a vacuum wavelength in micrometres. Use it for data in
/// spectroscopy units.
///
/// Convert wavenumber per cm to vacuum wavelength in um: `1e4 / wavenumber_per_cm`.
/// # Errors
/// [`Error::InvalidInput`] unless `wavenumber_per_cm` is finite and positive; [`Error::NoValue`] for nonfinite output.
/// # Usage
/// Use to convert wavenumber per cm to vacuum wavelength in um.
/// # Examples
/// ```
/// use ricemath_materials_optical::optical::wavelength_from_wavenumber_um;
/// assert!(wavelength_from_wavenumber_um(1.0_f64).unwrap() > 0.0);
/// ```
///
/// # How it fits
///
/// The inverse is [`wavenumber_per_cm`]. See
/// [wavenumber](https://en.wikipedia.org/wiki/Wavenumber).
///
/// # See also
/// [`wavenumber_per_cm`]: the inverse conversion.
pub fn wavelength_from_wavenumber_um<T: Float>(wavenumber_per_cm: T) -> Result<T, Error> {
    let value = check("wavenumber_per_cm", wavenumber_per_cm, Rule::Positive)?;
    finite(T::from_f64(10_000.0) / value)
}

/// Turns a vacuum wavelength in micrometres into a frequency in terahertz.
///
/// Convert vacuum wavelength in um to frequency in THz: `299.792458 / lambda_um`.
/// # Errors
/// [`Error::InvalidInput`] unless `lambda_um` is finite and positive; [`Error::NoValue`] for nonfinite output.
/// # Usage
/// Use to convert vacuum wavelength in um to frequency in THz.
/// # Examples
/// ```
/// use ricemath_materials_optical::optical::frequency_thz;
/// assert!(frequency_thz(1.0_f64).unwrap() > 0.0);
/// ```
///
/// # How it fits
///
/// The inverse is [`wavelength_from_frequency_um`].
/// See [terahertz radiation](https://en.wikipedia.org/wiki/Terahertz_radiation).
///
/// # See also
/// [`wavelength_from_frequency_um`]: the inverse conversion.
pub fn frequency_thz<T: Float>(lambda_um: T) -> Result<T, Error> {
    let value = check("lambda_um", lambda_um, Rule::Positive)?;
    finite(T::from_f64(C_UM_THZ) / value)
}

/// Turns a frequency in terahertz into a vacuum wavelength in micrometres.
///
/// Convert frequency in THz to vacuum wavelength in um: `299.792458 / frequency_thz`.
/// # Errors
/// [`Error::InvalidInput`] unless `frequency_thz` is finite and positive; [`Error::NoValue`] for nonfinite output.
/// # Usage
/// Use to convert frequency in THz to vacuum wavelength in um.
/// # Examples
/// ```
/// use ricemath_materials_optical::optical::wavelength_from_frequency_um;
/// assert!(wavelength_from_frequency_um(1.0_f64).unwrap() > 0.0);
/// ```
///
/// # How it fits
///
/// The inverse is [`frequency_thz`]. See [terahertz
/// radiation](https://en.wikipedia.org/wiki/Terahertz_radiation).
///
/// # See also
/// [`frequency_thz`]: the inverse conversion.
pub fn wavelength_from_frequency_um<T: Float>(frequency_thz: T) -> Result<T, Error> {
    let value = check("frequency_thz", frequency_thz, Rule::Positive)?;
    finite(T::from_f64(C_UM_THZ) / value)
}

/// Propagate independent measured inputs through [`absorption_coefficient`].
/// # Usage
/// Measured arguments keep the units and order of [`absorption_coefficient`].
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope; see the errors of [`absorption_coefficient`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{optical::absorption_coefficient_u, uncertain::Measured};
/// let result = absorption_coefficient_u(Measured::exact(0.1_f64), Measured::exact(1.0_f64)).unwrap();
/// ```
/// # See also
/// [`absorption_coefficient`], [`crate::uncertain::Measured`].
pub fn absorption_coefficient_u<T: Float>(
    k: Measured<T>,
    lambda: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(crate::uncertain::measured!(absorption_coefficient_uncertain, k, lambda)?.output)
}
/// Propagate a covariance matrix and return every partial derivative of [`absorption_coefficient`].
/// # Usage
/// Measured arguments keep the units and order of [`absorption_coefficient`].
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope; see the errors of [`absorption_coefficient`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{optical::absorption_coefficient_propagate, uncertain::Measured};
/// let result = absorption_coefficient_propagate([0.1, 1.0], [0.0; 2], None).unwrap();
/// ```
/// # See also
/// [`absorption_coefficient`], [`crate::uncertain::Measured`].
pub fn absorption_coefficient_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    absorption_coefficient_uncertain(values, std_dev, correlation, true)
}
fn absorption_coefficient_uncertain<T: Float>(
    v: [T; 2],
    u: [T; 2],
    r: Option<[[T; 2]; 2]>,
    full: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let l = inputs(u, ["k", "lambda"], r)?;
    let value = absorption_coefficient(v[0], v[1])?;
    let x = v.map(Float::to_f64);

    let warning = limits(x, u.map(Float::to_f64), ["k", "lambda"], [true, true]);

    Ok(finish(
        value,
        [
            4.0 * core::f64::consts::PI / x[1],
            -4.0 * core::f64::consts::PI * x[0] / (x[1] * x[1]),
        ],
        u,
        &l,
        warning,
        full,
    )?)
}

/// Propagate independent measured inputs through [`extinction_coefficient`].
/// # Usage
/// Measured arguments keep the units and order of [`extinction_coefficient`].
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope; see the errors of [`extinction_coefficient`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{optical::extinction_coefficient_u, uncertain::Measured};
/// let result = extinction_coefficient_u(Measured::exact(0.1_f64), Measured::exact(1.0_f64)).unwrap();
/// ```
/// # See also
/// [`extinction_coefficient`], [`crate::uncertain::Measured`].
pub fn extinction_coefficient_u<T: Float>(
    alpha: Measured<T>,
    lambda: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(crate::uncertain::measured!(extinction_coefficient_uncertain, alpha, lambda)?.output)
}
/// Propagate a covariance matrix and return every partial derivative of [`extinction_coefficient`].
/// # Usage
/// Measured arguments keep the units and order of [`extinction_coefficient`].
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope; see the errors of [`extinction_coefficient`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{optical::extinction_coefficient_propagate, uncertain::Measured};
/// let result = extinction_coefficient_propagate([0.1, 1.0], [0.0; 2], None).unwrap();
/// ```
/// # See also
/// [`extinction_coefficient`], [`crate::uncertain::Measured`].
pub fn extinction_coefficient_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    extinction_coefficient_uncertain(values, std_dev, correlation, true)
}
fn extinction_coefficient_uncertain<T: Float>(
    v: [T; 2],
    u: [T; 2],
    r: Option<[[T; 2]; 2]>,
    full: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let l = inputs(u, ["alpha", "lambda"], r)?;
    let value = extinction_coefficient(v[0], v[1])?;
    let x = v.map(Float::to_f64);

    let warning = limits(x, u.map(Float::to_f64), ["alpha", "lambda"], [true, true]);

    Ok(finish(
        value,
        [
            x[1] / (4.0 * core::f64::consts::PI),
            x[0] / (4.0 * core::f64::consts::PI),
        ],
        u,
        &l,
        warning,
        full,
    )?)
}

/// Propagate independent measured inputs through [`photon_energy_ev`].
/// # Usage
/// Measured arguments keep the units and order of [`photon_energy_ev`].
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope; see the errors of [`photon_energy_ev`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{optical::photon_energy_ev_u, uncertain::Measured};
/// let result = photon_energy_ev_u(Measured::exact(1.0_f64)).unwrap();
/// ```
/// # See also
/// [`photon_energy_ev`], [`crate::uncertain::Measured`].
pub fn photon_energy_ev_u<T: Float>(
    lambda_um: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(crate::uncertain::measured!(photon_energy_ev_uncertain, lambda_um)?.output)
}
/// Propagate a covariance matrix and return every partial derivative of [`photon_energy_ev`].
/// # Usage
/// Measured arguments keep the units and order of [`photon_energy_ev`].
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope; see the errors of [`photon_energy_ev`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{optical::photon_energy_ev_propagate, uncertain::Measured};
/// let result = photon_energy_ev_propagate([1.0], [0.0; 1], None).unwrap();
/// ```
/// # See also
/// [`photon_energy_ev`], [`crate::uncertain::Measured`].
pub fn photon_energy_ev_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    photon_energy_ev_uncertain(values, std_dev, correlation, true)
}
fn photon_energy_ev_uncertain<T: Float>(
    v: [T; 1],
    u: [T; 1],
    r: Option<[[T; 1]; 1]>,
    full: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let l = inputs(u, ["lambda_um"], r)?;
    let value = photon_energy_ev(v[0])?;
    let x = v.map(Float::to_f64);

    let warning = limits(x, u.map(Float::to_f64), ["lambda_um"], [true]);

    Ok(finish(value, [-HC / x[0] / x[0]], u, &l, warning, full)?)
}

/// Propagate independent measured inputs through [`wavelength_um`].
/// # Usage
/// Measured arguments keep the units and order of [`wavelength_um`].
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope; see the errors of [`wavelength_um`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{optical::wavelength_um_u, uncertain::Measured};
/// let result = wavelength_um_u(Measured::exact(1.0_f64)).unwrap();
/// ```
/// # See also
/// [`wavelength_um`], [`crate::uncertain::Measured`].
pub fn wavelength_um_u<T: Float>(energy_ev: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    Ok(crate::uncertain::measured!(wavelength_um_uncertain, energy_ev)?.output)
}
/// Propagate a covariance matrix and return every partial derivative of [`wavelength_um`].
/// # Usage
/// Measured arguments keep the units and order of [`wavelength_um`].
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope; see the errors of [`wavelength_um`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{optical::wavelength_um_propagate, uncertain::Measured};
/// let result = wavelength_um_propagate([1.0], [0.0; 1], None).unwrap();
/// ```
/// # See also
/// [`wavelength_um`], [`crate::uncertain::Measured`].
pub fn wavelength_um_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    wavelength_um_uncertain(values, std_dev, correlation, true)
}
fn wavelength_um_uncertain<T: Float>(
    v: [T; 1],
    u: [T; 1],
    r: Option<[[T; 1]; 1]>,
    full: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let l = inputs(u, ["energy_ev"], r)?;
    let value = wavelength_um(v[0])?;
    let x = v.map(Float::to_f64);

    let warning = limits(x, u.map(Float::to_f64), ["energy_ev"], [true]);

    Ok(finish(value, [-HC / x[0] / x[0]], u, &l, warning, full)?)
}

/// Propagate independent measured inputs through [`wavenumber_per_cm`].
/// # Usage
/// Measured arguments keep the units and order of [`wavenumber_per_cm`].
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope; see the errors of [`wavenumber_per_cm`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{optical::wavenumber_per_cm_u, uncertain::Measured};
/// let result = wavenumber_per_cm_u(Measured::exact(1.0_f64)).unwrap();
/// ```
/// # See also
/// [`wavenumber_per_cm`], [`crate::uncertain::Measured`].
pub fn wavenumber_per_cm_u<T: Float>(
    lambda_um: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(crate::uncertain::measured!(wavenumber_per_cm_uncertain, lambda_um)?.output)
}
/// Propagate a covariance matrix and return every partial derivative of [`wavenumber_per_cm`].
/// # Usage
/// Measured arguments keep the units and order of [`wavenumber_per_cm`].
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope; see the errors of [`wavenumber_per_cm`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{optical::wavenumber_per_cm_propagate, uncertain::Measured};
/// let result = wavenumber_per_cm_propagate([1.0], [0.0; 1], None).unwrap();
/// ```
/// # See also
/// [`wavenumber_per_cm`], [`crate::uncertain::Measured`].
pub fn wavenumber_per_cm_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    wavenumber_per_cm_uncertain(values, std_dev, correlation, true)
}
fn wavenumber_per_cm_uncertain<T: Float>(
    v: [T; 1],
    u: [T; 1],
    r: Option<[[T; 1]; 1]>,
    full: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let l = inputs(u, ["lambda_um"], r)?;
    let value = wavenumber_per_cm(v[0])?;
    let x = v.map(Float::to_f64);

    let warning = limits(x, u.map(Float::to_f64), ["lambda_um"], [true]);

    Ok(finish(
        value,
        [-10_000.0 / x[0] / x[0]],
        u,
        &l,
        warning,
        full,
    )?)
}

/// Propagate independent measured inputs through [`wavelength_from_wavenumber_um`].
/// # Usage
/// Measured arguments keep the units and order of [`wavelength_from_wavenumber_um`].
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope; see the errors of [`wavelength_from_wavenumber_um`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{optical::wavelength_from_wavenumber_um_u, uncertain::Measured};
/// let result = wavelength_from_wavenumber_um_u(Measured::exact(1.0_f64)).unwrap();
/// ```
/// # See also
/// [`wavelength_from_wavenumber_um`], [`crate::uncertain::Measured`].
pub fn wavelength_from_wavenumber_um_u<T: Float>(
    wavenumber_per_cm: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(
        crate::uncertain::measured!(wavelength_from_wavenumber_um_uncertain, wavenumber_per_cm)?
            .output,
    )
}
/// Propagate a covariance matrix and return every partial derivative of [`wavelength_from_wavenumber_um`].
/// # Usage
/// Measured arguments keep the units and order of [`wavelength_from_wavenumber_um`].
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope; see the errors of [`wavelength_from_wavenumber_um`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{optical::wavelength_from_wavenumber_um_propagate, uncertain::Measured};
/// let result = wavelength_from_wavenumber_um_propagate([1.0], [0.0; 1], None).unwrap();
/// ```
/// # See also
/// [`wavelength_from_wavenumber_um`], [`crate::uncertain::Measured`].
pub fn wavelength_from_wavenumber_um_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    wavelength_from_wavenumber_um_uncertain(values, std_dev, correlation, true)
}
fn wavelength_from_wavenumber_um_uncertain<T: Float>(
    v: [T; 1],
    u: [T; 1],
    r: Option<[[T; 1]; 1]>,
    full: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let l = inputs(u, ["wavenumber_per_cm"], r)?;
    let value = wavelength_from_wavenumber_um(v[0])?;
    let x = v.map(Float::to_f64);

    let warning = limits(x, u.map(Float::to_f64), ["wavenumber_per_cm"], [true]);

    Ok(finish(
        value,
        [-10_000.0 / x[0] / x[0]],
        u,
        &l,
        warning,
        full,
    )?)
}

/// Propagate independent measured inputs through [`frequency_thz`].
/// # Usage
/// Measured arguments keep the units and order of [`frequency_thz`].
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope; see the errors of [`frequency_thz`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{optical::frequency_thz_u, uncertain::Measured};
/// let result = frequency_thz_u(Measured::exact(1.0_f64)).unwrap();
/// ```
/// # See also
/// [`frequency_thz`], [`crate::uncertain::Measured`].
pub fn frequency_thz_u<T: Float>(lambda_um: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    Ok(crate::uncertain::measured!(frequency_thz_uncertain, lambda_um)?.output)
}
/// Propagate a covariance matrix and return every partial derivative of [`frequency_thz`].
/// # Usage
/// Measured arguments keep the units and order of [`frequency_thz`].
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope; see the errors of [`frequency_thz`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{optical::frequency_thz_propagate, uncertain::Measured};
/// let result = frequency_thz_propagate([1.0], [0.0; 1], None).unwrap();
/// ```
/// # See also
/// [`frequency_thz`], [`crate::uncertain::Measured`].
pub fn frequency_thz_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    frequency_thz_uncertain(values, std_dev, correlation, true)
}
fn frequency_thz_uncertain<T: Float>(
    v: [T; 1],
    u: [T; 1],
    r: Option<[[T; 1]; 1]>,
    full: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let l = inputs(u, ["lambda_um"], r)?;
    let value = frequency_thz(v[0])?;
    let x = v.map(Float::to_f64);

    let warning = limits(x, u.map(Float::to_f64), ["lambda_um"], [true]);

    Ok(finish(
        value,
        [-C_UM_THZ / x[0] / x[0]],
        u,
        &l,
        warning,
        full,
    )?)
}

/// Propagate independent measured inputs through [`wavelength_from_frequency_um`].
/// # Usage
/// Measured arguments keep the units and order of [`wavelength_from_frequency_um`].
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope; see the errors of [`wavelength_from_frequency_um`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{optical::wavelength_from_frequency_um_u, uncertain::Measured};
/// let result = wavelength_from_frequency_um_u(Measured::exact(1.0_f64)).unwrap();
/// ```
/// # See also
/// [`wavelength_from_frequency_um`], [`crate::uncertain::Measured`].
pub fn wavelength_from_frequency_um_u<T: Float>(
    frequency_thz: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(crate::uncertain::measured!(wavelength_from_frequency_um_uncertain, frequency_thz)?.output)
}
/// Propagate a covariance matrix and return every partial derivative of [`wavelength_from_frequency_um`].
/// # Usage
/// Measured arguments keep the units and order of [`wavelength_from_frequency_um`].
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope; see the errors of [`wavelength_from_frequency_um`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{optical::wavelength_from_frequency_um_propagate, uncertain::Measured};
/// let result = wavelength_from_frequency_um_propagate([1.0], [0.0; 1], None).unwrap();
/// ```
/// # See also
/// [`wavelength_from_frequency_um`], [`crate::uncertain::Measured`].
pub fn wavelength_from_frequency_um_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    wavelength_from_frequency_um_uncertain(values, std_dev, correlation, true)
}
fn wavelength_from_frequency_um_uncertain<T: Float>(
    v: [T; 1],
    u: [T; 1],
    r: Option<[[T; 1]; 1]>,
    full: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let l = inputs(u, ["frequency_thz"], r)?;
    let value = wavelength_from_frequency_um(v[0])?;
    let x = v.map(Float::to_f64);

    let warning = limits(x, u.map(Float::to_f64), ["frequency_thz"], [true]);

    Ok(finish(
        value,
        [-C_UM_THZ / x[0] / x[0]],
        u,
        &l,
        warning,
        full,
    )?)
}

use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError, finish, inputs, limits};

/// Propagate a measured complex permittivity through [`nk_from_permittivity`].
///
/// The real and imaginary parts of `eps` are two measured inputs, in that order. The outputs are
/// `n` (real field) and `k` (imaginary field), each with its own standard deviation and gradient.
///
/// # Usage
///
/// Measured arguments keep the units of [`nk_from_permittivity`].
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does (wrapped in
/// [`UncertainError`]), an invalid standard deviation, or an unavailable slope at `eps = 0`, where
/// the square root has no finite derivative.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::{Complex, optical::nk_from_permittivity_u, uncertain::Measured};
/// let eps = Complex { re: Measured::exact(-4.0_f64), im: Measured::exact(0.0_f64) };
/// let result = nk_from_permittivity_u(eps).unwrap();
/// assert_eq!(result.im.unwrap().value, 2.0);
/// ```
///
/// # See also
///
/// [`nk_from_permittivity`], [`nk_from_permittivity_propagate`], [`crate::uncertain::Measured`].
pub fn nk_from_permittivity_u<T: Float>(
    eps: Complex<Measured<T>>,
) -> Result<ComplexFields<Field<T>>, UncertainError> {
    let result = nk_from_permittivity_uncertain(
        [eps.re.value(), eps.im.value()],
        [eps.re.std_dev(), eps.im.std_dev()],
        None,
        false,
    )?;
    Ok(ComplexFields {
        re: result.re.map(|p| p.output),
        im: result.im.map(|p| p.output),
    })
}
/// Propagate a covariance matrix and return every partial derivative of [`nk_from_permittivity`].
///
/// The order of `values` and `std_dev` is `[eps.re, eps.im]`.
///
/// # Usage
///
/// Measured arguments keep the units of [`nk_from_permittivity`].
///
/// # Errors
///
/// Returns the errors of [`nk_from_permittivity_u`].
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::optical::nk_from_permittivity_propagate;
/// let result = nk_from_permittivity_propagate([-4.0_f64, 0.5], [0.0; 2], None).unwrap();
/// ```
///
/// # See also
///
/// [`nk_from_permittivity`], [`nk_from_permittivity_u`].
pub fn nk_from_permittivity_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<ComplexFields<Result<Propagated<T, 2>, Unavailable>>, UncertainError> {
    nk_from_permittivity_uncertain(values, std_dev, correlation, true)
}
fn nk_from_permittivity_uncertain<T: Float>(
    v: [T; 2],
    u: [T; 2],
    r: Option<[[T; 2]; 2]>,
    full: bool,
) -> Result<ComplexFields<Result<Propagated<T, 2>, Unavailable>>, UncertainError> {
    let l = inputs(u, ["eps.re", "eps.im"], r)?;
    let value = nk_from_permittivity(Complex::new(v[0], v[1]))?;
    let x = v.map(Float::to_f64);
    let warning = limits(x, u.map(Float::to_f64), ["eps.re", "eps.im"], [false, true]);
    // n + i k = sqrt(eps) with n^2 - k^2 = eps.re and 2 n k = eps.im. Implicit differentiation
    // gives the Jacobian [[n, -k], [k, n]] / (2 m) with m = |eps|, which holds on both branches.
    // At eps = 0 the Jacobian is unbounded, so both slopes are marked infinite (unavailable).
    // The slopes are computed in f64 from the nominal inputs and rounded once in `finish`, so
    // the f32 and f64 paths agree to the last bit.
    let m = <f64 as Float>::hypot(x[0], x[1]);
    let (gn, gk) = if m <= 0.0 {
        ([f64::INFINITY; 2], [f64::INFINITY; 2])
    } else {
        let root = nk_from_permittivity(Complex::new(x[0], x[1]))?;
        let d = 2.0 * m;
        (
            [root.re / d, root.im / d],
            [-root.im / d, root.re / d],
        )
    };
    let result = ComplexFields {
        re: finish(value.re, gn, u, &l, warning, full),
        im: finish(value.im, gk, u, &l, warning, full),
    };
    if result.re.is_err() && result.im.is_err() {
        return Err(crate::uncertain::unavailable("all output slopes are unavailable").into());
    }
    Ok(result)
}
/// Propagate independent measured inputs through [`permittivity_from_nk`].
/// # Usage
/// Measured arguments keep the units and order of [`permittivity_from_nk`].
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope; see the errors of [`permittivity_from_nk`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{optical::permittivity_from_nk_u, uncertain::Measured};
/// let result = permittivity_from_nk_u(Measured::exact(1.5_f64), Measured::exact(0.1_f64)).unwrap();
/// ```
/// # See also
/// [`permittivity_from_nk`], [`crate::uncertain::Measured`].
pub fn permittivity_from_nk_u<T: Float>(
    n: Measured<T>,
    k: Measured<T>,
) -> Result<ComplexFields<Field<T>>, UncertainError> {
    let result = crate::uncertain::measured!(permittivity_from_nk_uncertain, n, k)?;
    Ok(ComplexFields {
        re: result.re.map(|p| p.output),
        im: result.im.map(|p| p.output),
    })
}
/// Propagate a covariance matrix and return every partial derivative of [`permittivity_from_nk`].
/// # Usage
/// Measured arguments keep the units and order of [`permittivity_from_nk`].
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope; see the errors of [`permittivity_from_nk`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{optical::permittivity_from_nk_propagate, uncertain::Measured};
/// let result = permittivity_from_nk_propagate([1.5, 0.1], [0.0; 2], None).unwrap();
/// ```
/// # See also
/// [`permittivity_from_nk`], [`crate::uncertain::Measured`].
pub fn permittivity_from_nk_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<ComplexFields<Result<Propagated<T, 2>, Unavailable>>, UncertainError> {
    permittivity_from_nk_uncertain(values, std_dev, correlation, true)
}
fn permittivity_from_nk_uncertain<T: Float>(
    v: [T; 2],
    u: [T; 2],
    r: Option<[[T; 2]; 2]>,
    full: bool,
) -> Result<ComplexFields<Result<Propagated<T, 2>, Unavailable>>, UncertainError> {
    let l = inputs(u, ["n", "k"], r)?;
    let value = permittivity_from_nk(v[0], v[1])?;
    let x = v.map(Float::to_f64);
    let warning = limits(x, u.map(Float::to_f64), ["n", "k"], [true, true]);
    let gradients = [[2.0 * x[0], -2.0 * x[1]], [2.0 * x[1], 2.0 * x[0]]];
    let result = ComplexFields {
        re: finish(value.re, gradients[0], u, &l, warning, full),
        im: finish(value.im, gradients[1], u, &l, warning, full),
    };
    if result.re.is_err() && result.im.is_err() {
        return Err(crate::uncertain::unavailable("all output slopes are unavailable").into());
    }
    Ok(result)
}

use crate::uncertain::{ComplexFields, Field, Unavailable};

/// Propagate independent measured inputs through [`nk_from_permittivity`].
/// # Usage
/// Measured arguments are the real and imaginary parts of `eps`, in the order of [`nk_from_permittivity`].
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope at the singular origin; see the errors of [`nk_from_permittivity`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{optical::nk_from_permittivity_u, uncertain::Measured};
/// let result = nk_from_permittivity_u(Measured::exact(0.0_f64), Measured::exact(2.0_f64)).unwrap();
/// ```
/// # See also
/// [`nk_from_permittivity`], [`crate::uncertain::Measured`].
pub fn nk_from_permittivity_u<T: Float>(
    re: Measured<T>,
    im: Measured<T>,
) -> Result<ComplexFields<Field<T>>, UncertainError> {
    let result = crate::uncertain::measured!(nk_from_permittivity_uncertain, re, im)?;
    Ok(ComplexFields {
        re: result.re.map(|p| p.output),
        im: result.im.map(|p| p.output),
    })
}
/// Propagate a covariance matrix and return every partial derivative of [`nk_from_permittivity`].
/// # Usage
/// Values and standard deviations are `[eps.re, eps.im]`. The output `re` is `n` and `im` is `k`.
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope at the singular origin; see the errors of [`nk_from_permittivity`].
/// # Examples
/// ```
/// use ricemath_materials_optical::optical::nk_from_permittivity_propagate;
/// let result = nk_from_permittivity_propagate([0.0_f64, 2.0], [0.0; 2], None).unwrap();
/// ```
/// # See also
/// [`nk_from_permittivity`], [`crate::uncertain::Measured`].
pub fn nk_from_permittivity_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<ComplexFields<Result<Propagated<T, 2>, Unavailable>>, UncertainError> {
    nk_from_permittivity_uncertain(values, std_dev, correlation, true)
}
fn nk_from_permittivity_uncertain<T: Float>(
    v: [T; 2],
    u: [T; 2],
    r: Option<[[T; 2]; 2]>,
    full: bool,
) -> Result<ComplexFields<Result<Propagated<T, 2>, Unavailable>>, UncertainError> {
    let l = inputs(u, ["eps.re", "eps.im"], r)?;
    let value = nk_from_permittivity(Complex::new(v[0], v[1]))?;
    let x = v.map(Float::to_f64);
    let warning = limits(x, u.map(Float::to_f64), ["eps.re", "eps.im"], [false, true]);
    // The root is smooth for eps.im > 0, so the seam eps.re = 0 needs no side choice.
    // dz/d(eps) = 1/(2 z); the origin has no finite slope and gives infinite entries.
    let m = libm::hypot(x[0], x[1]);
    // Slopes use the root in f64 at the same nominal inputs, so f32 rounds only once at the end.
    let wide = nk_from_permittivity(Complex::new(x[0], x[1]))?;
    let (n, k) = (wide.re, wide.im);
    let s = if m > 0.0 {
        1.0 / (2.0 * m)
    } else {
        f64::INFINITY
    };
    let gradients = [[n * s, k * s], [-k * s, n * s]];
    let result = ComplexFields {
        re: finish(value.re, gradients[0], u, &l, warning, full),
        im: finish(value.im, gradients[1], u, &l, warning, full),
    };
    if result.re.is_err() && result.im.is_err() {
        return Err(crate::uncertain::unavailable("all output slopes are unavailable").into());
    }
    Ok(result)
}
