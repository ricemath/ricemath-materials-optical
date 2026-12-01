//! Conversions: n and k from the permittivity and back, the absorption coefficient, photon energy
//! and wavelength.
//!
//! Status: planned. Row `NK-AND-ENERGY-CONVERSIONS` writes this module and its test file
//! `tests/optical.rs`, and sets `status: implemented` in `spec/optical.yaml`. Nothing else is in
//! this file yet.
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
