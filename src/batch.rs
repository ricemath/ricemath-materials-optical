//! Scalar batch conversions; SI defining constants and input rules follow `spec/optical.yaml`.
use crate::{Error, Float, absorption_coefficient, photon_energy_ev};
use core::fmt;
mod dispatch;
mod kernel;
#[cfg(feature = "simd")]
#[doc(hidden)]
pub use dispatch::batch_force_scalar;
pub use dispatch::batch_kernel;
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
    (actual == expected)
        .then_some(())
        .ok_or(BatchError::LengthMismatch {
            name,
            expected,
            actual,
        })
}
/// Computes the absorption for each pair of extinction coefficient and wavelength.
///
/// Compute `4 pi k / lambda` for each lane, with the scalar operation order.
/// # Usage
/// Supply equal lengths, finite nonnegative `k`, and finite positive `lambda`.
/// # Errors
/// Length errors write nothing (`lambda` checked first); lanes store scalar values or `InvalidInput`/`NoValue`.
/// # Examples
/// ```
/// ricemath_materials_optical::absorption_coefficient_batch(&[0.0], &[1.0], &mut [Ok(0.0_f64)]).unwrap();
/// ```
///
/// # How it fits
///
/// It does the work of [`absorption_coefficient`] for
/// many values. [`batch_kernel`] tells which code runs it.
///
/// # See also
/// [`crate::absorption_coefficient`].
///
/// # References
///
/// - Sources: Same method as `absorption_coefficient`.
pub fn absorption_coefficient_batch<T: Float>(
    k: &[T],
    lambda: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    length("lambda", k.len(), lambda.len())?;
    length("out", k.len(), out.len())?;
    if kernel::absorption_simd(k, lambda, out) {
        return Ok(());
    }
    let lanes = k
        .iter()
        .zip(lambda)
        .map(|(&k, &l)| absorption_coefficient(k, l));
    kernel::run(lanes, out);
    Ok(())
}
/// Converts each vacuum wavelength in micrometres to photon energy in eV.
///
/// Compute photon energy in eV from each vacuum wavelength in um: `hc / (e lambda)`.
/// # Usage
/// Supply equal lengths and finite positive wavelengths (`f32` or `f64`).
/// # Errors
/// Length errors write nothing; lanes store scalar values or `InvalidInput`/`NoValue`.
/// # Examples
/// ```
/// ricemath_materials_optical::photon_energy_ev_batch(&[1.0, -1.0], &mut [Ok(0.0_f32); 2]).unwrap();
/// ```
///
/// # How it fits
///
/// It does the work of [`photon_energy_ev`] for many values.
/// [`batch_kernel`] tells which code runs it.
///
/// # See also
/// [`crate::photon_energy_ev`].
///
/// # References
///
/// - Sources: Same method as `photon_energy_ev`.
pub fn photon_energy_ev_batch<T: Float>(
    lambda_um: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    length("out", lambda_um.len(), out.len())?;
    if kernel::energy_simd(lambda_um, out) {
        return Ok(());
    }
    kernel::run(lambda_um.iter().map(|&l| photon_energy_ev(l)), out);
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
