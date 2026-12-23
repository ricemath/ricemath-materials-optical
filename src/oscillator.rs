//! The Drude, Lorentz and Drude-Lorentz permittivity models.
//!
//! Status: implemented. Row `DRUDE-LORENTZ` writes this module and its test file `tests/oscillator.rs`,
//! and sets `status: implemented` in `spec/oscillator.yaml`.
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

use crate::complex::Complex;
use crate::error::{Error, Rule, check, check_rows, finite, no_value};
use crate::float::Float;

/// The factored oscillator denominator, with a check for an undamped pole.
fn denominator<T: Float>(omega: T, w: T, damping_product: T) -> Result<Complex<T>, Error> {
    let q = Complex::new((w - omega) * (w + omega), -damping_product);
    if q.re.abs() <= T::ZERO && q.im.abs() <= T::ZERO {
        Err(no_value("the frequency is at an undamped resonance"))
    } else {
        Ok(q)
    }
}

/// Checks both parts of the final permittivity.
fn finite_permittivity<T: Float>(eps: Complex<T>) -> Result<Complex<T>, Error> {
    finite(eps.re)?;
    finite(eps.im)?;
    Ok(eps)
}

/// Tells you how a metal answers light of one frequency, in the Drude model. Use it for metals.
///
/// Drude permittivity: `eps_inf - omega_p^2 / (omega (omega + i gamma))`.
///
/// All frequencies use one unit. `omega` must be finite and positive; `eps_inf` finite;
/// `omega_p` and `gamma` finite and nonnegative. Uses Smith division with the scaled
/// numerator `(omega_p / omega) * omega_p`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] naming the first argument that breaks its rule,
/// or [`Error::NoValue`] when either result component is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::oscillator::drude;
/// // Test numbers: eps = 1 - 4 / (1 + i) = -1 + 2i exactly.
/// let eps = drude(1.0_f64, 1.0, 2.0, 1.0).unwrap();
/// assert_eq!(eps.re.to_bits(), (-1.0_f64).to_bits());
/// assert_eq!(eps.im.to_bits(), 2.0_f64.to_bits());
/// ```
///
/// # Usage
///
/// Use for a free-electron metal with one plasma frequency and one damping rate. All
/// frequencies use one unit.
///
/// # How it fits
///
/// [`lorentz`] models bound electrons.
/// [`drude_lorentz`] combines free and bound electrons. Turn
/// the result into `n` and `k` with
/// [`nk_from_permittivity`](crate::optical::nk_from_permittivity). Background: [Drude
/// model](https://en.wikipedia.org/wiki/Drude_model).
///
/// # See also
///
/// - [`lorentz`]: bound oscillators.
/// - [`drude_lorentz`]: both together.
pub fn drude<T: Float>(omega: T, eps_inf: T, omega_p: T, gamma: T) -> Result<Complex<T>, Error> {
    let omega = check("omega", omega, Rule::Positive)?;
    let eps_inf = check("eps_inf", eps_inf, Rule::Finite)?;
    let omega_p = check("omega_p", omega_p, Rule::NonNegative)?;
    let gamma = check("gamma", gamma, Rule::NonNegative)?;
    let z = Complex::real((omega_p / omega) * omega_p) / Complex::new(omega, gamma);
    finite_permittivity(Complex::real(eps_inf) - z)
}

/// Tells you how a material with bound electrons answers light of one frequency. Use it for
/// glasses and crystals that have absorption bands.
///
/// Lorentz permittivity: `eps_inf + sum A / (w^2 - omega^2 - i g omega)`.
///
/// Each oscillator is `[A, w, g]`. `omega` is finite and positive, `eps_inf` and
/// strengths `A` finite, and resonances `w` and dampings `g` finite and nonnegative.
/// All frequencies use one unit. Each denominator uses `(w - omega) * (w + omega)`
/// to preserve accuracy near resonance, followed by Smith division.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] naming the first invalid argument (a bad row names
/// `oscillators`), or [`Error::NoValue`] at an undamped pole, including a zero-strength
/// pole, or when either result component is not finite.
///
/// # Usage
///
/// Use for a dielectric with bound oscillators. All frequencies use one unit.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::oscillator::lorentz;
/// // Test numbers: no oscillators, so eps = eps_inf.
/// let eps = lorentz(1.0_f64, 2.0, &[]).unwrap();
/// assert_eq!((eps.re, eps.im), (2.0, 0.0));
/// ```
///
/// # How it fits
///
/// [`drude`] models free electrons.
/// [`drude_lorentz`] combines both. Turn the result into `n`
/// and `k` with [`nk_from_permittivity`](crate::optical::nk_from_permittivity). Background:
/// [Lorentz oscillator model](https://en.wikipedia.org/wiki/Lorentz_oscillator_model).
///
/// # See also
///
/// - [`drude`]: free electrons.
/// - [`drude_lorentz`]: both together.
pub fn lorentz<T: Float>(
    omega: T,
    eps_inf: T,
    oscillators: &[[T; 3]],
) -> Result<Complex<T>, Error> {
    let omega = check("omega", omega, Rule::Positive)?;
    let eps_inf = check("eps_inf", eps_inf, Rule::Finite)?;
    check_rows(
        "oscillators",
        oscillators,
        [Rule::Finite, Rule::NonNegative, Rule::NonNegative],
    )?;
    let mut eps = Complex::real(eps_inf);
    for &[a, w, g] in oscillators {
        let q = denominator(omega, w, g * omega)?;
        eps = eps + Complex::real(a) / q;
    }
    finite_permittivity(eps)
}

/// Tells you how a metal answers light of one frequency, with free electrons and bound electrons
/// together. Use it for metals with absorption bands.
///
/// Drude-Lorentz permittivity in the Rakic form:
/// `1 - f0 omega_p^2 / (omega (omega + i gamma0))`
/// `+ sum f omega_p^2 / (w^2 - omega^2 - i omega g)`.
///
/// Each oscillator is `[f, w, g]`. `omega` is finite and positive; `omega_p`, `f0`,
/// `gamma0`, resonances `w` and dampings `g` are finite and nonnegative; strengths `f`
/// are finite. All frequencies use one unit. The Drude numerator is scaled by
/// `omega` first, and oscillator denominators are factored as in [`lorentz`].
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] naming the first invalid argument (a bad row names
/// `oscillators`), or [`Error::NoValue`] at an undamped oscillator pole or when either
/// result component is not finite.
///
/// # Usage
///
/// Use for the Rakic metal model: a Drude term and bound oscillators. All frequencies use
/// one unit.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::oscillator::drude_lorentz;
/// // Test numbers: omega_p = 0 and no oscillators, so eps = 1.
/// let eps = drude_lorentz(1.0_f64, 0.0, 0.0, 0.0, &[]).unwrap();
/// assert_eq!((eps.re, eps.im), (1.0, 0.0));
/// ```
///
/// # How it fits
///
/// [`drude`] and [`lorentz`] have one kind
/// of term each, and [`brendel_bormann`](crate::brendel_bormann::brendel_bormann) widens each
/// band. Turn the result into `n` and `k` with
/// [`nk_from_permittivity`](crate::optical::nk_from_permittivity). Background: [Drude
/// model](https://en.wikipedia.org/wiki/Drude_model).
///
/// # See also
///
/// - [`drude`]: free electrons only.
/// - [`lorentz`]: bound oscillators only.
pub fn drude_lorentz<T: Float>(
    omega: T,
    omega_p: T,
    f0: T,
    gamma0: T,
    oscillators: &[[T; 3]],
) -> Result<Complex<T>, Error> {
    let omega = check("omega", omega, Rule::Positive)?;
    let omega_p = check("omega_p", omega_p, Rule::NonNegative)?;
    let f0 = check("f0", f0, Rule::NonNegative)?;
    let gamma0 = check("gamma0", gamma0, Rule::NonNegative)?;
    check_rows(
        "oscillators",
        oscillators,
        [Rule::Finite, Rule::NonNegative, Rule::NonNegative],
    )?;
    let z = Complex::real((f0 * (omega_p / omega)) * omega_p) / Complex::new(omega, gamma0);
    let mut eps = Complex::real(T::ONE) - z;
    let p2 = omega_p * omega_p;
    for &[f, w, g] in oscillators {
        let q = denominator(omega, w, omega * g)?;
        eps = eps + Complex::real(f * p2) / q;
    }
    finite_permittivity(eps)
}

/// Gives the relative permittivity of a material with an energy gap (a gapped dielectric) at one
/// photon energy. Absorption is zero at and below the gap energy.
///
/// Tauc-Lorentz relative permittivity with the `exp(-i omega t)` sign convention.
///
/// All inputs are finite: `energy`, `e0`, `c` positive; `a`, `eg` nonnegative;
/// `c < 2 e0`. Uses closed partial fractions of the Jellison-Modine KK integral
/// with a finite threshold limit. All energies use one unit.
/// # Usage
/// Use for a gapped dielectric; absorption vanishes at and below `eg`.
/// # Errors
/// Returns [`Error::InvalidInput`] for the first invalid argument, or
/// [`Error::NoValue`] if a result is not finite in the input type.
/// # Examples
/// ```
/// use ricemath_materials_optical::oscillator::tauc_lorentz;
/// let eps = tauc_lorentz(1.0_f64, 2.0, 3.0, 4.0, 0.5, 1.0).unwrap();
/// assert!(eps.re.is_finite() && eps.im.abs() <= 0.0);
/// ```
///
/// # How it fits
///
/// Compare [`lorentz`], which has no absorption gap. Turn the result
/// into `n` and `k` with [`nk_from_permittivity`](crate::optical::nk_from_permittivity). The
/// model is the Tauc-Lorentz model of Jellison and Modine; see [Tauc-Lorentz
/// model](https://en.wikipedia.org/wiki/Tauc%E2%80%93Lorentz_model) if you want the background.
///
/// # See also
/// - [`lorentz`]: oscillators without an absorption gap.
pub fn tauc_lorentz<T: Float>(
    energy: T,
    eps_inf: T,
    a: T,
    e0: T,
    c: T,
    eg: T,
) -> Result<Complex<T>, Error> {
    let energy = check("energy", energy, Rule::Positive)?;
    let eps_inf = check("eps_inf", eps_inf, Rule::Finite)?;
    let a = check("a", a, Rule::NonNegative)?;
    let e0 = check("e0", e0, Rule::Positive)?;
    let c = check("c", c, Rule::Positive)?;
    let eg = check("eg", eg, Rule::NonNegative)?;
    if c * T::HALF >= e0 {
        return Err(crate::error::invalid("c", "must be less than twice e0"));
    }
    if a.abs() <= T::ZERO {
        return Ok(Complex::real(eps_inf));
    }
    let (e, g, width) = (energy / e0, eg / e0, c / e0);
    let strength = (a / e0) * width;
    let delta = ((e0 - energy) / e0) * ((e0 + energy) / e0);
    let den = delta * delta + width * width * e * e;
    let re = eps_inf + T::TWO / T::PI * strength * tauc_integral(e, g, width, den);
    let im = if energy > eg {
        strength * ((energy - eg) / e0) * ((energy - eg) / e0) / (den * e)
    } else {
        T::ZERO
    };
    finite_permittivity(Complex::new(re, im))
}

/// Integrals of 1, x, x² over the normalized quartic, followed by the PV terms.
fn tauc_integral<T: Float>(e: T, g: T, c: T, den: T) -> T {
    let four = T::TWO * T::TWO;
    let alpha = ((T::TWO - c) * (T::TWO + c)).sqrt();
    let h = c * c - T::TWO;
    let qp = g * g + alpha * g + T::ONE;
    let qm = (g - T::ONE) * (g - T::ONE) + c * c / (T::TWO + alpha) * g;
    let angle = T::TWO / c * (c.atan2(T::TWO * g + alpha) + c.atan2(T::TWO * g - alpha));
    let log_ratio = qp.ln() - qm.ln();
    let i0 = (angle - log_ratio / alpha) / four;
    let i2 = (angle + log_ratio / alpha) / four;
    let i1 = (alpha * c).atan2(T::TWO * g * g + h) / (alpha * c);
    let u = -T::TWO * g / den;
    let v = (e * e + g * g) / den;
    let minus = e - g;
    let plus = e + g;
    let edge = if minus.abs() <= T::ZERO {
        T::ZERO
    } else {
        minus * minus * minus.abs().ln()
    };
    let logs = (plus * plus * plus.ln() - edge) / (T::TWO * e * den)
        - g / (T::TWO * den) * (qp.ln() + qm.ln());
    logs - v * i2 - u * (e * e + h * T::HALF) * i1 + (T::ONE - v * (e * e + h)) * i0
}

use crate::uncertain::{Measured, Uncertain, UncertainError, Propagated, inputs, finish, limits};
