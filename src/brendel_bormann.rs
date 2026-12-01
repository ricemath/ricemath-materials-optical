//! The Brendel-Bormann permittivity model, with a private Faddeeva function.
//!
//! Status: planned. Row `BRENDEL-BORMANN` writes this module and its test file
//! `tests/brendel_bormann.rs`, and sets `status: implemented` in `spec/brendel_bormann.yaml`.
//! Nothing else is in this file yet.
//!
//! Items to write (keep the signatures exactly; the spec file holds the formulas, the input rules,
//! the citations and the routes):
//!
//! ```text
//! pub fn brendel_bormann<T: Float>(
//!     omega: T,
//!     omega_p: T,
//!     f0: T,
//!     gamma0: T,
//!     oscillators: &[[T; 4]],
//! ) -> Result<Complex<T>, Error>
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
//! eps = 1 - f0 omega_p^2 / (omega (omega + i gamma0)) + sum chi_j over the oscillators [f_j, w_j,
//! g_j, s_j], chi_j = i sqrt(pi) f_j omega_p^2 / (2 sqrt(2) a_j s_j) (w(x_j-) + w(x_j+)), a_j =
//! sqrt(omega^2 + i omega g_j) (the principal root), x_j-+ = (a_j -+ w_j) / (sqrt(2) s_j), w the
//! Faddeeva function w(z) = exp(-z^2) erfc(-i z). chi_j is the average of Lorentz terms f_j
//! omega_p^2 / (x^2 - omega^2 - i omega g_j) over a Gaussian distribution of the resonance x (mean
//! w_j, standard deviation s_j); route S of the fixtures checks this.
//!
//! Rules: omega P, omega_p N, f0 N, gamma0 N, oscillators [F, N, N, P] (s_j greater than 0). The
//! Drude part is the one of crate::oscillator::drude_lorentz (do not call it: write it here; that
//! module is written by another row).
//!
//! Method of w(z) for Im z >= 0 (all x_j have Im >= 0): a method with a relative error below 1e-13
//! in f64, for example the rational approximation of Weideman (1994) with N = 32, or the continued
//! fraction for |z| > 6 and a Taylor or series method inside. Write it as private functions of this
//! module with crate::complex::Complex and the Float trait (exp, sin, cos, sqrt of crate::float).
//! The bound of the fixture rows is k = 2^20 (f64) and 2^8 (f32) norm-wise: a correct method with
//! that accuracy reaches it.
//!
//! A result with a part that is not finite is NoValue.
//! ```
//!
//! Errors and values: `crate::error::no_value(reason)` and `crate::error::finite(v)` give
//! `Error::NoValue`. Copy the docs and tests of `crate::sellmeier` (seed): each public item has a
//! doc comment with the formula, the rules and an `# Errors` section.
