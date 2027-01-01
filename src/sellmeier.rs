//! The Sellmeier models: refractiveindex.info formulas 1 and 2, and the first two derivatives
//! of formula 1.
//!
//! The specification is in `spec/sellmeier.yaml` and the tests are in `tests/sellmeier.rs`.
//! This module is the model for the float rows: the input rules, the stable
//! forms, the docs and the tests.
//!
//! - Formula 1: `n^2 = 1 + a + sum b_i lambda^2 / (lambda^2 - c_i^2)`, the terms `[b_i, c_i]`
//!   with the resonance wavelength `c_i` in the unit of `lambda`.
//! - Formula 2: `n^2 = 1 + a + sum b_i lambda^2 / (lambda^2 - c_i)`, with `c_i` in the
//!   square of the unit of `lambda`.
//!
//! The unit of `lambda` is the unit of the coefficients: micrometres for the coefficients of
//! refractiveindex.info and of `crate::materials`. In the files of refractiveindex.info the
//! constant `a` is the coefficient `C1` and the terms are `[C2, C3]`, `[C4, C5]`, ...
//!
//! Every function checks its arguments in the order of the signature with the rules of
//! design point G4: `lambda` P (finite, greater than 0), `a` F (finite), each
//! term `[b, c]`: `b` F; `c` N (formula 1) or F (formula 2). The error of a term names the
//! slice `terms`. Then it sums the terms in their order, starting from `1 + a`:
//!
//! - formula 1, stable form (design point G6): `q = (lambda / (lambda - c)) * (lambda /
//!   (lambda + c))`, `s = s + b * q`. Near a resonance `lambda - c` is exact (Sterbenz), so
//!   `q` keeps its relative accuracy where the plain form `lambda^2 - c^2` cancels; no
//!   intermediate value overflows for a large `lambda`.
//! - formula 2: `q = (lambda * lambda) / fma(lambda, lambda, -c)`, `s = s + b * q`: the
//!   fused multiply-add rounds `lambda^2 - c` once.
//!
//! A term at its pole (`lambda - c = 0`, or `fma(lambda, lambda, -c) = 0`) is
//! `Error::NoValue`. A sum `s = n^2` that is not finite, or not greater than 0 (inside an
//! absorption band the model has no real index), is `Error::NoValue`. Then `n = sqrt(s)`.
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/sellmeier.yaml` | `sellmeier`, `sellmeier2`, `sellmeier_derivatives` | `values.tsv sellmeier`, ... |

use crate::error::{Error, Rule, check, check_rows, finite, no_value};
use crate::float::Float;

const AT_POLE: &str = "the wavelength is at a resonance of the model";
const NOT_POSITIVE: &str = "n^2 is not greater than 0: no real refractive index";

/// `n = sqrt(s)` when `s` is finite and greater than 0, else the [`Error::NoValue`] of the
/// module doc.
fn index_from_square<T: Float>(s: T) -> Result<T, Error> {
    let s = finite(s)?;
    if s > T::ZERO {
        Ok(s.sqrt())
    } else {
        Err(no_value(NOT_POSITIVE))
    }
}

/// The checks of formula 1 and its derivatives, in the order of the signature.
fn check_formula1<T: Float>(lambda: T, a: T, terms: &[[T; 2]]) -> Result<(T, T), Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    let a = check("a", a, Rule::Finite)?;
    check_rows("terms", terms, [Rule::Finite, Rule::NonNegative])?;
    Ok((lambda, a))
}

/// `lambda / (lambda - c)` and `lambda / (lambda + c)`, or the [`Error::NoValue`] of a pole.
fn factors<T: Float>(lambda: T, c: T) -> Result<(T, T), Error> {
    let below = lambda - c;
    if below.abs() > T::ZERO {
        Ok((lambda / below, lambda / (lambda + c)))
    } else {
        Err(no_value(AT_POLE))
    }
}

/// Tells you the refractive index of a glass or crystal at one wavelength, when you have its
/// Sellmeier numbers. Use it for materials that publish Sellmeier fits.
///
/// The refractive index `n` of the Sellmeier model, refractiveindex.info formula 1:
/// `n^2 = 1 + a + sum b_i lambda^2 / (lambda^2 - c_i^2)` over the terms `[b_i, c_i]`.
///
/// # Usage
///
/// Use for formula 1 coefficients; use [`sellmeier2`] for squared resonances,
/// or [`sellmeier_derivatives`] when wavelength derivatives are also needed.
/// `lambda` must be finite and positive, in the unit of `c` (micrometres for
/// refractiveindex.info). `a` and each `b` are finite, dimensionless coefficients;
/// each `c` is finite and nonnegative. Do not mix nanometres with micrometres
/// or evaluate at a resonance, even for a zero-strength term.
/// Coefficients and arithmetic use the caller's number type, `f32` or `f64`;
/// prefer `f64` near resonances.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `lambda` is nonfinite or nonpositive, `a` or a `b`
/// is nonfinite, or a `c` is nonfinite or negative. Checks follow signature order;
/// a bad coefficient names `terms`.
/// [`Error::NoValue`] at `lambda = c` for any term, or if the computed `n^2`
/// is nonfinite or nonpositive (no real index).
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::sellmeier;
/// // Test numbers: a glass-like model with one term, n^2 = 1 + 1.25 * 4 / (4 - 1) at 2 um.
/// let n = sellmeier(2.0_f64, 0.0, &[[1.25, 1.0]]).unwrap();
/// assert!((n - (1.0_f64 + 5.0 / 3.0).sqrt()).abs() <= 4.0 * f64::EPSILON);
/// ```
///
/// # How it fits
///
/// Use [`sellmeier2`] when the database lists formula 2, which has
/// squared resonances. Use [`sellmeier_derivatives`]
/// when you also need the slope. [`evaluate`](crate::formula::evaluate) calls this function for
/// formula 1. Background: [Sellmeier equation](https://en.wikipedia.org/wiki/Sellmeier_equation).
///
/// # See also
///
/// - [`sellmeier2`]: formula 2, with squared resonance coefficients.
/// - [`sellmeier_derivatives`]: formula 1 index and its first two derivatives.
///
/// # References
///
/// - Method: `docs/methods/sellmeier.md#sellmeier`.
/// - Sources: `riidocs` (2014), formula, locator Formulas 1 and 2, page 1, read via; `riidocs` (2014), see-also, locator missing, not read.
pub fn sellmeier<T: Float>(lambda: T, a: T, terms: &[[T; 2]]) -> Result<T, Error> {
    let (lambda, a) = check_formula1(lambda, a, terms)?;
    let mut s = T::ONE + a;
    for &[b, c] in terms {
        let (u, v) = factors(lambda, c)?;
        s = s + b * (u * v);
    }
    index_from_square(s)
}

/// Tells you the refractive index at one wavelength for the second Sellmeier form. Use it when
/// the database lists formula 2 for the material.
///
/// The refractive index `n` of the Sellmeier model, refractiveindex.info formula 2:
/// `n^2 = 1 + a + sum b_i lambda^2 / (lambda^2 - c_i)` over the terms `[b_i, c_i]`.
///
/// # Usage
///
/// Use for formula 2 coefficients; use [`sellmeier`] when `c` contains resonance
/// wavelengths rather than their squares. `lambda` must be finite and positive;
/// `a`, each `b`, and each `c` must be finite, with either sign permitted.
/// `a` and `b` are dimensionless; `c` has the square of the wavelength unit
/// (micrometres squared for refractiveindex.info). Do not pass unsquared formula 1
/// resonances or evaluate where the denominator vanishes, even for a zero term.
/// Both `f32` and `f64` are supported; prefer `f64` near resonances.
/// The denominator is `fma(lambda, lambda, -c)` (one rounding).
///
/// # Errors
///
/// [`Error::InvalidInput`] if `lambda` is nonfinite or nonpositive, or `a`, a `b`,
/// or a `c` is nonfinite. Checks follow signature order; a bad coefficient names
/// `terms`. Negative `c` is permitted.
/// [`Error::NoValue`] if a term's `fma(lambda, lambda, -c)` denominator is zero,
/// or if the computed `n^2` is nonfinite or nonpositive (no real index).
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::sellmeier2;
/// // Test numbers: lambda = 2 um, squared resonance c = 1 um^2.
/// let n = sellmeier2(2.0_f64, 0.0, &[[1.25, 1.0]]).unwrap();
/// assert!((n - (1.0_f64 + 5.0 / 3.0).sqrt()).abs() <= 4.0 * f64::EPSILON);
/// ```
///
/// # How it fits
///
/// Use [`sellmeier`] when `c` is the resonance wavelength itself.
/// [`evaluate`](crate::formula::evaluate) picks this function for formula 2. Background:
/// [Sellmeier equation](https://en.wikipedia.org/wiki/Sellmeier_equation).
///
/// # See also
///
/// - [`sellmeier`]: formula 1, with resonance wavelengths instead of squares.
/// - [`sellmeier_derivatives`]: derivatives of formula 1; convert coefficients first.
///
/// # References
///
/// - Method: `docs/methods/sellmeier.md#sellmeier2`.
/// - Sources: `riidocs` (2014), formula, locator Formulas 1 and 2, page 1, read via; `riidocs` (2014), see-also, locator missing, not read.
pub fn sellmeier2<T: Float>(lambda: T, a: T, terms: &[[T; 2]]) -> Result<T, Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    let a = check("a", a, Rule::Finite)?;
    check_rows("terms", terms, [Rule::Finite, Rule::Finite])?;
    let square = lambda * lambda;
    let mut s = T::ONE + a;
    for &[b, c] in terms {
        let d = lambda.fma(lambda, -c);
        if d.abs() <= T::ZERO {
            return Err(no_value(AT_POLE));
        }
        s = s + b * (square / d);
    }
    index_from_square(s)
}

/// Tells you the refractive index and how fast it changes with the wavelength, in one call. Use
/// it when you need the index and its slope, for example for the group index.
///
/// The refractive index of formula 1 and its first two derivatives with respect to the
/// wavelength: `[n, dn/dlambda, d2n/dlambda2]` (the derivatives in the units of `1 /
/// lambda` and `1 / lambda^2`).
///
/// Rules: as [`sellmeier`]. Method (design point G6): with `u = lambda / (lambda - c)`,
/// `v = lambda / (lambda + c)`, `q = u v` and `w = (c / (lambda - c)) (c / (lambda + c))`
/// per term, `t = b w`, the sums are `s = 1 + a + sum b q` (`= n^2`, as in [`sellmeier`]),
/// `s1 = sum -(2 t q) / lambda` and `s2 = sum (2 t (3 q + w) q) / (lambda lambda)`; then
/// `n = sqrt(s)`, `n1 = s1 / (2 n)`, `n2 = (s2 - 2 n1 n1) / (2 n)`. The value `n` has the
/// same bits as the result of [`sellmeier`].
///
/// # Usage
///
/// Use when formula 1 dispersion needs `[n, dn/dlambda, d2n/dlambda2]`;
/// use [`sellmeier`] when only the index is needed. `lambda` is finite and positive;
/// `a` and each `b` are finite and dimensionless; each `c` is finite and nonnegative.
/// `lambda` and `c` share a unit (micrometres for refractiveindex.info), giving
/// derivatives in inverse micrometres and inverse micrometres squared in that case.
/// Do not supply squared formula 2 resonances or evaluate at `lambda = c`.
/// Both `f32` and `f64` are supported; prefer `f64` near resonances, where
/// derivatives can overflow even when the index is finite.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `lambda` is nonfinite or nonpositive, `a` or a `b`
/// is nonfinite, or a `c` is nonfinite or negative. Checks follow signature order;
/// a bad coefficient names `terms`.
/// [`Error::NoValue`] at any term's `lambda = c` (even for zero strength), if
/// `n^2` is nonfinite or nonpositive, or if either derivative is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::{sellmeier, sellmeier_derivatives};
/// let terms = [[0.7_f64, 0.07], [0.4, 0.12], [0.9, 9.9]];
/// let [n, dn, d2n] = sellmeier_derivatives(1.55, 0.0, &terms).unwrap();
/// assert_eq!(n.to_bits(), sellmeier(1.55, 0.0, &terms).unwrap().to_bits());
/// assert!(dn < 0.0); // normal dispersion between the resonances
/// assert!(d2n.is_finite());
/// ```
///
/// # How it fits
///
/// Pass `n` and `dn/dlambda` to [`group_index`](crate::derived::group_index). Pass `d2n/dlambda2`
/// to [`group_velocity_dispersion`](crate::derived::group_velocity_dispersion) or
/// [`dispersion_parameter`](crate::derived::dispersion_parameter). Background:
/// [derivative](https://en.wikipedia.org/wiki/Derivative).
///
/// # See also
///
/// - [`sellmeier`]: formula 1 index alone, with the same bits as the returned `n`.
/// - [`sellmeier2`]: index from formula 2, whose resonance coefficients are squared.
///
/// # References
///
/// - Method: `docs/methods/sellmeier.md#sellmeier_derivatives`.
/// - Sources: `riidocs` (2014), formula, locator Formulas 1 and 2, page 1, read via; `riidocs` (2014), see-also, locator missing, not read.
pub fn sellmeier_derivatives<T: Float>(lambda: T, a: T, terms: &[[T; 2]]) -> Result<[T; 3], Error> {
    let (lambda, a) = check_formula1(lambda, a, terms)?;
    let three = T::from_f64(3.0);
    let (mut s, mut s1, mut s2) = (T::ONE + a, T::ZERO, T::ZERO);
    for &[b, c] in terms {
        let (u, v) = factors(lambda, c)?;
        let q = u * v;
        let w = (c / (lambda - c)) * (c / (lambda + c));
        let t = b * w;
        s = s + b * q;
        s1 = s1 - T::TWO * t * q / lambda;
        s2 = s2 + T::TWO * t * (three * q + w) * q / (lambda * lambda);
    }
    let n = index_from_square(s)?;
    let n1 = finite(s1 / (T::TWO * n))?;
    let n2 = finite((s2 - T::TWO * n1 * n1) / (T::TWO * n))?;
    Ok([n, n1, n2])
}

#[rustfmt::skip]
#[path = "generated/sellmeier.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{sellmeier, sellmeier_derivatives, sellmeier2};
    use crate::Error;

    fn name<T>(r: Result<T, Error>) -> &'static str {
        match r.map(|_| ()) {
            Err(Error::InvalidInput { name, .. }) => name,
            Err(Error::NoValue { .. }) => "NoValue",
            Ok(()) => "none",
        }
    }

    #[test]
    fn input_rules_in_signature_order() {
        assert_eq!(
            name(sellmeier(f64::NAN, f64::NAN, &[[1.0, -1.0]])),
            "lambda"
        );
        assert_eq!(name(sellmeier(0.0_f32, 0.0, &[])), "lambda");
        assert_eq!(name(sellmeier(1.0, f64::INFINITY, &[[1.0, -1.0]])), "a");
        assert_eq!(name(sellmeier(1.0_f64, 0.0, &[[1.0, -1.0]])), "terms");
        assert_eq!(
            name(sellmeier(1.0_f64, 0.0, &[[1.0, 0.1], [f64::NAN, 0.1]])),
            "terms"
        );
        assert_eq!(name(sellmeier2(1.0_f64, 0.0, &[[1.0, -1.0]])), "none");
        assert_eq!(name(sellmeier2(1.0_f32, 0.0, &[[1.0, f32::NAN]])), "terms");
        assert_eq!(name(sellmeier_derivatives(-1.0_f64, 0.0, &[])), "lambda");
    }

    #[test]
    fn poles_and_bands_have_no_value() {
        assert_eq!(name(sellmeier(0.5_f64, 0.0, &[[1.0, 0.5]])), "NoValue");
        assert_eq!(name(sellmeier2(0.5_f64, 0.0, &[[1.0, 0.25]])), "NoValue");
        // Just above a strong resonance n^2 < 0: inside the band.
        assert_eq!(name(sellmeier(1.01_f64, 0.0, &[[-5.0, 1.0]])), "NoValue");
        assert_eq!(
            name(sellmeier_derivatives(1.0_f32, 0.0, &[[1.0, 1.0]])),
            "NoValue"
        );
        assert_eq!(name(sellmeier(1.0_f64, -1.0, &[])), "NoValue");
    }

    #[test]
    fn exact_values() {
        // No term: n = sqrt(1 + a); a term with c = 0 adds b exactly.
        assert_eq!(
            sellmeier(0.6_f64, 3.0, &[]).map(f64::to_bits),
            Ok(2.0_f64.to_bits())
        );
        assert_eq!(
            sellmeier(0.6_f32, 1.0, &[[1.0, 0.0]]).map(f32::to_bits),
            Ok(libm::sqrtf(3.0).to_bits())
        );
        assert_eq!(
            sellmeier2(2.0_f64, 0.0, &[[3.0, 0.0]]).map(f64::to_bits),
            Ok(2.0_f64.to_bits())
        );
        let d = sellmeier_derivatives(0.6_f64, 2.0, &[[1.0, 0.0]]).unwrap();
        assert_eq!(d.map(f64::to_bits), [2.0_f64, 0.0, 0.0].map(f64::to_bits));
    }
}
