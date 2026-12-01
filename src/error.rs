//! The error type of every function, and the shared input and result checks.
//!
//! Design point G3 (`PLAN.md`). The checks are crate-internal: a function checks its
//! arguments first, in the order of its signature, and computes nothing before they pass.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An argument is not valid: NaN, infinite, outside the domain of the function, a slice
    /// of the wrong length, or a text that does not follow the format. `name` is the
    /// argument as in the signature (`"lambda"`, `"terms"`, `"text"`).
    InvalidInput {
        /// The name of the argument, as in the signature.
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The arguments are valid, but the model has no finite value there: the wavelength is
    /// at a resonance (a pole of the model), `n^2` is not positive (no real refractive
    /// index), or a result is not a finite value of the float type.
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error [`Error::InvalidInput`] with `name` and `reason`.
pub(crate) const fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// The error [`Error::NoValue`] with `reason`.
pub(crate) const fn no_value(reason: &'static str) -> Error {
    Error::NoValue { reason }
}

/// The input rule of a float argument (design point G4 of `PLAN.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rule {
    /// `P`: finite and greater than 0 (a wavelength, a frequency of the light).
    Positive,
    /// `N`: finite and greater than or equal to 0 (a resonance, a damping, a strength).
    NonNegative,
    /// `F`: finite, any sign (a coefficient of a fitted model, an exponent).
    Finite,
}

impl Rule {
    fn holds<T: Float>(self, v: T) -> bool {
        v.is_finite()
            && match self {
                Self::Positive => v > T::ZERO,
                Self::NonNegative => v >= T::ZERO,
                Self::Finite => true,
            }
    }

    const fn reason(self) -> &'static str {
        match self {
            Self::Positive => "must be finite and greater than 0",
            Self::NonNegative => "must be finite and not negative",
            Self::Finite => "must be finite",
        }
    }
}

/// Checks `v` against `rule`; returns `v` or [`Error::InvalidInput`] with `name`.
pub(crate) fn check<T: Float>(name: &'static str, v: T, rule: Rule) -> Result<T, Error> {
    if rule.holds(v) {
        Ok(v)
    } else {
        Err(invalid(name, rule.reason()))
    }
}

/// Checks each row of a slice of rows (`[T; N]`, for example the `[b, c]` terms of a
/// Sellmeier model) against the rules of its columns, row by row and column by column;
/// the error names the slice (`name`).
pub(crate) fn check_rows<T: Float, const N: usize>(
    name: &'static str,
    rows: &[[T; N]],
    rules: [Rule; N],
) -> Result<(), Error> {
    for row in rows {
        for (&v, rule) in row.iter().zip(rules) {
            if !rule.holds(v) {
                return Err(invalid(name, rule.reason()));
            }
        }
    }
    Ok(())
}

/// Returns `v` when it is finite, else [`Error::NoValue`] (an overflow).
pub(crate) fn finite<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(no_value("the result is not a finite value of the type"))
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, Rule, check, check_rows, finite, invalid, no_value};

    #[test]
    fn checks() {
        assert_eq!(check("l", 2.5_f64, Rule::Positive), Ok(2.5));
        assert!(matches!(
            check("l", 0.0_f64, Rule::Positive),
            Err(Error::InvalidInput { name: "l", .. })
        ));
        assert!(check("v", 0.0_f32, Rule::NonNegative).is_ok());
        assert!(check("v", -1e-30_f32, Rule::NonNegative).is_err());
        assert!(check("a", -3.0_f64, Rule::Finite).is_ok());
        assert!(check("a", f64::NAN, Rule::Finite).is_err());
        assert!(check("a", f32::NEG_INFINITY, Rule::Finite).is_err());
        assert!(check("v", f64::INFINITY, Rule::NonNegative).is_err());
        assert!(check("l", f32::NAN, Rule::Positive).is_err());
    }

    #[test]
    fn row_checks() {
        let rules = [Rule::Finite, Rule::NonNegative];
        assert_eq!(
            check_rows("terms", &[[1.0_f64, 0.0], [-2.0, 3.0]], rules),
            Ok(())
        );
        assert_eq!(check_rows::<f64, 2>("terms", &[], rules), Ok(()));
        assert_eq!(
            check_rows("terms", &[[1.0_f64, 0.0], [2.0, -3.0]], rules),
            Err(invalid("terms", "must be finite and not negative"))
        );
        assert!(check_rows("terms", &[[f32::NAN, 1.0]], rules).is_err());
    }

    #[test]
    fn value_checks() {
        assert_eq!(finite(0.5_f64), Ok(0.5));
        assert!(matches!(finite(f64::INFINITY), Err(Error::NoValue { .. })));
        assert!(finite(f32::NAN).is_err());
        assert_eq!(no_value("r"), Error::NoValue { reason: "r" });
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "l",
            reason: "r",
        };
        assert_eq!(e.to_string(), "invalid input l: r");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
