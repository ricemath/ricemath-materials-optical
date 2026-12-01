//! The Cauchy, Conrady and Herzberger models: refractiveindex.info formulas 5 and 7, and the
//! Conrady formula.
//!
//! Status: implemented. Tests: `tests/cauchy.rs`; spec: `spec/cauchy.yaml`.
//!
//! Items to write (keep the signatures exactly; the spec file holds the formulas, the input rules,
//! the citations and the routes):
//!
//! ```text
//! pub fn cauchy<T: Float>(lambda: T, a: T, terms: &[[T; 2]]) -> Result<T, Error>
//! pub fn conrady<T: Float>(lambda: T, a: T, b: T, c: T) -> Result<T, Error>
//! pub fn herzberger<T: Float>(lambda: T, c: &[T; 6]) -> Result<T, Error>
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
//! cauchy: formula 5, n = a + sum c_i lambda^p_i over the terms [c_i, p_i]. Rules: lambda P, a F,
//! terms [F, F]. Method: n = a; per term n = n + c * lambda.powf(p).
//!
//! conrady: n = a + b / lambda + c / lambda^3.5. Rules: lambda P, a F, b F, c F. Method: (a + b /
//! lambda) + c / lambda.powf(T::from_f64(3.5)).
//!
//! herzberger: formula 7, n = C1 + C2 L + C3 L^2 + C4 lambda^2 + C5 lambda^4 + C6 lambda^6 with L =
//! 1 / (lambda^2 - 0.028) (lambda in um). Rules: lambda P, each of c F (name "c"). Method: d =
//! lambda.fma(lambda, -T::from_f64(0.028)); d = 0 is NoValue; L = 1 / d; l2 = lambda * lambda; n =
//! c1 + c2 * L; n = n + (c3 * L) * L; n = n + c4 * l2; n = n + (c5 * l2) * l2; n = n + ((c6 * l2) *
//! l2) * l2.
//!
//! All three: a result n that is not finite or not greater than 0 is NoValue.
//! ```
//!
//! Errors and values: `crate::error::no_value(reason)` and `crate::error::finite(v)` give
//! `Error::NoValue`. Copy the docs and tests of `crate::sellmeier` (seed): each public item has a
//! doc comment with the formula, the rules and an `# Errors` section.

use crate::error::{Error, Rule, check, check_rows, finite, no_value};
use crate::float::Float;

const AT_POLE: &str = "the wavelength is at the pole of the model";
const NOT_POSITIVE: &str = "n is not greater than 0: no refractive index";

/// `n` when it is finite and greater than 0, else [`Error::NoValue`].
fn positive_index<T: Float>(n: T) -> Result<T, Error> {
    let n = finite(n)?;
    if n > T::ZERO {
        Ok(n)
    } else {
        Err(no_value(NOT_POSITIVE))
    }
}

/// The refractive index of the Cauchy power series, refractiveindex.info formula 5:
/// `n = a + sum c_i lambda^p_i` over the terms `[c_i, p_i]`.
///
/// Rules: `lambda` P (finite, greater than 0), `a` F (finite), each term `c` F and `p` F.
/// The terms are added in their order, starting from `a`.
///
/// ```
/// use ricemath_materials_optical::cauchy::cauchy;
/// // Test numbers: n = 1.5 + 0.25 * 2^-2.
/// let n = cauchy(2.0_f64, 1.5, &[[0.25, -2.0]]).unwrap();
/// assert!((n - 1.5625).abs() <= 4.0 * f64::EPSILON);
/// ```
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first argument that breaks its rule
/// (`terms` for a term); [`Error::NoValue`] when `n` is not finite or not greater than 0.
///
/// # Usage
///
/// Use for refractiveindex.info formula 5 (power series in `lambda`). `lambda` is in the
/// unit of the coefficients.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::cauchy::cauchy;
/// // Test numbers: no terms, so n = a.
/// assert_eq!(cauchy(1.0_f64, 1.5, &[]).unwrap().to_bits(), 1.5_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`conrady`]: the Conrady formula.
/// - [`herzberger`]: formula 7.
pub fn cauchy<T: Float>(lambda: T, a: T, terms: &[[T; 2]]) -> Result<T, Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    let a = check("a", a, Rule::Finite)?;
    check_rows("terms", terms, [Rule::Finite, Rule::Finite])?;
    let mut n = a;
    for &[c, p] in terms {
        n = n + c * lambda.powf(p);
    }
    positive_index(n)
}

/// The refractive index of the Conrady formula: `n = a + b / lambda + c / lambda^3.5`.
///
/// Rules: `lambda` P (finite, greater than 0), `a`, `b` and `c` F (finite).
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first argument that breaks its rule;
/// [`Error::NoValue`] when `n` is not finite or not greater than 0.
///
/// # Usage
///
/// Use for glass data given as the three Conrady coefficients. `lambda` is in micrometres.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::cauchy::conrady;
/// // Test numbers: b = c = 0, so n = a.
/// let n = conrady(1.0_f64, 1.5, 0.0, 0.0).unwrap();
/// assert!((n - 1.5).abs() <= 4.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// - [`cauchy`]: the general power series.
/// - [`herzberger`]: formula 7.
pub fn conrady<T: Float>(lambda: T, a: T, b: T, c: T) -> Result<T, Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    let a = check("a", a, Rule::Finite)?;
    let b = check("b", b, Rule::Finite)?;
    let c = check("c", c, Rule::Finite)?;
    positive_index((a + b / lambda) + c / lambda.powf(T::from_f64(3.5)))
}

/// The refractive index of the Herzberger formula, refractiveindex.info formula 7:
/// `n = C1 + C2 L + C3 L^2 + C4 lambda^2 + C5 lambda^4 + C6 lambda^6` with
/// `L = 1 / (lambda^2 - 0.028)`, `lambda` in micrometres and `c = [C1, ..., C6]`.
///
/// Rules: `lambda` P (finite, greater than 0), each of `c` F (finite). The denominator is
/// `fma(lambda, lambda, -0.028)` (one rounding).
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first argument that breaks its rule;
/// [`Error::NoValue`] when the denominator of `L` is 0, or when `n` is not finite or not
/// greater than 0.
///
/// # Usage
///
/// Use for formula 7 coefficients. `lambda` is in micrometres.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::cauchy::herzberger;
/// // Test numbers: only C1 is not zero, so n = C1.
/// let n = herzberger(1.0_f64, &[1.5, 0.0, 0.0, 0.0, 0.0, 0.0]).unwrap();
/// assert!((n - 1.5).abs() <= 4.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// - [`cauchy`]: formula 5.
/// - [`conrady`]: the Conrady formula.
pub fn herzberger<T: Float>(lambda: T, c: &[T; 6]) -> Result<T, Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    for &v in c {
        check("c", v, Rule::Finite)?;
    }
    let &[c1, c2, c3, c4, c5, c6] = c;
    let d = lambda.fma(lambda, -T::from_f64(0.028));
    if d.abs() <= T::ZERO {
        return Err(no_value(AT_POLE));
    }
    let recip = T::ONE / d;
    let l2 = lambda * lambda;
    let mut n = c1 + c2 * recip;
    n = n + (c3 * recip) * recip;
    n = n + c4 * l2;
    n = n + (c5 * l2) * l2;
    n = n + ((c6 * l2) * l2) * l2;
    positive_index(n)
}

#[cfg(test)]
mod tests {
    use super::positive_index;
    use crate::Error;

    #[test]
    fn only_a_finite_positive_value_is_an_index() {
        assert_eq!(positive_index(1.5_f64), Ok(1.5));
        for v in [0.0_f32, -1.0, f32::INFINITY, f32::NAN] {
            assert!(matches!(positive_index(v), Err(Error::NoValue { .. })));
        }
    }
}
