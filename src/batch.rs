//! Scalar batch conversions; SI defining constants and input rules follow `spec/optical.yaml`.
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
    (actual == expected)
        .then_some(())
        .ok_or(BatchError::LengthMismatch {
            name,
            expected,
            actual,
        })
}
/// Compute `4 pi k / lambda` for each lane, with the scalar operation order.
/// # Usage
/// Supply equal lengths, finite nonnegative `k`, and finite positive `lambda`.
/// # Errors
/// Length errors write nothing (`lambda` checked first); lanes store scalar values or `InvalidInput`/`NoValue`.
/// # Examples
/// ```
/// ricemath_materials_optical::absorption_coefficient_batch(&[0.0], &[1.0], &mut [Ok(0.0_f64)]).unwrap();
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
/// Compute photon energy in eV from each vacuum wavelength in um: `hc / (e lambda)`.
/// # Usage
/// Supply equal lengths and finite positive wavelengths (`f32` or `f64`).
/// # Errors
/// Length errors write nothing; lanes store scalar values or `InvalidInput`/`NoValue`.
/// # Examples
/// ```
/// ricemath_materials_optical::photon_energy_ev_batch(&[1.0, -1.0], &mut [Ok(0.0_f32); 2]).unwrap();
/// ```
/// # See also
/// [`crate::photon_energy_ev`].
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
/// Return the active batch kernel name: `"scalar"`, or `"avx2"` with the feature `simd` on a
/// processor that runs AVX2 with `std`. Without `std`, this returns `"scalar"`.
/// # Usage
/// Use to identify the implementation. This call allocates nothing.
/// # Examples
/// ```
/// assert!(["scalar", "avx2"].contains(&ricemath_materials_optical::batch_kernel()));
/// ```
/// # See also
/// [`absorption_coefficient_batch`], [`photon_energy_ev_batch`].
#[cfg(feature = "simd")]
#[must_use]
pub fn batch_kernel() -> &'static str {
    if crate::simd::active() {
        "avx2"
    } else {
        "scalar"
    }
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
#[cfg(not(feature = "simd"))]
#[must_use]
pub const fn batch_kernel() -> &'static str {
    "scalar"
}
/// Test hook: with `true` the batch functions use the scalar kernel; `false` restores the
/// run-time choice. The setting is global to the process.
/// # Usage
/// Use in tests that compare the kernels.
/// # Examples
/// ```
/// # #[cfg(feature = "simd")]
/// ricemath_materials_optical::batch_force_scalar(true);
/// # #[cfg(feature = "simd")]
/// ricemath_materials_optical::batch_force_scalar(false);
/// ```
/// # See also
/// [`batch_kernel`].
#[cfg(feature = "simd")]
#[doc(hidden)]
pub fn batch_force_scalar(on: bool) {
    crate::simd::force_scalar(on);
}
