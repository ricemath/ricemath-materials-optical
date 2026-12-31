//! The dispatch from a refractiveindex.info formula number and its coefficient list to the model
//! functions.
//!
//! The specification is in `spec/formula.yaml` and the tests are in `tests/formula.rs`.
//!
//! Items to write (keep the signatures exactly; the spec file holds the formulas, the input rules,
//! the citations and the routes):
//!
//! ```text
//! pub fn evaluate<T: Float>(formula: u8, coefficients: &[T], lambda: T) -> Result<T, Error>
//! ```
//!
//! Input rules and method (design point G4):
//!
//! ```text
//! Rules are checked first, in the order of the signature, with crate::error::check and
//! crate::error::check_rows: P finite and greater than 0, N finite and not negative, F finite. An
//! error of a slice or array names the slice (terms, oscillators, c, table). A zero test is x.abs()
//! <= T::ZERO (no == on floats, no negated comparison).
//!
//! Rules, in this order: formula 1 to 9 (InvalidInput "formula"); coefficients.len() <= 17
//! (InvalidInput "coefficients"). Then pad the coefficients C1, C2, ... with zeros into a local [T;
//! 17] and call one model; its errors are returned unchanged (their names are those of the model:
//! lambda, a, terms, c).
//!
//! Formulas 1, 2, 3, 5, 6: a = C1 and the terms are the pairs (C2, C3), (C4, C5), ..., (C16, C17)
//! whose first value is not 0, in their order, in a local [[T; 2]; 8] (no allocation); call
//! crate::sellmeier::sellmeier (1), crate::sellmeier::sellmeier2 (2), crate::polynomial::polynomial
//! (3), crate::cauchy::cauchy (5) or crate::forms::gas (6) with (lambda, a, &pairs[..count]).
//! Formula 4: crate::polynomial::formula4(lambda, &c). Formula 7: crate::cauchy::herzberger(lambda,
//! &[C1, ..., C6]). Formula 8: crate::forms::retro(lambda, &[C1, ..., C4]). Formula 9:
//! crate::forms::exotic(lambda, &[C1, ..., C6]).
//!
//! Fixture layout: args `formula,lambda,C1,...` (the formula as an integer: read it with
//! common::index).
//! ```
//!
//! Errors and values: `crate::error::no_value(reason)` and `crate::error::finite(v)` give
//! `Error::NoValue`. Copy the docs and tests of `crate::sellmeier` (seed): each public item has a
//! doc comment with the formula, the rules and an `# Errors` section.

use crate::error::{Error, invalid};
use crate::float::Float;

/// Tells you the refractive index for any of the nine database formulas, when you know the
/// formula number. Use it when you read the formula type from a data file.
///
/// Evaluate refractiveindex.info formula 1 through 9 using `C1, C2, ...` in order.
///
/// Formula 1 is Sellmeier, 2 is Sellmeier with squared resonances, 3 is a polynomial
/// for `n^2`, 4 is the general rational/power form, 5 is Cauchy, 6 is the gas model,
/// 7 is Herzberger, 8 is the Lorentz-Lorenz form, and 9 is the exotic model.
/// The equations and input rules are documented in the corresponding model modules.
///
/// Checks `formula` in `1..=9`, then at most 17 coefficients. Missing coefficients
/// are zero. For formulas 1, 2, 3, 5 and 6, `C1` is `a`, and pairs starting at `C2`
/// with zero weight are omitted. The selected model checks `lambda` (finite and
/// positive), then its coefficients, and evaluates its documented formula.
/// Wavelength and coefficient units must agree.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::formula::evaluate;
/// // Test numbers: formula 1 with no terms has n = sqrt(1 + 3) = 2.
/// assert_eq!(evaluate(1, &[3.0_f64], 1.0).unwrap().to_bits(), 2.0_f64.to_bits());
/// ```
///
/// # Errors
///
/// [`Error::InvalidInput`] names `formula` for an unsupported number or
/// `coefficients` for more than 17 entries, checked in that order. All errors from
/// the model are returned unchanged: invalid `lambda`, `a`, `terms` or `c`, and
/// [`Error::NoValue`] at a pole, outside the real-index domain, or on overflow.
///
/// # Usage
///
/// Use when the formula number comes from data, such as a parsed refractiveindex.info file.
///
/// # How it fits
///
/// Get the formula number and the coefficients from
/// [`parse_formula`](crate::loader::parse_formula) or from a
/// [`material`](crate::materials::material) record.
/// [`refractive_index`](crate::materials::refractive_index) calls this function for a built-in
/// record.
///
/// # See also
///
/// - [`crate::loader::parse_formula`]: reads the number and coefficients from text.
/// - [`crate::sellmeier::sellmeier`]: formula 1 called directly.
///
/// # References
///
/// - Method: `docs/methods/formula.md#evaluate`.
/// - Sources: `riidocs` (2014), formula, locator Formulas 8 and 9, page 1, read via; `riidocs` (2014), see-also, locator missing, not read.
pub fn evaluate<T: Float>(formula: u8, coefficients: &[T], lambda: T) -> Result<T, Error> {
    if !(1..=9).contains(&formula) {
        return Err(invalid("formula", "must be in 1 to 9"));
    }
    if coefficients.len() > 17 {
        return Err(invalid("coefficients", "must have at most 17 entries"));
    }
    let mut c = [T::ZERO; 17];
    for (slot, &value) in c.iter_mut().zip(coefficients) {
        *slot = value;
    }
    match formula {
        4 => crate::polynomial::formula4(lambda, &c),
        7 => crate::cauchy::herzberger(lambda, &[c[0], c[1], c[2], c[3], c[4], c[5]]),
        8 => crate::forms::retro(lambda, &[c[0], c[1], c[2], c[3]]),
        9 => crate::forms::exotic(lambda, &[c[0], c[1], c[2], c[3], c[4], c[5]]),
        _ => {
            let [a, tail @ ..] = c;
            let nonzero = tail.chunks_exact(2).filter_map(|pair| match pair {
                &[b, resonance] => {
                    // A pair with b = 0 is skipped only when its resonance is finite; else the model rejects it.
                    if b.abs() <= T::ZERO && resonance.is_finite() {
                        None
                    } else {
                        Some([b, resonance])
                    }
                }
                _ => None,
            });
            let mut pairs = [[T::ZERO; 2]; 8];
            let mut count = 0;
            for (slot, pair) in pairs.iter_mut().zip(nonzero) {
                *slot = pair;
                count += 1;
            }
            let (terms, _) = pairs.split_at(count);
            match formula {
                1 => crate::sellmeier::sellmeier(lambda, a, terms),
                2 => crate::sellmeier::sellmeier2(lambda, a, terms),
                3 => crate::polynomial::polynomial(lambda, a, terms),
                5 => crate::cauchy::cauchy(lambda, a, terms),
                _ => crate::forms::gas(lambda, a, terms),
            }
        }
    }
}

#[rustfmt::skip]
#[path = "generated/formula.rs"]
mod forms;
pub use forms::*;
