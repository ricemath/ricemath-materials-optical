//! The group index, the group velocity dispersion, the dispersion parameter and the Abbe number.
//!
//! Status: planned. Row `GROUP-INDEX-AND-DISPERSION` writes this module and its test file
//! `tests/derived.rs`, and sets `status: implemented` in `spec/derived.yaml`. Nothing else is in
//! this file yet.
//!
//! Items to write (keep the signatures exactly; the spec file holds the formulas, the input rules,
//! the citations and the routes):
//!
//! ```text
//! pub fn group_index<T: Float>(lambda: T, n: T, dn_dlambda: T) -> Result<T, Error>
//! pub fn group_velocity_dispersion<T: Float>(lambda: T, d2n_dlambda2: T) -> Result<T, Error>
//! pub fn dispersion_parameter<T: Float>(lambda: T, d2n_dlambda2: T) -> Result<T, Error>
//! pub fn abbe_number<T: Float>(n_d: T, n_f: T, n_c: T) -> Result<T, Error>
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
//! Take n and its derivatives from crate::sellmeier::sellmeier_derivatives or any model; lambda in
//! um, dn/dlambda in 1/um, d2n/dlambda2 in 1/um^2.
//!
//! group_index: n_g = n - lambda dn/dlambda. Rules: lambda P, n P, dn_dlambda F. Method:
//! (-lambda).fma(dn_dlambda, n) (one rounding).
//!
//! group_velocity_dispersion: beta2 = lambda^3 d2n / (2 pi c^2) in ps^2/km (c = 299.792458 um/ps).
//! Rules: lambda P, d2n_dlambda2 F. Method: (((lambda * lambda) * lambda) * d2n_dlambda2) *
//! T::from_f64(K_GVD), K_GVD = 1_770.837_563_524_078 (= 1e9 / (2 pi c^2); a private const).
//!
//! dispersion_parameter: D = -(lambda / c) d2n in ps/(nm km). Rules: lambda P, d2n_dlambda2 F.
//! Method: -((lambda * d2n_dlambda2) * T::from_f64(K_D)), K_D = 3_335.640_951_981_520_6 (= 1e6 / c;
//! a private const).
//!
//! abbe_number: V = (n_d - 1) / (n_f - n_c) (the indices at the d, F and C lines that the caller
//! chooses). Rules: n_d P, n_f P, n_c P. Method: d = n_f - n_c; d = 0 is NoValue; (n_d - T::ONE) /
//! d.
//!
//! All: a result that is not finite is NoValue.
//! ```
//!
//! Errors and values: `crate::error::no_value(reason)` and `crate::error::finite(v)` give
//! `Error::NoValue`. Copy the docs and tests of `crate::sellmeier` (seed): each public item has a
//! doc comment with the formula, the rules and an `# Errors` section.
