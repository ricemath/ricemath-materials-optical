//! The Cauchy, Conrady and Herzberger models: refractiveindex.info formulas 5 and 7, and the
//! Conrady formula.
//!
//! Status: planned. Row `CAUCHY-CONRADY-HERZBERGER` writes this module and its test file
//! `tests/cauchy.rs`, and sets `status: implemented` in `spec/cauchy.yaml`. Nothing else is in this
//! file yet.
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
