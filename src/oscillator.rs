//! The Drude, Lorentz and Drude-Lorentz permittivity models.
//!
//! Status: planned. Row `DRUDE-LORENTZ` writes this module and its test file `tests/oscillator.rs`,
//! and sets `status: implemented` in `spec/oscillator.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep the signatures exactly; the spec file holds the formulas, the input rules,
//! the citations and the routes):
//!
//! ```text
//! pub fn drude<T: Float>(omega: T, eps_inf: T, omega_p: T, gamma: T) -> Result<Complex<T>, Error>
//! pub fn lorentz<T: Float>(omega: T, eps_inf: T, oscillators: &[[T; 3]]) -> Result<Complex<T>, Error>
//! pub fn drude_lorentz<T: Float>(
//!     omega: T,
//!     omega_p: T,
//!     f0: T,
//!     gamma0: T,
//!     oscillators: &[[T; 3]],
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
//! All frequencies in one unit (for example eV or rad/s); the result is the relative permittivity
//! eps1 + i eps2 with the sign rule of design point G2 (eps2 >= 0 for damping >= 0).
//!
//! drude: eps = eps_inf - omega_p^2 / (omega (omega + i gamma)). Rules: omega P, eps_inf F, omega_p
//! N, gamma N. Method: z = Complex::real((omega_p / omega) * omega_p) / Complex::new(omega, gamma);
//! eps = Complex::real(eps_inf) - z.
//!
//! lorentz: eps = eps_inf + sum A_j / (w_j^2 - omega^2 - i g_j omega) over the oscillators [A_j,
//! w_j, g_j]. Rules: omega P, eps_inf F, oscillators [F, N, N]. Method: eps =
//! Complex::real(eps_inf); per oscillator q = Complex::new((w - omega) * (w + omega), -(g *
//! omega)); q = 0 (both parts) is NoValue; eps = eps + Complex::real(a) / q.
//!
//! drude_lorentz: the form of Rakic et al. (1998): eps = 1 - f0 omega_p^2 / (omega (omega + i
//! gamma0)) + sum f_j omega_p^2 / (w_j^2 - omega^2 - i omega g_j) over the oscillators [f_j, w_j,
//! g_j]. Rules: omega P, omega_p N, f0 N, gamma0 N, oscillators [F, N, N]. Method: z =
//! Complex::real((f0 * (omega_p / omega)) * omega_p) / Complex::new(omega, gamma0); eps =
//! Complex::real(T::ONE) - z; p2 = omega_p * omega_p; per oscillator q = Complex::new((w - omega) *
//! (w + omega), -(omega * g)); q = 0 is NoValue; eps = eps + Complex::real(f * p2) / q.
//!
//! All three: a result with a part that is not finite is NoValue. The division is the Smith
//! division of crate::complex. The factored (w - omega)(w + omega) keeps its relative accuracy near
//! a resonance, where w w - omega omega cancels.
//! ```
//!
//! Errors and values: `crate::error::no_value(reason)` and `crate::error::finite(v)` give
//! `Error::NoValue`. Copy the docs and tests of `crate::sellmeier` (seed): each public item has a
//! doc comment with the formula, the rules and an `# Errors` section.
