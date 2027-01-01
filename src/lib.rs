//! Optical dispersion of materials for Rust: the refractive index and the complex permittivity
//! of the common dispersion models, for `f32` and `f64`.
//!
//! Release 0.1 holds the Sellmeier models and the other formulas of the refractiveindex.info
//! database (formulas 1 to 9: Sellmeier, polynomial, the general formula 4, Cauchy, gases,
//! Herzberger, the Lorentz-Lorenz form, the exotic form) and the Conrady formula; the
//! Drude, Lorentz, Drude-Lorentz and Brendel-Bormann permittivity models; the conversions
//! between `n + i k` and the permittivity, the absorption coefficient and the photon energy;
//! the group index, the group velocity dispersion, the dispersion parameter and the Abbe
//! number; linear interpolation of tabulated `n` and `k`; a reader for refractiveindex.info
//! YAML files that allocates nothing; and a small set of material coefficients from papers in
//! the layout of the CC0 refractiveindex.info database. Every float function is generic over
//! the sealed trait [`Float`] and returns a value or an [`Error`].
//!
//! Every baseline function is in its own module and is also re-exported at the crate root, for
//! example `ricemath_materials_optical::sellmeier::sellmeier` and
//! `ricemath_materials_optical::sellmeier`. The supplementary functions
//! `optical::extinction_coefficient`, `optical::wavenumber_per_cm`,
//! `optical::wavelength_from_wavenumber_um`, `optical::frequency_thz`,
//! `optical::wavelength_from_frequency_um` and `tabulated::kk_eps1` are reached only through
//! their module path. `materials::material` takes a position, `materials::find` a name, and
//! `materials::refractive_index` a `&Material`, not an index.
//!
//! Wavelengths are in the unit of the coefficients: micrometres for the coefficients of
//! refractiveindex.info and of the built-in records. Frequencies of the permittivity models
//! are in any one unit. The crate is `no_std` without the default feature `std`. It allocates
//! nothing. All float math goes through `libm`, so results are the same bits on every
//! platform. The crate has two dependencies: `libm`, for the elementary functions, and
//! `ricemath-core`, the shared number crate, for the measured-value and fraction types.
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! ```
//! use ricemath_materials_optical::sellmeier::sellmeier_derivatives;
//! // Test numbers: a three-term Sellmeier model of a silica-like glass at 1.55 um.
//! let terms = [[0.696_166_3_f64, 0.068_404_3], [0.407_942_6, 0.116_241_4], [0.897_479_4, 9.896_161]];
//! let [n, dn, d2n] = sellmeier_derivatives(1.55, 0.0, &terms).unwrap();
//! assert!(n > 1.44 && n < 1.45);
//! assert!(dn < 0.0 && d2n < 0.0);
//! ```
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod float;
mod number;

pub mod complex;

pub mod batch;
pub mod brendel_bormann;
pub mod cauchy;
pub mod derived;
pub mod forms;
pub mod formula;
pub mod loader;
pub mod materials;
pub mod optical;
pub mod oscillator;
pub mod polynomial;
pub mod sellmeier;
pub mod tabulated;

#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

pub use complex::Complex;
pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};

// Root-level re-exports of the public functions and items of the modules, in the order of the
// modules above.
pub use batch::{BatchError, absorption_coefficient_batch, batch_kernel, photon_energy_ev_batch};
pub use brendel_bormann::brendel_bormann;
pub use cauchy::{cauchy, conrady, herzberger};
pub use derived::{abbe_number, dispersion_parameter, group_index, group_velocity_dispersion};
pub use forms::{exotic, gas, retro};
pub use formula::evaluate;
pub use loader::{FormulaEntry, parse_formula, parse_tabulated};
pub use materials::{MATERIALS, Material, find, material, refractive_index};
pub use optical::{
    absorption_coefficient, nk_from_permittivity, permittivity_from_nk, photon_energy_ev,
    wavelength_um,
};
pub use oscillator::{drude, drude_lorentz, lorentz};
pub use polynomial::{formula4, polynomial};
pub use sellmeier::{sellmeier, sellmeier_derivatives, sellmeier2};
pub use tabulated::interpolate_nk;

pub use brendel_bormann::brendel_bormann_ratio;
pub use cauchy::{cauchy_ratio, conrady_ratio, herzberger_ratio};
pub use derived::{abbe_number_ratio, dispersion_parameter_ratio, group_velocity_dispersion_ratio};
pub use forms::{exotic_ratio, gas_ratio, retro_ratio};
pub use formula::evaluate_ratio;
pub use materials::refractive_index_ratio;
pub use optical::{
    absorption_coefficient_ratio, permittivity_from_nk_ratio, photon_energy_ev_ratio,
    wavelength_um_ratio,
};
pub use oscillator::{drude_lorentz_ratio, drude_ratio, lorentz_ratio};
pub use polynomial::{formula4_ratio, polynomial_ratio};
pub use sellmeier::{sellmeier_derivatives_ratio, sellmeier_ratio, sellmeier2_ratio};
pub use tabulated::interpolate_nk_ratio;

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}

/// Measured values and covariance propagation.
pub mod uncertain;

mod numeric_slope;
