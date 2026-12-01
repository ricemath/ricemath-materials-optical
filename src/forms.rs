//! The gas, retro and exotic models: refractiveindex.info formulas 6, 8 and 9.
//!
//! Status: implemented. Row `GAS-RETRO-EXOTIC` provides this module and `tests/forms.rs`,
//! with `status: implemented` in `spec/forms.yaml`.
//!
//! Items to write (keep the signatures exactly; the spec file holds the formulas, the input rules,
//! the citations and the routes):
//!
//! ```text
//! pub fn gas<T: Float>(lambda: T, a: T, terms: &[[T; 2]]) -> Result<T, Error>
//! pub fn retro<T: Float>(lambda: T, c: &[T; 4]) -> Result<T, Error>
//! pub fn exotic<T: Float>(lambda: T, c: &[T; 6]) -> Result<T, Error>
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
//! gas: formula 6, n = 1 + a + sum b_i / (c_i - lambda^-2) over the terms [b_i, c_i]. Rules: lambda
//! P, a F, terms [F, F]. Method: u = T::ONE / (lambda * lambda); m = a; per term d = c - u, d = 0
//! is NoValue, m = m + b / d; n = T::ONE + m. A result n that is not finite or not greater than 0
//! is NoValue.
//!
//! retro: formula 8, (n^2 - 1) / (n^2 + 2) = C1 + C2 lambda^2 / (lambda^2 - C3) + C4 lambda^2.
//! Rules: lambda P, each of c F (name "c"). Method: l2 = lambda * lambda; d = lambda.fma(lambda,
//! -c3); d = 0 is NoValue; r = (c1 + (c2 * l2) / d) + c4 * l2; r >= T::ONE is NoValue; s = (T::ONE
//! + T::TWO * r) / (T::ONE - r); n = sqrt(s).
//!
//! exotic: formula 9, n^2 = C1 + C2 / (lambda^2 - C3) + C4 (lambda - C5) / ((lambda - C5)^2 + C6).
//! Rules: lambda P, each of c F (name "c"). Method: d = lambda.fma(lambda, -c3); d = 0 is NoValue;
//! e = lambda - c5; g = e * e + c6; g = 0 is NoValue; s = (c1 + c2 / d) + (c4 * e) / g; n =
//! sqrt(s).
//!
//! retro and exotic: a sum s = n^2 that is not finite or not greater than 0 is NoValue.
//! ```
//!
//! Errors and values: `crate::error::no_value(reason)` and `crate::error::finite(v)` give
//! `Error::NoValue`. Copy the docs and tests of `crate::sellmeier` (seed): each public item has a
//! doc comment with the formula, the rules and an `# Errors` section.

use crate::error::{Error, Rule, check, check_rows, finite, no_value};
use crate::float::Float;

const AT_POLE: &str = "the wavelength is at a pole of the model";

/// Returns the real refractive index from a finite, positive square.
fn index_from_square<T: Float>(s: T) -> Result<T, Error> {
    let s = finite(s)?;
    if s > T::ZERO {
        Ok(s.sqrt())
    } else {
        Err(no_value(
            "n^2 is not greater than 0: no real refractive index",
        ))
    }
}

/// The gas refractive index (formula 6):
/// `n = 1 + a + sum b_i / (c_i - lambda^-2)` for terms `[b_i, c_i]`.
///
/// `lambda` must be finite and positive; `a` and every term coefficient must be finite.
/// The inverse squared wavelength is computed before the terms are summed in order.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument (`lambda`, `a` or `terms`).
/// [`Error::NoValue`] indicates a zero denominator or a nonfinite or nonpositive index.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::forms::gas;
/// // Test numbers: no dispersive terms, so n = 1 + a exactly.
/// assert_eq!(gas(2.0_f64, 0.25, &[]).unwrap().to_bits(), 1.25_f64.to_bits());
/// ```
///
/// # Usage
///
/// Use for formula 6 (gas) coefficients. `lambda` is in the unit of the coefficients.
///
/// # See also
///
/// - [`retro`]: formula 8.
/// - [`exotic`]: formula 9.
pub fn gas<T: Float>(lambda: T, a: T, terms: &[[T; 2]]) -> Result<T, Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    let a = check("a", a, Rule::Finite)?;
    check_rows("terms", terms, [Rule::Finite; 2])?;
    let u = T::ONE / (lambda * lambda);
    let mut m = a;
    for &[b, c] in terms {
        let d = c - u;
        if d.abs() <= T::ZERO {
            return Err(no_value(AT_POLE));
        }
        m = m + b / d;
    }
    let n = finite(T::ONE + m)?;
    if n > T::ZERO {
        Ok(n)
    } else {
        Err(no_value("n is not greater than 0"))
    }
}

/// The Lorentz-Lorenz refractive index (formula 8):
/// `(n^2 - 1) / (n^2 + 2) = C1 + C2 lambda^2 / (lambda^2 - C3) + C4 lambda^2`.
///
/// `lambda` must be finite and positive; every coefficient in `c = [C1, ..., C4]`
/// must be finite. The resonance denominator uses a fused multiply-add.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument (`lambda` or `c`).
/// [`Error::NoValue`] indicates a zero denominator, a right-hand side at least 1,
/// or a nonfinite or nonpositive `n^2`.
///
/// # Usage
///
/// Use for formula 8 coefficients. `lambda` is in micrometres.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::forms::retro;
/// // Test numbers: all coefficients zero, so n^2 = 1 and n = 1.
/// assert_eq!(retro(1.0_f64, &[0.0; 4]).unwrap(), 1.0);
/// ```
///
/// # See also
///
/// - [`gas`]: formula 6.
/// - [`exotic`]: formula 9.
pub fn retro<T: Float>(lambda: T, c: &[T; 4]) -> Result<T, Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    check_rows("c", core::slice::from_ref(c), [Rule::Finite; 4])?;
    let &[c1, c2, c3, c4] = c;
    let l2 = lambda * lambda;
    let d = lambda.fma(lambda, -c3);
    if d.abs() <= T::ZERO {
        return Err(no_value(AT_POLE));
    }
    let r = (c1 + (c2 * l2) / d) + c4 * l2;
    if r >= T::ONE {
        return Err(no_value("the Lorentz-Lorenz sum is at least 1"));
    }
    let s = (T::ONE + T::TWO * r) / (T::ONE - r);
    index_from_square(s)
}

/// The exotic refractive index (formula 9):
/// `n^2 = C1 + C2 / (lambda^2 - C3) + C4 (lambda - C5) / ((lambda - C5)^2 + C6)`.
///
/// `lambda` must be finite and positive; every coefficient in `c = [C1, ..., C6]`
/// must be finite. The first denominator uses a fused multiply-add.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument (`lambda` or `c`).
/// [`Error::NoValue`] indicates either zero denominator or nonfinite or nonpositive `n^2`.
///
/// # Usage
///
/// Use for formula 9 coefficients. `lambda` is in micrometres.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::forms::exotic;
/// // Test numbers: C2 = C4 = 0, so n^2 = C1 = 2.25 and n = 1.5.
/// let n = exotic(1.0_f64, &[2.25, 0.0, 0.0, 0.0, 0.0, 1.0]).unwrap();
/// assert!((n - 1.5).abs() <= 4.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// - [`gas`]: formula 6.
/// - [`retro`]: formula 8.
pub fn exotic<T: Float>(lambda: T, c: &[T; 6]) -> Result<T, Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    check_rows("c", core::slice::from_ref(c), [Rule::Finite; 6])?;
    let &[c1, c2, c3, c4, c5, c6] = c;
    let d = lambda.fma(lambda, -c3);
    if d.abs() <= T::ZERO {
        return Err(no_value(AT_POLE));
    }
    let e = lambda - c5;
    let g = e * e + c6;
    if g.abs() <= T::ZERO {
        return Err(no_value(AT_POLE));
    }
    let s = (c1 + c2 / d) + (c4 * e) / g;
    index_from_square(s)
}
