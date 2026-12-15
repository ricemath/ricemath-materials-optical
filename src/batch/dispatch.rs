//! Run-time dispatch metadata and the scalar comparison hook.
/// Return the active batch kernel name: `"scalar"`, or `"avx2"` with the feature `simd` on a
/// processor that runs AVX2 with `std`. Without `std`, this returns `"scalar"`.
/// # Usage
/// Use to identify the implementation. This call allocates nothing.
/// # Examples
/// ```
/// assert!(["scalar", "avx2"].contains(&ricemath_materials_optical::batch_kernel()));
/// ```
/// # See also
/// [`super::absorption_coefficient_batch`], [`super::photon_energy_ev_batch`].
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
/// [`super::absorption_coefficient_batch`], [`super::photon_energy_ev_batch`].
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
/// ricemath_materials_optical::batch::batch_force_scalar(true);
/// # #[cfg(feature = "simd")]
/// ricemath_materials_optical::batch::batch_force_scalar(false);
/// ```
/// # See also
/// [`batch_kernel`].
#[cfg(feature = "simd")]
#[doc(hidden)]
pub fn batch_force_scalar(on: bool) {
    crate::simd::force_scalar(on);
}
