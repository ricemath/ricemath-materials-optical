//! The gas, retro and exotic models: refractiveindex.info formulas 6, 8 and 9.
//!
//! Status: planned. Row `GAS-RETRO-EXOTIC` writes this module and its test file `tests/forms.rs`,
//! and sets `status: implemented` in `spec/forms.yaml`. Nothing else is in this file yet.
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
