//! The polynomial model and the general model of refractiveindex.info: formulas 3 and 4.
//!
//! Status: planned. Row `POLYNOMIAL-AND-FORMULA-4` writes this module and its test file
//! `tests/polynomial.rs`, and sets `status: implemented` in `spec/polynomial.yaml`. Nothing else is
//! in this file yet.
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
