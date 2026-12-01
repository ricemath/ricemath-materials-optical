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

const HC: f64 = 1.239_841_984_332_002_5;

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

/// The permittivity `eps = (n + i k)^2`, with real part `(n - k) * (n + k)`
/// and imaginary part `(2 * n) * k`.
///
/// Rules: `n` and then `k` must be finite and nonnegative.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument that breaks its rule;
/// [`Error::NoValue`] if either result component is not finite.
pub fn permittivity_from_nk<T: Float>(n: T, k: T) -> Result<Complex<T>, Error> {
    let n = check("n", n, Rule::NonNegative)?;
    let k = check("k", k, Rule::NonNegative)?;
    let re = finite((n - k) * (n + k))?;
    let im = finite((T::TWO * n) * k)?;
    Ok(Complex::new(re, im))
}

/// The absorption coefficient `alpha = 4 pi k / lambda`, in the inverse unit of `lambda`.
///
/// Rules: `k` finite and nonnegative, then `lambda` finite and greater than zero.
/// The products and division are evaluated from left to right.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument that breaks its rule;
/// [`Error::NoValue`] if the result is not finite.
pub fn absorption_coefficient<T: Float>(k: T, lambda: T) -> Result<T, Error> {
    let k = check("k", k, Rule::NonNegative)?;
    let lambda = check("lambda", lambda, Rule::Positive)?;
    finite(T::from_f64(4.0) * T::PI * k / lambda)
}

/// The photon energy in eV, `E = HC / lambda_um`, where `HC` is `h c / e` in eV um.
///
/// Rule: `lambda_um` must be finite and greater than zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `lambda_um` breaks its rule;
/// [`Error::NoValue`] if the result is not finite.
pub fn photon_energy_ev<T: Float>(lambda_um: T) -> Result<T, Error> {
    let lambda_um = check("lambda_um", lambda_um, Rule::Positive)?;
    finite(T::from_f64(HC) / lambda_um)
}

/// The wavelength in um, `lambda = HC / energy_ev`, where `HC` is `h c / e` in eV um.
///
/// Rule: `energy_ev` must be finite and greater than zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `energy_ev` breaks its rule;
/// [`Error::NoValue`] if the result is not finite.
pub fn wavelength_um<T: Float>(energy_ev: T) -> Result<T, Error> {
    let energy_ev = check("energy_ev", energy_ev, Rule::Positive)?;
    finite(T::from_f64(HC) / energy_ev)
}
