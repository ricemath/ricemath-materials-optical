//! Run-time dispatch metadata and the scalar comparison hook.
/// Tells you which implementation runs the batch functions.
///
/// Return the active batch kernel name: `"scalar"`, `"avx2"` or `"neon"`. With the feature `simd`,
/// ARM64 gives `"neon"`; x86-64 gives `"avx2"` on a processor that runs AVX2 with `std`.
/// # Usage
/// Use to identify the implementation. This call allocates nothing.
/// # Examples
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_materials_optical::batch_kernel()));
/// ```
///
/// # How it fits
///
/// Use it to see which code runs
/// [`absorption_coefficient_batch`](crate::batch::absorption_coefficient_batch) and
/// [`photon_energy_ev_batch`](crate::batch::photon_energy_ev_batch).
///
/// # See also
/// [`super::absorption_coefficient_batch`], [`super::photon_energy_ev_batch`].
///
/// # References
///
/// - Method: `docs/methods/batch.md#batch_kernel`.
/// - Sources: definition in this library, see the method section.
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
/// Tells you which implementation runs the batch functions.
///
/// Return the active batch kernel name: `"scalar"`.
/// # Usage
/// Use to identify the implementation. This call allocates nothing.
/// # Examples
/// ```
/// assert_eq!(ricemath_materials_optical::batch_kernel(), "scalar");
/// ```
///
/// # How it fits
///
/// Use it to see which code runs
/// [`absorption_coefficient_batch`](crate::batch::absorption_coefficient_batch) and
/// [`photon_energy_ev_batch`](crate::batch::photon_energy_ev_batch).
///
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
///
/// # References
///
/// - Method: `docs/methods/batch.md#batch_force_scalar`.
/// - Sources: definition in this library, see the method section.
#[cfg(feature = "simd")]
#[doc(hidden)]
pub fn batch_force_scalar(on: bool) {
    crate::simd::force_scalar(on);
}
