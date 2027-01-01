//! Citation key from the unread specification: Rakic (read: none; locator: missing).
//! The Brendel-Bormann permittivity model, with a private Faddeeva function.
//!
//! The specification is in `spec/brendel_bormann.yaml` and the tests are in `tests/brendel_bormann.rs`.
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
//! Input rules and method (design point G4):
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

use crate::complex::Complex;
use crate::error::{Error, Rule, check, check_rows, finite};
use crate::float::Float;

/// Tells you how a metal answers light of one frequency, when its absorption bands are wide and
/// smooth. Use it when narrow Lorentz bands fit badly.
///
/// Gaussian-broadened Lorentz oscillators plus the free-electron Drude term.
///
/// Returns `1 - f0 omega_p² / (omega (omega + i gamma0)) + sum chi`, where
/// `chi = i sqrt(pi) f omega_p² [w((a-wj)/(sqrt(2)s)) + w((a+wj)/(sqrt(2)s))]`
/// `/ (2 sqrt(2) a s)` and `a = sqrt(omega² + i omega g)` is the principal root.
/// Each oscillator is `[f, wj, g, s]`; `w` is the Faddeeva function.
///
/// All arguments must be finite. `omega` and `s` must be positive; `omega_p`,
/// `f0`, `gamma0`, `wj` and `g` must be nonnegative. Oscillator strengths may
/// have either sign. All frequencies must use the same unit.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for the first invalid argument, in signature
/// order (an invalid oscillator names `oscillators`), or [`Error::NoValue`]
/// when either part of the result is not finite in `T`.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::brendel_bormann::brendel_bormann;
/// let eps = brendel_bormann(1.0_f64, 0.0, 0.0, 0.0, &[])?;
/// assert_eq!(eps.re.to_bits(), 1.0_f64.to_bits());
/// assert_eq!(eps.im.to_bits(), 0.0_f64.to_bits());
/// # Ok::<(), ricemath_materials_optical::Error>(())
/// ```
///
/// # Usage
///
/// Use for the permittivity of a metal or dielectric with broadened (Gaussian-distributed)
/// oscillators. `omega` is finite and positive; all frequencies use one unit.
///
/// # How it fits
///
/// [`drude_lorentz`](crate::oscillator::drude_lorentz) has the same inputs without the width. Use
/// this function when narrow bands fit the data badly. Turn the result into `n` and `k` with
/// [`nk_from_permittivity`](crate::optical::nk_from_permittivity). Background: [Faddeeva
/// function](https://en.wikipedia.org/wiki/Faddeeva_function).
///
/// # See also
///
/// - [`crate::oscillator::drude_lorentz`]: the same family without the Gaussian broadening.
///
/// # References
///
/// - Method: `docs/methods/brendel_bormann.md#brendel_bormann`.
/// - Sources: `rakic1998` (1998), formula, locator missing, not read; `brendel1992` (1992), formula, locator missing, not read; `weideman1994` (1994), algorithm, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).
pub fn brendel_bormann<T: Float>(
    omega: T,
    omega_p: T,
    f0: T,
    gamma0: T,
    oscillators: &[[T; 4]],
) -> Result<Complex<T>, Error> {
    check("omega", omega, Rule::Positive)?;
    check("omega_p", omega_p, Rule::NonNegative)?;
    check("f0", f0, Rule::NonNegative)?;
    check("gamma0", gamma0, Rule::NonNegative)?;
    check_rows(
        "oscillators",
        oscillators,
        [
            Rule::Finite,
            Rule::NonNegative,
            Rule::NonNegative,
            Rule::Positive,
        ],
    )?;
    let mut eps = Complex::real(T::ONE);
    if f0 > T::ZERO && omega_p > T::ZERO {
        eps = eps
            - Complex::real(f0 * omega_p * omega_p) / Complex::new(omega * omega, omega * gamma0);
    }
    for &[f, resonance, damping, sigma] in oscillators {
        if f.abs() <= T::ZERO || omega_p.abs() <= T::ZERO {
            continue;
        }
        // The real part of omega² + i omega g is positive. This root form
        // avoids subtracting nearly equal values when damping is small.
        let real = omega * omega;
        let imag = omega * damping;
        let ar = (real.hypot(imag) * T::HALF + real * T::HALF).sqrt();
        let a = Complex::new(ar, imag / (T::TWO * ar));
        let width = T::TWO.sqrt() * sigma;
        let minus = Complex::new((a.re - resonance) / width, a.im / width);
        let plus = Complex::new((a.re + resonance) / width, a.im / width);
        let prefactor = Complex::new(
            T::ZERO,
            T::PI.sqrt() * f * omega_p * omega_p / (T::TWO * width),
        ) / a;
        eps = eps + prefactor * (faddeeva(minus) + faddeeva(plus));
    }
    finite(eps.re)?;
    finite(eps.im)?;
    Ok(eps)
}

// For large |z| the Laplace continued fraction converges rapidly in the upper
// half plane. At |z| > 12, 24 levels leave less than f64 rounding error.
// Otherwise shift the Gaussian Cauchy integral down by 1.5i:
// w(z) = i/pi integral exp(-(t-1.5i)²)/(z-t+1.5i) dt.
// The pole stays above the contour, including when Im(z)=0. Trapezoidal
// spacing 0.2 gives a pole alias bounded by exp(-2*pi*1.5/0.2); truncating
// at |t|=10 leaves a Gaussian tail below 1e-42. Pair +/-t terms to reduce
// cancellation. All weights are computed in T, without allocation.
fn faddeeva<T: Float>(z: Complex<T>) -> Complex<T> {
    if z.re.abs() <= T::ZERO && z.im.abs() <= T::ZERO {
        return Complex::real(T::ONE);
    }
    if z.abs() > T::from_f64(12.0) {
        let mut tail = Complex::real(T::ZERO);
        for n in (1..=24).rev() {
            tail = Complex::real(T::from_f64(f64::from(n)) * T::HALF) / (z - tail);
        }
        return Complex::new(T::ZERO, T::ONE / T::PI.sqrt()) / (z - tail);
    }
    let shift = T::from_f64(1.5);
    let step = T::from_f64(0.2);
    let base = Complex::new(z.re, z.im + shift);
    let mut sum = Complex::real((shift * shift).exp()) / base;
    for n in 1..=50 {
        let t = T::from_f64(f64::from(n)) * step;
        let weight = (shift * shift - t * t).exp();
        let phase = T::TWO * t * shift;
        let numerator = Complex::new(weight * phase.cos(), weight * phase.sin());
        sum = sum
            + numerator / (base - Complex::real(t))
            + numerator.conj() / (base + Complex::real(t));
    }
    Complex::new(-sum.im, sum.re).scale(step / T::PI)
}

#[rustfmt::skip]
#[path = "generated/brendel_bormann.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::faddeeva;
    use crate::complex::Complex;
    use crate::float::Float;

    #[test]
    fn origin_is_exact() {
        let w = faddeeva(Complex::real(0.0_f64));
        assert_eq!(w.re.to_bits(), 1.0_f64.to_bits());
        assert_eq!(w.im.to_bits(), 0);
        let w = faddeeva(Complex::real(0.0_f32));
        assert_eq!(w.re.to_bits(), 1.0_f32.to_bits());
        assert_eq!(w.im.to_bits(), 0);
    }

    #[test]
    fn large_real_argument_has_underflowed_gaussian_part() {
        // On the real axis Re(w(x)) = exp(-x²). At x = 32 this rounds to zero
        // in both float types, while the imaginary part remains positive.
        let w = faddeeva(Complex::real(32.0_f64));
        assert_eq!(w.re.to_bits(), 0);
        assert!(w.im > 0.0);
        let w = faddeeva(Complex::real(32.0_f32));
        assert_eq!(w.re.to_bits(), 0);
        assert!(w.im > 0.0);
    }

    #[test]
    fn differential_identity() {
        for (x, y) in [
            (0.0_f64, 0.1),
            (1.0, 0.5),
            (-3.0, 0.01),
            (6.0, 2.0),
            (11.99, 0.1),
            (12.01, 0.1),
            (30.0, 4.0),
        ] {
            let z = Complex::new(x, y);
            let h = Complex::real(1e-5);
            let numerical = (faddeeva(z + h) - faddeeva(z - h)).scale(0.5 / h.re);
            let exact = (z * faddeeva(z)).scale(-2.0)
                + Complex::new(0.0, 2.0 / Float::sqrt(core::f64::consts::PI));
            assert!((numerical - exact).abs() <= 1e-6 * exact.abs(), "{z:?}");
        }
    }

    #[test]
    fn real_axis_and_reflection() {
        for x in [0.1_f64, 1.0, 3.0, 6.0] {
            let w = faddeeva(Complex::real(x));
            assert!((w.re - Float::exp(-x * x)).abs() <= 2e-15);
            let z = Complex::new(x, 0.3);
            let reflected = faddeeva(Complex::new(-x, 0.3));
            assert!((reflected - faddeeva(z).conj()).abs() <= 2e-15);
        }
    }
}
