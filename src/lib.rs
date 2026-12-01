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
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the module [`mod@sellmeier`] is written. Each other module holds the description of
//! the items that a row writes; functions are called by their module path, for example
//! `ricemath_materials_optical::sellmeier::sellmeier`.
//!
//! Wavelengths are in the unit of the coefficients: micrometres for the coefficients of
//! refractiveindex.info and of the built-in records. Frequencies of the permittivity models
//! are in any one unit. The crate is `no_std` without the default feature `std`. It allocates
//! nothing. All float math goes through `libm`, so results are the same bits on every
//! platform.
//!
//! ```
//! use ricemath_materials_optical::sellmeier::sellmeier_derivatives;
//! // Test numbers: a three-term Sellmeier model of a silica-like glass at 1.55 um.
//! let terms = [[0.696_166_3_f64, 0.068_404_3], [0.407_942_6, 0.116_241_4], [0.897_479_4, 9.896_161]];
//! let [n, dn, d2n] = sellmeier_derivatives(1.55, 0.0, &terms).unwrap();
//! assert!(n > 1.44 && n < 1.45);
//! assert!(dn < 0.0 && d2n < 0.0);
//! ```
#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod float;

pub mod complex;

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

pub use complex::Complex;
pub use error::Error;
pub use float::Float;

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the items that the other rows wrote.
pub use sellmeier::{sellmeier, sellmeier_derivatives, sellmeier2};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
