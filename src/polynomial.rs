//! The polynomial model and the general model of refractiveindex.info: formulas 3 and 4.
//!
//! Status: implemented. Row `POLYNOMIAL-AND-FORMULA-4`; tests in `tests/polynomial.rs`
//! and spec in `spec/polynomial.yaml`.
//!
//! Items to write (keep the signatures exactly; the spec file holds the formulas, the input rules,
//! the citations and the routes):
//!
//! ```text
//! pub fn polynomial<T: Float>(lambda: T, a: T, terms: &[[T; 2]]) -> Result<T, Error>
//! pub fn formula4<T: Float>(lambda: T, c: &[T; 17]) -> Result<T, Error>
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
//! polynomial: formula 3, n^2 = a + sum c_i lambda^p_i over the terms [c_i, p_i]. Rules: lambda P,
//! a F, terms [F, F]. Method: s = a; per term s = s + c * lambda.powf(p); n = sqrt(s).
//!
//! formula4: n^2 = C1 + C2 lambda^C3 / (lambda^2 - C4^C5) + C6 lambda^C7 / (lambda^2 - C8^C9) + C10
//! lambda^C11 + C12 lambda^C13 + C14 lambda^C15 + C16 lambda^C17, with c[0] = C1, ..., c[16] = C17.
//! Rules: lambda P; each of c F, and C4 and C8 N (name "c"). Method: s = C1; for (k, e, r, f) in
//! (C2, C3, C4, C5) and (C6, C7, C8, C9): skip the term when k is 0; d = lambda.fma(lambda,
//! -r.powf(f)); d = 0 is NoValue; s = s + k * lambda.powf(e) / d. Then for (k, e) in (C10, C11),
//! (C12, C13), (C14, C15), (C16, C17): skip when k is 0; s = s + k * lambda.powf(e). n = sqrt(s).
//!
//! Both: a sum s = n^2 that is not finite or not greater than 0 is NoValue. A zero coefficient
//! skips its term, so 0 * lambda^e / 0 never makes a NaN.
//! ```
//!
//! Errors and values: `crate::error::no_value(reason)` and `crate::error::finite(v)` give
//! `Error::NoValue`. Copy the docs and tests of `crate::sellmeier` (seed): each public item has a
//! doc comment with the formula, the rules and an `# Errors` section.

use crate::error::{Error, Rule, check, check_rows, finite, no_value};
use crate::float::Float;

/// Returns the real index for a finite, positive square.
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

/// The refractive index of formula 3: `n^2 = a + sum c_i lambda^p_i`,
/// over the rows `[c_i, p_i]` of `terms`.
///
/// `lambda` must be finite and positive; `a` and all coefficients and exponents
/// must be finite. Terms are added in order; zero coefficients skip their powers.
/// Wavelength uses the unit of the coefficients.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument (`lambda`, `a`, or
/// `terms`). [`Error::NoValue`] means `n^2` is nonfinite or not positive.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::polynomial::polynomial;
/// // Test numbers: n^2 = 1 + 2 * 2^2 = 9.
/// let n = polynomial(2.0_f64, 1.0, &[[2.0, 2.0]]).unwrap();
/// assert_eq!(n.to_bits(), 3.0_f64.to_bits());
/// ```
///
/// # Usage
///
/// Use for formula 3 coefficients. `lambda` is in the unit of the coefficients.
///
/// # See also
///
/// - [`formula4`]: formula 4.
/// - [`crate::sellmeier::sellmeier`]: formula 1.
pub fn polynomial<T: Float>(lambda: T, a: T, terms: &[[T; 2]]) -> Result<T, Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    let mut s = check("a", a, Rule::Finite)?;
    check_rows("terms", terms, [Rule::Finite, Rule::Finite])?;
    for &[c, p] in terms {
        if c.abs() <= T::ZERO {
            continue;
        }
        s = s + c * lambda.powf(p);
    }
    index_from_square(s)
}

/// The refractive index of formula 4:
///
/// ```text
/// n^2 = C1 + C2 lambda^C3 / (lambda^2 - C4^C5)
/// + C6 lambda^C7 / (lambda^2 - C8^C9)
/// + C10 lambda^C11 + C12 lambda^C13 + C14 lambda^C15 + C16 lambda^C17
/// ```
///
/// Array `c` holds `C1` through `C17` in order.
///
/// `lambda` must be finite and positive. All coefficients must be finite;
/// `C4` and `C8` must also be nonnegative. Denominators use fused multiply-add.
/// Terms are summed in order, skipping zero coefficients before computing powers
/// or testing poles. Wavelength uses the unit of the coefficients.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument (`lambda` or `c`).
/// [`Error::NoValue`] means a nonzero term is at a pole, or `n^2` is nonfinite
/// or not positive.
///
/// # Usage
///
/// Use for formula 4 coefficients. `lambda` is in the unit of the coefficients.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::polynomial::formula4;
/// // Test numbers: only C1 = 2.25 is not zero, so n = 1.5.
/// let mut c = [0.0_f64; 17];
/// c[0] = 2.25;
/// let n = formula4(1.0, &c).unwrap();
/// assert!((n - 1.5).abs() <= 4.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// - [`polynomial`]: formula 3.
/// - [`crate::formula::evaluate`]: dispatch by formula number.
pub fn formula4<T: Float>(lambda: T, c: &[T; 17]) -> Result<T, Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    for (i, &value) in c.iter().enumerate() {
        let rule = if i == 3 || i == 7 {
            Rule::NonNegative
        } else {
            Rule::Finite
        };
        check("c", value, rule)?;
    }
    let mut s = c[0];
    for (k, e, r, f) in [(c[1], c[2], c[3], c[4]), (c[5], c[6], c[7], c[8])] {
        if k.abs() <= T::ZERO {
            continue;
        }
        let d = lambda.fma(lambda, -r.powf(f));
        if d.abs() <= T::ZERO {
            return Err(no_value("the wavelength is at a resonance of the model"));
        }
        s = s + k * lambda.powf(e) / d;
    }
    for (k, e) in [
        (c[9], c[10]),
        (c[11], c[12]),
        (c[13], c[14]),
        (c[15], c[16]),
    ] {
        if k.abs() <= T::ZERO {
            continue;
        }
        s = s + k * lambda.powf(e);
    }
    index_from_square(s)
}
