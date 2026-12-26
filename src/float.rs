//! The float trait of the crate: the operations that the models need, for `f32` and `f64`.
//!
//! Design point G1: the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic (`sqrt`, `powf`, `exp`, `ln`,
//! `hypot`, `sin`, `cos`, `atan2`) and the fused multiply-add `fma` go through the crate
//! `libm`, so a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
    + num_core::measured::MeasuredFloat
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// The value of the type nearest to pi.
    const PI: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    #[must_use]
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    #[must_use]
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// `self` to the power `e` (libm `pow`).
    #[must_use]
    fn powf(self, e: Self) -> Self;
    /// The exponential function (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// The natural logarithm (libm).
    #[must_use]
    fn ln(self) -> Self;
    /// `sqrt(self^2 + y^2)` without an intermediate overflow (libm `hypot`).
    #[must_use]
    fn hypot(self, y: Self) -> Self;
    /// The sine (libm).
    #[must_use]
    fn sin(self) -> Self;
    /// The cosine (libm).
    #[must_use]
    fn cos(self) -> Self;
    /// The angle of the point `(x, self)` in `[-pi, pi]` (libm `atan2`).
    #[must_use]
    fn atan2(self, x: Self) -> Self;
    /// `self * b + c` with one rounding (libm `fma`).
    #[must_use]
    fn fma(self, b: Self, c: Self) -> Self;
    /// True when the value is neither infinite nor NaN.
    #[must_use]
    fn is_finite(self) -> bool;
}

/// The libm functions of one float type, in the order of the macro arguments.
macro_rules! impl_float {
    ($t:ty, $bits:ty, $from:path, $to:path, $pi:expr,
     [$sqrt:path, $pow:path, $exp:path, $ln:path, $hypot:path, $sin:path, $cos:path,
      $atan2:path, $fma:path]) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const PI: Self = $pi;
            const EPSILON: Self = <$t>::EPSILON;
            const MAX: Self = <$t>::MAX;
            const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from(v)
            }
            #[inline]
            fn to_f64(self) -> f64 {
                $to(self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn powf(self, e: Self) -> Self {
                $pow(self, e)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn ln(self) -> Self {
                $ln(self)
            }
            #[inline]
            fn hypot(self, y: Self) -> Self {
                $hypot(self, y)
            }
            #[inline]
            fn sin(self) -> Self {
                $sin(self)
            }
            #[inline]
            fn cos(self) -> Self {
                $cos(self)
            }
            #[inline]
            fn atan2(self, x: Self) -> Self {
                $atan2(self, x)
            }
            #[inline]
            fn fma(self, b: Self, c: Self) -> Self {
                $fma(self, b, c)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
        }
    };
}

/// The `f32` nearest to `v` (IEEE 754 round to nearest, even on a tie).
#[expect(
    clippy::cast_possible_truncation,
    reason = "core has no From or TryFrom from f64 to f32; `as` rounds to nearest, ties to even"
)]
fn f32_from_f64(v: f64) -> f32 {
    v as f32
}

/// The identity: the `f64` value itself.
fn f64_from_f64(v: f64) -> f64 {
    v
}

impl_float!(
    f32,
    u32,
    f32_from_f64,
    f64::from,
    core::f32::consts::PI,
    [
        libm::sqrtf,
        libm::powf,
        libm::expf,
        libm::logf,
        libm::hypotf,
        libm::sinf,
        libm::cosf,
        libm::atan2f,
        libm::fmaf
    ]
);
impl_float!(
    f64,
    u64,
    f64_from_f64,
    f64_from_f64,
    core::f64::consts::PI,
    [
        libm::sqrt,
        libm::pow,
        libm::exp,
        libm::log,
        libm::hypot,
        libm::sin,
        libm::cos,
        libm::atan2,
        libm::fma
    ]
);

#[cfg(test)]
mod tests {
    use super::Float;

    fn same<T: Float>(a: T, b: T) -> bool {
        a.to_f64().to_bits() == b.to_f64().to_bits()
    }

    #[test]
    fn libm_functions_are_used() {
        assert!(same(Float::sqrt(4.0_f64), 2.0));
        assert!(same(Float::sqrt(2.25_f32), 1.5));
        assert!(same(Float::powf(2.0_f64, 10.0), 1024.0));
        assert!(same(Float::powf(4.0_f32, 0.5), 2.0));
        assert!(same(Float::exp(0.0_f64), 1.0));
        assert!(same(Float::ln(1.0_f32), 0.0));
        assert!(same(Float::hypot(3.0_f64, 4.0), 5.0));
        assert!(same(Float::sin(0.0_f32), 0.0));
        assert!(same(Float::cos(0.0_f64), 1.0));
        assert!(same(Float::atan2(0.0_f64, 1.0), 0.0));
        assert!(same(
            Float::atan2(1.0_f64, 0.0),
            core::f64::consts::FRAC_PI_2
        ));
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert!(same(Float::abs(-2.5_f32), 2.5));
    }

    #[test]
    fn fma_rounds_once() {
        // (1 + 2^-30)^2 - 1 = 2^-29 + 2^-60: one rounding keeps the 2^-60 part in f64.
        let x = 1.0_f64 + libm::ldexp(1.0, -30);
        let want = libm::ldexp(1.0, -29) + libm::ldexp(1.0, -60);
        assert!(same(Float::fma(x, x, -1.0), want));
        let y = 1.0_f32 + libm::ldexpf(1.0, -12);
        let want = libm::ldexpf(1.0, -11) + libm::ldexpf(1.0, -24);
        assert!(same(Float::fma(y, y, -1.0), want));
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert!(same(<f32 as Float>::from_f64(0.1), 0.1_f32));
        assert!(same(<f64 as Float>::from_f64(0.1), 0.1_f64));
        assert!(same(<f32 as Float>::to_f64(0.5_f32), 0.5));
        assert!(!Float::is_finite(f64::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert!(same(<f64 as Float>::MAX, f64::MAX));
        assert!(same(<f32 as Float>::MIN_POSITIVE, f32::MIN_POSITIVE));
        assert!(same(<f32 as Float>::EPSILON, f32::EPSILON));
        assert!(same(<f64 as Float>::PI, core::f64::consts::PI));
        assert!(same(<f32 as Float>::HALF * <f32 as Float>::TWO, 1.0));
        assert!(same(
            <f64 as Float>::ONE + <f64 as Float>::ZERO,
            <f64 as Float>::ONE
        ));
    }
}
