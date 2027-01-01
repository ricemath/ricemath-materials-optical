//! A small complex number type for the permittivity and the complex refractive index.
//!
//! Design point G2. The operations are the plain formulas, except the division,
//! which uses Smith's algorithm (no overflow of `|q|^2`), and the modulus, which uses
//! `hypot`. `tools/oracle/formulas.py` follows the same operations in the same order.

use core::ops::{Add, Div, Mul, Neg, Sub};

use crate::float::Float;

/// A complex number `re + i im`.
/// Arithmetic uses the caller's number type, `f32` or `f64`.
///
/// Sign rule (design point G2): the time factor is `exp(-i omega t)`, so an absorbing medium
/// has `im > 0` both in the permittivity `eps = eps1 + i eps2` and in the refractive index
/// `n + i k`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Complex<T> {
    /// The real part.
    pub re: T,
    /// The imaginary part.
    pub im: T,
}

impl<T: Float> Complex<T> {
    /// `re + i im`.
    #[must_use]
    ///
    /// # Usage
    ///
    /// Build a complex number from its two parts.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_materials_optical::Complex;
    /// let z = Complex::new(1.0_f64, 2.0);
    /// assert_eq!((z.re, z.im), (1.0, 2.0));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Complex::real`]: the case `im = 0`.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complex`.
    /// - Sources: definition in this library, see the method section.
    pub const fn new(re: T, im: T) -> Self {
        Self { re, im }
    }

    /// The real number `re + i 0`.
    #[must_use]
    ///
    /// # Usage
    ///
    /// Lift a real value to a complex one.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_materials_optical::Complex;
    /// let z = Complex::real(2.5_f64);
    /// assert_eq!((z.re, z.im), (2.5, 0.0));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Complex::new`]: two parts.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complex`.
    /// - Sources: definition in this library, see the method section.
    pub fn real(re: T) -> Self {
        Self { re, im: T::ZERO }
    }

    /// The complex conjugate `re - i im`.
    #[must_use]
    ///
    /// # Usage
    ///
    /// Use to flip the sign of the imaginary part.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_materials_optical::Complex;
    /// let z = Complex::new(1.0_f64, 2.0).conj();
    /// assert_eq!((z.re, z.im), (1.0, -2.0));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Complex::abs`]: the modulus.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complex`.
    /// - Sources: definition in this library, see the method section.
    pub fn conj(self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }

    /// `re^2 + im^2`.
    #[must_use]
    ///
    /// # Usage
    ///
    /// Use when the square of the modulus is enough: it needs no square root.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_materials_optical::Complex;
    /// assert_eq!(Complex::new(3.0_f64, -4.0).norm_sqr(), 25.0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Complex::abs`]: the modulus.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complex`.
    /// - Sources: definition in this library, see the method section.
    pub fn norm_sqr(self) -> T {
        self.re * self.re + self.im * self.im
    }

    /// The modulus `|z|`, computed with `hypot`.
    #[must_use]
    ///
    /// # Usage
    ///
    /// Use for the size of a complex number without overflow of the intermediate squares.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_materials_optical::Complex;
    /// assert_eq!(Complex::new(3.0_f64, -4.0).abs(), 5.0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Complex::norm_sqr`]: the square of the modulus.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complex`.
    /// - Sources: definition in this library, see the method section.
    pub fn abs(self) -> T {
        self.re.hypot(self.im)
    }

    /// The product with a real number: `(re s, im s)`.
    #[must_use]
    ///
    /// # Usage
    ///
    /// Use to multiply both parts by one real factor.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_materials_optical::Complex;
    /// let z = Complex::new(1.0_f64, 2.0).scale(2.0);
    /// assert_eq!((z.re, z.im), (2.0, 4.0));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Complex::new`]: build a number.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complex`.
    /// - Sources: definition in this library, see the method section.
    pub fn scale(self, s: T) -> Self {
        Self {
            re: self.re * s,
            im: self.im * s,
        }
    }

    /// True when both parts are finite.
    #[must_use]
    ///
    /// # Usage
    ///
    /// Use to test a result before you use it.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_materials_optical::Complex;
    /// assert!(Complex::new(1.0_f64, 2.0).is_finite());
    /// assert!(!Complex::new(f64::NAN, 0.0).is_finite());
    /// ```
    ///
    /// # See also
    ///
    /// - [`Complex::abs`]: the modulus.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/complex.md#complex`.
    /// - Sources: definition in this library, see the method section.
    pub fn is_finite(self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }
}

impl<T: Float> Add for Complex<T> {
    type Output = Self;
    fn add(self, q: Self) -> Self {
        Self::new(self.re + q.re, self.im + q.im)
    }
}

impl<T: Float> Sub for Complex<T> {
    type Output = Self;
    fn sub(self, q: Self) -> Self {
        Self::new(self.re - q.re, self.im - q.im)
    }
}

impl<T: Float> Mul for Complex<T> {
    type Output = Self;
    fn mul(self, q: Self) -> Self {
        Self::new(
            self.re * q.re - self.im * q.im,
            self.re * q.im + self.im * q.re,
        )
    }
}

impl<T: Float> Div for Complex<T> {
    type Output = Self;
    /// Smith's algorithm: divide by the larger part of `q` first.
    fn div(self, q: Self) -> Self {
        let p = self;
        if q.re.abs() >= q.im.abs() {
            let r = q.im / q.re;
            let d = q.re + q.im * r;
            Self::new((p.re + p.im * r) / d, (p.im - p.re * r) / d)
        } else {
            let r = q.re / q.im;
            let d = q.re * r + q.im;
            Self::new((p.re * r + p.im) / d, (p.im * r - p.re) / d)
        }
    }
}

impl<T: Float> Neg for Complex<T> {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.re, -self.im)
    }
}

#[cfg(test)]
mod tests {
    use super::Complex;

    fn bits(z: Complex<f64>) -> (u64, u64) {
        (z.re.to_bits(), z.im.to_bits())
    }

    fn c(re: f64, im: f64) -> (u64, u64) {
        (re.to_bits(), im.to_bits())
    }

    #[test]
    fn arithmetic() {
        let p = Complex::new(1.0_f64, 2.0);
        let q = Complex::new(3.0_f64, -4.0);
        assert_eq!(bits(p + q), c(4.0, -2.0));
        assert_eq!(bits(p - q), c(-2.0, 6.0));
        assert_eq!(bits(p * q), c(11.0, 2.0));
        assert_eq!(bits(-p), c(-1.0, -2.0));
        assert_eq!(bits(p.conj()), c(1.0, -2.0));
        assert_eq!(q.norm_sqr().to_bits(), 25.0_f64.to_bits());
        assert_eq!(q.abs().to_bits(), 5.0_f64.to_bits());
        assert_eq!(bits(p.scale(2.0)), c(2.0, 4.0));
        assert_eq!(Complex::real(2.5_f32).im.to_bits(), 0);
        assert!(p.is_finite());
        assert!(!Complex::new(f64::NAN, 0.0).is_finite());
        assert!(!Complex::new(0.0, f64::INFINITY).is_finite());
    }

    #[test]
    fn division_both_branches_and_no_overflow() {
        let p = Complex::new(11.0_f64, 2.0);
        assert_eq!(bits(p / Complex::new(3.0, -4.0)), c(1.0, 2.0));
        assert_eq!(bits(p / Complex::new(-4.0, 2.0)), c(-2.0, -1.5));
        let big = Complex::new(1e200_f64, 1e200);
        assert_eq!(bits(big / big), c(1.0, 0.0));
        let one = Complex::new(1.0_f32, 0.0);
        let q = one / Complex::new(0.0, 2.0);
        assert_eq!((q.re.to_bits(), q.im.to_bits()), (0, (-0.5_f32).to_bits()));
    }
}
