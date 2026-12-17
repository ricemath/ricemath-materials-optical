//! Run-time dispatch metadata and the scalar comparison hook.
/// Return the active batch kernel name: `"scalar"`, `"avx2"` or `"neon"`. With the feature `simd`,
/// ARM64 gives `"neon"`; x86-64 gives `"avx2"` on a processor that runs AVX2 with `std`.
/// # Usage
/// Use to identify the implementation. This call allocates nothing.
/// # Examples
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_materials_optical::batch_kernel()));
/// ```
/// # See also
/// [`super::absorption_coefficient_batch`], [`super::photon_energy_ev_batch`].
#[cfg(feature = "simd")]
#[must_use]
pub fn batch_kernel() -> &'static str {
    if !crate::simd::active() {
        "scalar"
    } else if cfg!(target_arch = "aarch64") {
        "neon"
    } else {
        "avx2"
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
