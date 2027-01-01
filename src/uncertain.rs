//! Measured numbers (the types are shared by the ricemath libraries, `ricemath_core::measured`) and first-order covariance propagation, without allocation.
use crate::{Error, Float};
use core::fmt;

pub use num_core::Fraction;
pub use num_core::measured::{Field, Measured, Unavailable, Uncertain, Warning, WarningKind};

/// Failure of an uncertain call; plain errors retain their original text.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum UncertainError {
    /// Invalid standard deviation.
    BadStdDev {
        /// Input name, empty for a measurement constructor.
        input: &'static str,
    },
    /// Invalid correlation matrix.
    BadCorrelation {
        /// Explanation.
        reason: &'static str,
    },
    /// No usable output.
    Unavailable(Unavailable),
    /// Nominal input or output failed the plain call.
    Plain(Error),
}
impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}
impl From<num_core::measured::UncertainError> for UncertainError {
    fn from(e: num_core::measured::UncertainError) -> Self {
        match e {
            num_core::measured::UncertainError::BadStdDev { input } => Self::BadStdDev { input },
            num_core::measured::UncertainError::BadCorrelation { reason } => {
                Self::BadCorrelation { reason }
            }
            num_core::measured::UncertainError::Unavailable(u) => Self::Unavailable(u),
            _ => Self::BadStdDev { input: "" },
        }
    }
}
impl From<Unavailable> for UncertainError {
    fn from(e: Unavailable) -> Self {
        Self::Unavailable(e)
    }
}
impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => f.write_str("std_dev is negative, infinite or NaN"),
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(e) => e.fmt(f),
            Self::Plain(e) => e.fmt(f),
        }
    }
}
/// An output together with all partial derivatives, including exact inputs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// Uncertain output.
    pub output: Uncertain<T>,
    /// Partials in plain argument order.
    pub gradient: [T; N],
}
/// Complex components are independently available.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ComplexFields<F> {
    /// Real part.
    pub re: F,
    /// Imaginary part.
    pub im: F,
}
/// Index and its wavelength derivatives are independently available.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DerivativeFields<F> {
    /// Index.
    pub n: F,
    /// First wavelength derivative.
    pub dn: F,
    /// Second wavelength derivative.
    pub d2n: F,
}

pub(crate) fn near(input: &'static str) -> Warning {
    Warning {
        kind: WarningKind::NearLimit,
        input,
    }
}
pub(crate) fn unavailable(reason: &'static str) -> Unavailable {
    Unavailable { reason }
}
fn bad_matrix() -> UncertainError {
    UncertainError::BadCorrelation {
        reason: "must be finite, symmetric, positive semidefinite, with diagonal 1",
    }
}
fn at<const N: usize>(row: &[f64; N], i: usize) -> f64 {
    *row.get(i).unwrap_or(&0.0)
}
pub(crate) struct Covariance<const N: usize> {
    l: [[f64; N]; N],
    pub(crate) names: [&'static str; N],
}
/// Cholesky factor, including rank-deficient positive semidefinite matrices.
pub(crate) fn inputs<T: Float, const N: usize>(
    u: [T; N],
    names: [&'static str; N],
    r: Option<[[T; N]; N]>,
) -> Result<Covariance<N>, UncertainError> {
    for (sigma, name) in u.iter().zip(names) {
        if !sigma.is_finite() || *sigma < T::ZERO {
            return Err(UncertainError::BadStdDev { input: name });
        }
    }
    let mut l = [[0.0; N]; N];
    for i in 0..N {
        for j in 0..=i {
            let mut v = if i == j { 1.0 } else { 0.0 };
            if let Some(r) = &r {
                let a = r
                    .get(i)
                    .and_then(|row| row.get(j))
                    .ok_or_else(bad_matrix)?
                    .to_f64();
                let b = r
                    .get(j)
                    .and_then(|row| row.get(i))
                    .ok_or_else(bad_matrix)?
                    .to_f64();
                if !a.is_finite()
                    || !b.is_finite()
                    || (a - b).abs() > 0.0
                    || i == j && (a - 1.0).abs() > 0.0
                {
                    return Err(bad_matrix());
                }
                v = a;
            }
            let row_i = l.get(i).ok_or_else(bad_matrix)?;
            let row_j = l.get(j).ok_or_else(bad_matrix)?;
            for (a, b) in row_i.iter().zip(row_j).take(j) {
                v -= a * b;
            }
            let entry = if i == j {
                if v < -32.0 * f64::EPSILON {
                    return Err(bad_matrix());
                }
                libm::sqrt(v.max(0.0))
            } else {
                let d = at(row_j, j);
                if d > 0.0 {
                    v / d
                } else {
                    if v.abs() > 32.0 * f64::EPSILON {
                        return Err(bad_matrix());
                    }
                    0.0
                }
            };
            if let Some(slot) = l.get_mut(i).and_then(|row| row.get_mut(j)) {
                *slot = entry;
            }
        }
    }
    Ok(Covariance { l, names })
}
pub(crate) fn finish<T: Float, const N: usize>(
    value: T,
    g: [f64; N],
    u: [T; N],
    l: &Covariance<N>,
    warning: Option<Warning>,
    full: bool,
) -> Result<Propagated<T, N>, Unavailable> {
    let mut weighted = [0.0; N];
    let names = l.names;
    for (((slot, slope), sigma), name) in weighted.iter_mut().zip(g).zip(u).zip(names) {
        if (full || sigma > T::ZERO) && (!slope.is_finite() || !T::from_f64(slope).is_finite()) {
            return Err(unavailable(name));
        }
        *slot = if sigma > T::ZERO {
            slope * sigma.to_f64()
        } else {
            0.0
        };
    }
    let mut sd = 0.0;
    for j in 0..N {
        let mut term = 0.0;
        for (row, w) in l.l.iter().zip(weighted) {
            term += at(row, j) * w;
        }
        sd = libm::hypot(sd, term);
    }
    let sd = T::from_f64(sd);
    if !sd.is_finite() {
        return Err(unavailable("input uncertainty overflows output std_dev"));
    }
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev: sd,
            warning,
        },
        gradient: g.map(T::from_f64),
    })
}
pub(crate) fn limits<const N: usize>(
    v: [f64; N],
    u: [f64; N],
    names: [&'static str; N],
    bounded: [bool; N],
) -> Option<Warning> {
    for (((v, u), name), bounded) in v.into_iter().zip(u).zip(names).zip(bounded) {
        if bounded && u > 0.0 && v - 2.0 * u <= 0.0 {
            return Some(near(name));
        }
    }
    None
}

/// Forward analytic differentiation, used only by uncertain calls.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Jet<const N: usize> {
    pub(crate) v: f64,
    pub(crate) g: [f64; N],
}
impl<const N: usize> Jet<N> {
    pub(crate) fn constant(v: f64) -> Self {
        Self { v, g: [0.0; N] }
    }
    pub(crate) fn variable(v: f64, i: usize) -> Self {
        let mut result = Self::constant(v);
        if let Some(g) = result.g.get_mut(i) {
            *g = 1.0;
        }
        result
    }
    fn chain(self, v: f64, slope: f64) -> Self {
        Self {
            v,
            g: self.g.map(|g| if g.abs() > 0.0 { g * slope } else { 0.0 }),
        }
    }
    pub(crate) fn sqrt(self) -> Self {
        let v = libm::sqrt(self.v);
        self.chain(v, 0.5 / v)
    }
    pub(crate) fn ln(self) -> Self {
        self.chain(libm::log(self.v), 1.0 / self.v)
    }
    pub(crate) fn atan2(self, x: Self) -> Self {
        let den = self.v * self.v + x.v * x.v;
        Self {
            v: libm::atan2(self.v, x.v),
            g: core::array::from_fn(|i| (x.v * at(&self.g, i) - self.v * at(&x.g, i)) / den),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{finish, inputs};

    #[test]
    fn propagation_keeps_zero_deviation_and_large_correlated_uncertainty() {
        let independent = inputs([0.0_f64, 1.0], ["a", "b"], None).unwrap();
        let propagated = finish(
            1.0,
            [1.0e200, 1.0],
            [0.0, 1.0],
            &independent,
            None,
            false,
        )
        .unwrap();
        assert_eq!(propagated.output.std_dev, 1.0);

        let correlated = inputs(
            [1.0, 1.0],
            ["a", "b"],
            Some([[1.0, -0.5], [-0.5, 1.0]]),
        )
        .unwrap();
        let propagated = finish(
            1.0,
            [1.0e200, 1.0e200],
            [1.0, 1.0],
            &correlated,
            None,
            false,
        )
        .unwrap();
        assert!((propagated.output.std_dev / 1.0e200_f64 - 1.0_f64).abs() < 1.0e-15);

        let ordinary = finish(1.0, [2.0, 3.0], [0.1, 0.2], &independent, None, false).unwrap();
        assert!((ordinary.output.std_dev - libm::sqrt(0.4)).abs() < 1.0e-15);
    }
}
fn product_rule(a: f64, b: f64, c: f64, d: f64) -> f64 {
    a * b + c * d
}
fn quotient_rule(a: f64, b: f64, c: f64, d: f64) -> f64 {
    (a * b - c * d) / (b * b)
}
impl<const N: usize> core::ops::Add for Jet<N> {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self {
            v: self.v + b.v,
            g: core::array::from_fn(|i| at(&self.g, i) + at(&b.g, i)),
        }
    }
}
impl<const N: usize> core::ops::Sub for Jet<N> {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self {
            v: self.v - b.v,
            g: core::array::from_fn(|i| at(&self.g, i) - at(&b.g, i)),
        }
    }
}
impl<const N: usize> core::ops::Mul for Jet<N> {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        Self {
            v: self.v * b.v,
            g: core::array::from_fn(|i| product_rule(at(&self.g, i), b.v, self.v, at(&b.g, i))),
        }
    }
}
impl<const N: usize> core::ops::Div for Jet<N> {
    type Output = Self;
    fn div(self, b: Self) -> Self {
        Self {
            v: self.v / b.v,
            g: core::array::from_fn(|i| quotient_rule(at(&self.g, i), b.v, self.v, at(&b.g, i))),
        }
    }
}
impl<const N: usize> core::ops::Neg for Jet<N> {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            v: -self.v,
            g: self.g.map(|g| -g),
        }
    }
}

impl core::error::Error for UncertainError {}

macro_rules! measured {
    ($call:ident, $($arg:ident),+) => {
        $call([$($arg.value()),+], [$($arg.std_dev()),+], None, false)
    };
}
pub(crate) use measured;
