//! Slice conversions with scalar lane results, for `f32` and `f64`.
//! Lengths are checked before any output is written. Each lane uses the scalar
//! input rules and operation order. SI defining constants are as recalled in
//! `spec/optical.yaml`; no additional source text was read.
use crate::{Error, Float};
use core::fmt;
mod kernel;

/// A batch shape error. Scalar input errors are stored in the output lanes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// A slice has a different length from the first input slice.
    LengthMismatch {
        /// The mismatched argument.
        name: &'static str,
        /// The length of the first input slice.
        expected: usize,
        /// The length of the mismatched argument.
        actual: usize,
    },
}
impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch {
                name,
                expected,
                actual,
            } => write!(f, "{name}: expected {expected} lanes, got {actual}"),
        }
    }
}
impl core::error::Error for BatchError {}

fn length(name: &'static str, expected: usize, actual: usize) -> Result<(), BatchError> {
    if actual != expected {
        return Err(BatchError::LengthMismatch {
            name,
            expected,
            actual,
        });
    }
    Ok(())
}

/// Compute `4 pi k / lambda` for each lane, with the scalar operation order.
/// # Usage
/// Supply equal length slices. `k` is finite and nonnegative; `lambda` is finite
/// and positive. Output errors are those of [`crate::absorption_coefficient`].
/// # Errors
/// Returns [`BatchError`] for unequal lengths, checking `lambda` before `out`,
/// and writes nothing. Otherwise each lane stores its scalar value or [`Error`],
/// including `InvalidInput` and `NoValue`.
/// # Examples
/// ```
/// use ricemath_materials_optical::absorption_coefficient_batch;
/// let mut out = [Ok(1.0_f64)];
/// absorption_coefficient_batch(&[0.0], &[1.0], &mut out).unwrap();
/// assert_eq!(out, [Ok(0.0)]);
/// ```
/// # See also
/// [`crate::absorption_coefficient`], [`photon_energy_ev_batch`].
pub fn absorption_coefficient_batch<T: Float>(
    k: &[T],
    lambda: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    length("lambda", k.len(), lambda.len())?;
    length("out", k.len(), out.len())?;
    kernel::run(
        k.iter()
            .zip(lambda)
            .map(|(&k, &l)| crate::absorption_coefficient(k, l)),
        out,
    );
    Ok(())
}

/// Compute photon energy in eV from each vacuum wavelength in um: `hc / (e lambda)`.
/// # Usage
/// Supply equal length slices. Each wavelength must be finite and positive.
/// Uses the exact scalar operation order, for `f32` and `f64`.
/// # Errors
/// Returns [`BatchError`] for unequal lengths and writes nothing. Otherwise
/// each lane stores the value or [`Error`] of [`crate::photon_energy_ev`],
/// including `InvalidInput` and `NoValue`.
/// # Examples
/// ```
/// use ricemath_materials_optical::photon_energy_ev_batch;
/// let mut out = [Ok(0.0_f32); 2];
/// photon_energy_ev_batch(&[1.0, -1.0], &mut out).unwrap();
/// assert!(out[0].is_ok() && out[1].is_err());
/// ```
/// # See also
/// [`crate::photon_energy_ev`], [`absorption_coefficient_batch`].
pub fn photon_energy_ev_batch<T: Float>(
    lambda_um: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    length("out", lambda_um.len(), out.len())?;
    kernel::run(lambda_um.iter().map(|&l| crate::photon_energy_ev(l)), out);
    Ok(())
}

/// Return the active batch kernel name: `"scalar"`.
/// # Usage
/// Use to identify the implementation. This call allocates nothing.
/// # Examples
/// ```
/// assert_eq!(ricemath_materials_optical::batch_kernel(), "scalar");
/// ```
/// # See also
/// [`absorption_coefficient_batch`], [`photon_energy_ev_batch`].
#[must_use]
pub const fn batch_kernel() -> &'static str {
    "scalar"
}
