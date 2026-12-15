//! Scalar batch conversions; constants and input rules follow `spec/optical.yaml`.
use crate::{Error, Float, absorption_coefficient, photon_energy_ev};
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
        let Self::LengthMismatch {
            name,
            expected,
            actual,
        } = self;
        write!(f, "{name}: expected {expected} lanes, got {actual}")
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
/// Supply equal lengths, finite nonnegative `k`, and finite positive `lambda`.
/// # Errors
/// Unequal lengths return [`BatchError`] without writes; `lambda` is checked first.
/// Each lane stores the scalar value or [`Error`] of [`crate::absorption_coefficient`].
/// # Examples
/// ```
/// use ricemath_materials_optical::absorption_coefficient_batch;
/// let mut out = [Ok(1.0_f64)];
/// absorption_coefficient_batch(&[0.0], &[1.0], &mut out).unwrap();
/// assert_eq!(out, [Ok(0.0)]);
/// ```
/// # See also
/// [`crate::absorption_coefficient`].
pub fn absorption_coefficient_batch<T: Float>(
    k: &[T],
    lambda: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    length("lambda", k.len(), lambda.len())?;
    length("out", k.len(), out.len())?;
    let lanes = k
        .iter()
        .zip(lambda)
        .map(|(&k, &l)| absorption_coefficient(k, l));
    kernel::run(lanes, out);
    Ok(())
}

/// Compute photon energy in eV from each vacuum wavelength in um: `hc / (e lambda)`.
/// # Usage
/// Supply equal lengths and finite positive wavelengths (`f32` or `f64`).
/// # Errors
/// Unequal lengths return [`BatchError`] without writes. Each lane stores the
/// scalar value or [`Error`] of [`crate::photon_energy_ev`].
/// # Examples
/// ```
/// use ricemath_materials_optical::photon_energy_ev_batch;
/// let mut out = [Ok(0.0_f32); 2];
/// photon_energy_ev_batch(&[1.0, -1.0], &mut out).unwrap();
/// assert!(out[0].is_ok() && out[1].is_err());
/// ```
/// # See also
/// [`crate::photon_energy_ev`].
pub fn photon_energy_ev_batch<T: Float>(
    lambda_um: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    length("out", lambda_um.len(), out.len())?;
    kernel::run(lambda_um.iter().map(|&l| photon_energy_ev(l)), out);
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
