//! Linear interpolation of a table of n and k over the wavelength.
//!
//! Status: implemented (row `TABULATED-NK`); tests in `tests/tabulated.rs`.
//!
//! Items (the spec file holds the formulas, the input rules, the citations and the routes):
//!
//! ```text
//! pub fn interpolate_nk<T: Float>(lambda: T, table: &[[T; 3]]) -> Result<Complex<T>, Error>
//! ```
//!
//! Input rules and method (the exact text for the row; design point G4 of `PLAN.md`):
//!
//! ```text
//! Rules are checked first, in the order of the signature, with crate::error::check and
//! crate::error::check_rows: P finite and greater than 0, N finite and not negative, F finite. An
//! error of a slice or array names the slice (terms, oscillators, c, table). A zero test is x.abs()
//! <= T::ZERO (no == on floats, no negated comparison).
//!
//! The rows of table are [lambda_i, n_i, k_i] (for example from crate::loader::parse_tabulated).
//! Rules, in this order: lambda P; each row [P, N, N] (name "table"); at least 2 rows ("table");
//! lambda_i strictly increasing ("table"); lambda_1 <= lambda <= lambda_last ("lambda", no
//! extrapolation).
//!
//! Method: lambda = lambda_last gives (n_last, k_last); else the first i with lambda_i <= lambda <
//! lambda_i+1: t = (lambda - lambda_i) / (lambda_i+1 - lambda_i); n = (n_i+1 - n_i).fma(t, n_i); k
//! = (k_i+1 - k_i).fma(t, k_i). Result Complex::new(n, k). A node gives its own row exactly.
//! Iterate with windows or zip, no indexing.
//! ```
//!
//! Errors and values: the function has no `Error::NoValue` case. With the rules above, `t` is in
//! `[0, 1)` and the difference of two values that are finite and not negative is finite, so the
//! result is always finite.

use crate::complex::Complex;
use crate::error::{Error, Rule, check, check_rows, invalid};
use crate::float::Float;

const OUTSIDE: &str = "must be inside the wavelength range of the table";

/// The complex refractive index `n + i k` at `lambda`, by linear interpolation in the
/// wavelength of a table with the rows `[lambda_i, n_i, k_i]`:
/// `n = n_i + t (n_i+1 - n_i)`, `k` likewise, `t = (lambda - lambda_i) / (lambda_i+1 -
/// lambda_i)`, for the interval `lambda_i <= lambda < lambda_i+1`. The last wavelength gives the
/// last row. A node gives its own row. `lambda` and the table use the same unit.
///
/// Rules, in this order: `lambda` P (finite, greater than 0); each row `[P, N, N]` (N: finite,
/// not negative); at least 2 rows; `lambda_i` strictly increasing; `lambda` from the first to
/// the last wavelength (no extrapolation).
///
/// ```
/// use ricemath_materials_optical::tabulated::interpolate_nk;
/// // Test numbers (not a material): the midpoint of one interval.
/// let table = [[1.0_f64, 1.5, 0.25], [2.0, 2.5, 0.75]];
/// let z = interpolate_nk(1.5, &table).unwrap();
/// assert_eq!((z.re, z.im), (2.0, 0.5));
/// ```
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `lambda` when `lambda` breaks its rule or is outside
/// the table; with the name `table` when a row breaks its rule, the table has fewer than 2 rows
/// or the wavelengths do not increase strictly.
///
/// # Usage
///
/// Use with rows `[lambda, n, k]` that you loaded yourself, for example with
/// [`crate::loader::parse_tabulated`].
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::tabulated::interpolate_nk;
/// // Test numbers: the midpoint of two rows.
/// let table = [[1.0_f64, 1.5, 0.0], [2.0, 2.5, 0.5]];
/// let z = interpolate_nk(1.5, &table).unwrap();
/// assert!((z.re - 2.0).abs() <= 4.0 * f64::EPSILON);
/// assert!((z.im - 0.25).abs() <= 4.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// - [`crate::loader::parse_tabulated`]: reads the rows from text.
/// - [`crate::optical::absorption_coefficient`]: absorption from `k`.
pub fn interpolate_nk<T: Float>(lambda: T, table: &[[T; 3]]) -> Result<Complex<T>, Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    check_rows(
        "table",
        table,
        [Rule::Positive, Rule::NonNegative, Rule::NonNegative],
    )?;
    let &[[first, ..], .., [last, n_last, k_last]] = table else {
        return Err(invalid("table", "needs at least 2 rows"));
    };
    let increasing = table
        .iter()
        .zip(table.iter().skip(1))
        .all(|(&[a, ..], &[b, ..])| a < b);
    if !increasing {
        return Err(invalid("table", "the wavelengths must increase strictly"));
    }
    if lambda < first || lambda > last {
        return Err(invalid("lambda", OUTSIDE));
    }
    if lambda >= last {
        return Ok(Complex::new(n_last, k_last));
    }
    table
        .iter()
        .zip(table.iter().skip(1))
        .find(|&(_, &[upper, ..])| lambda < upper)
        .map(|(&[l0, n0, k0], &[l1, n1, k1])| {
            let t = (lambda - l0) / (l1 - l0);
            Complex::new((n1 - n0).fma(t, n0), (k1 - k0).fma(t, k0))
        })
        .ok_or(invalid("lambda", OUTSIDE))
}
