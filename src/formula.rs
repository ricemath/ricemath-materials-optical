//! The dispatch from a refractiveindex.info formula number and its coefficient list to the model
//! functions.
//!
//! Status: planned. Row `FORMULA-DISPATCH` writes this module and its test file `tests/formula.rs`,
//! and sets `status: implemented` in `spec/formula.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep the signatures exactly; the spec file holds the formulas, the input rules,
//! the citations and the routes):
//!
//! ```text
//! pub fn evaluate<T: Float>(formula: u8, coefficients: &[T], lambda: T) -> Result<T, Error>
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
