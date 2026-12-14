//! Slice conversions with scalar lane results and no allocation.
//!
//! All inputs and the output must have the length of the first input.
//! Lengths are checked before any write. A bad lane does not stop later lanes.
//! The scalar function defines the units, input rules and exact result bits.

mod kernel;

use core::fmt;

use crate::{Error, Float, optical};

/// A slice length differs from the first input length. No output was written.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BatchError {
    /// The argument with the wrong length.
    pub name: &'static str,
    /// The length of the first input.
    pub expected: usize,
    /// The length of the named argument.
    pub actual: usize,
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} has length {}, expected {}",
            self.name, self.actual, self.expected
        )
    }
}

#[cfg(feature = "std")]
impl std::error::Error for BatchError {}

fn length(name: &'static str, expected: usize, actual: usize) -> Result<(), BatchError> {
    if expected != actual {
        return Err(BatchError {
            name,
            expected,
            actual,
        });
    }
    Ok(())
}

/// The active batch kernel: `"scalar"`.
///
/// # Usage
/// Use to report which kernel runs the batch functions.
/// # Examples
/// ```
/// assert_eq!(ricemath_materials_optical::batch_kernel(), "scalar");
/// ```
/// # See also
/// [`photon_energy_ev_batch`].
#[must_use]
pub const fn batch_kernel() -> &'static str {
    "scalar"
}

/// Convert each wavelength in um to photon energy in eV.
///
/// # Usage
/// Supply one output slot per wavelength. Each slot receives the scalar result.
/// # Errors
/// Returns [`BatchError`] for a wrong output length, before any write.
/// Lane errors are those of [`optical::photon_energy_ev`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{photon_energy_ev, photon_energy_ev_batch};
/// let mut out = [Ok(0.0_f64); 2];
/// photon_energy_ev_batch(&[1.0, -1.0], &mut out).unwrap();
/// assert_eq!(out[0], photon_energy_ev(1.0));
/// assert!(out[1].is_err());
/// ```
/// # See also
/// [`wavelength_um_batch`], [`batch_kernel`].
pub fn photon_energy_ev_batch<T: Float>(
    lambda_um: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    length("out", lambda_um.len(), out.len())?;
    kernel::unary(lambda_um, out, optical::photon_energy_ev);
    Ok(())
}

/// Convert each photon energy in eV to wavelength in um.
///
/// # Usage
/// Supply one output slot per energy. Each slot receives the scalar result.
/// # Errors
/// Returns [`BatchError`] for a wrong output length, before any write.
/// Lane errors are those of [`optical::wavelength_um`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{wavelength_um, wavelength_um_batch};
/// let mut out = [Ok(0.0_f32)];
/// wavelength_um_batch(&[2.0], &mut out).unwrap();
/// assert_eq!(out[0], wavelength_um(2.0));
/// ```
/// # See also
/// [`photon_energy_ev_batch`], [`batch_kernel`].
pub fn wavelength_um_batch<T: Float>(
    energy_ev: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    length("out", energy_ev.len(), out.len())?;
    kernel::unary(energy_ev, out, optical::wavelength_um);
    Ok(())
}

/// Compute `4 pi k / lambda` for each pair, in the inverse unit of wavelength.
///
/// # Usage
/// Supply equal length slices. Each output slot receives the scalar result.
/// # Errors
/// Returns [`BatchError`] for a wrong `lambda` length, then for a wrong `out`
/// length, before any write. Lane errors are those of [`optical::absorption_coefficient`].
/// # Examples
/// ```
/// use ricemath_materials_optical::absorption_coefficient_batch;
/// let mut out = [Ok(1.0_f64)];
/// absorption_coefficient_batch(&[0.0], &[1.0], &mut out).unwrap();
/// assert_eq!(out[0], Ok(0.0));
/// ```
/// # See also
/// [`photon_energy_ev_batch`], [`batch_kernel`].
pub fn absorption_coefficient_batch<T: Float>(
    k: &[T],
    lambda: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    length("lambda", k.len(), lambda.len())?;
    length("out", k.len(), out.len())?;
    kernel::binary(k, lambda, out, optical::absorption_coefficient);
    Ok(())
}
