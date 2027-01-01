//! Citation key from the unread specification: Linear (read: none; locator: missing).
//! Linear interpolation of a table of n and k over the wavelength, and the Kramers-Kronig sum over a table.
//!
//! The specification is in `spec/tabulated.yaml` and the tests are in `tests/tabulated.rs`.
//!
//! Items (the spec file holds the formulas, the input rules, the citations and the routes):
//!
//! ```text
//! ///
/// The caller chooses `f32` or `f64`; table values and interpolation arithmetic use that type.
pub fn interpolate_nk<T: Float>(lambda: T, table: &[[T; 3]]) -> Result<Complex<T>, Error>
//! ```
//!
//! Input rules and method (design point G4):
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

/// Tells you the refractive index and the absorption of a material at one wavelength, when you
/// have a table of measured values. Use it for measured data.
///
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
/// # How it fits
///
/// Load the rows with [`parse_tabulated`](crate::loader::parse_tabulated). Pass `k` to
/// [`absorption_coefficient`](crate::optical::absorption_coefficient). For formula data, use
/// [`evaluate`](crate::formula::evaluate) instead. Background: [linear
/// interpolation](https://en.wikipedia.org/wiki/Linear_interpolation).
///
/// # See also
///
/// - [`crate::loader::parse_tabulated`]: reads the rows from text.
/// - [`crate::optical::absorption_coefficient`]: absorption from `k`.
///
/// # References
///
/// - Method: `docs/methods/tabulated.md#interpolate_nk`.
/// - Sources: definition in this library, see the method section.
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

/// Gives the real part of the permittivity from a table of the imaginary part (the loss), by a
/// causality relation (a Hilbert-transform pair). Use it when you measured the loss and need the
/// bending.
///
/// Real permittivity from piecewise-linear loss rows `[energy, eps2]`, zero outside the table.
/// Computes `eps_inf + (2/pi) PV integral x eps2(x)/(x²-energy²) dx` in one energy unit.
/// Adjacent logarithms are gathered at nodes; `(energy-x) ln|energy-x|` is zero at a node.
///
/// # Usage
/// Supply at least two rows with positive, strictly increasing energies and nonnegative loss.
/// `energy` must be positive and finite; `eps_inf` must be finite. Rules are checked in that
/// order, then all rows, the row count, and strict ordering, before evaluation.
///
/// # Errors
/// Returns [`Error::InvalidInput`] naming `energy`, `eps_inf` or `table` for a broken rule.
/// Returns [`Error::NoValue`] at a table endpoint with positive loss, or for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_materials_optical::tabulated::kk_eps1;
/// let table = [[1.0_f64, 0.0], [2.0, 1.0], [3.0, 0.0]]; // Test numbers.
/// assert!(kk_eps1(0.5, 1.0, &table).unwrap() > 1.0);
/// ```
///
/// # How it fits
///
/// Compare [`interpolate_nk`], which interpolates `n` and `k`
/// directly. See the [causal relations of Kramers and
/// Kronig](https://en.wikipedia.org/wiki/Kramers%E2%80%93Kronig_relations) for the background.
///
/// # See also
/// [`interpolate_nk`] interpolates refractive indices rather than transforming loss.
///
/// # References
///
/// - Method: `docs/methods/tabulated.md#kk_eps1`.
/// - Sources: derived in this library, see the method section.
pub fn kk_eps1<T: Float>(energy: T, eps_inf: T, table: &[[T; 2]]) -> Result<T, Error> {
    use crate::error::{finite, no_value};
    let energy = check("energy", energy, Rule::Positive)?;
    let eps_inf = check("eps_inf", eps_inf, Rule::Finite)?;
    check_rows("table", table, [Rule::Positive, Rule::NonNegative])?;
    let &[[first, y_first], .., [last, y_last]] = table else {
        return Err(invalid("table", "needs at least 2 rows"));
    };
    if !table
        .windows(2)
        .all(|w| matches!(w, [[a, _], [b, _]] if a < b))
    {
        return Err(invalid("table", "the energies must increase strictly"));
    }
    if ((energy - first).abs() <= T::ZERO && y_first > T::ZERO)
        || ((energy - last).abs() <= T::ZERO && y_last > T::ZERO)
    {
        return Err(no_value("the endpoint integral diverges"));
    }
    if table.iter().all(|&[_, y]| y.abs() <= T::ZERO) {
        return Ok(eps_inf);
    }
    let mut sum = y_last - y_first;
    let mut previous = T::ZERO;
    for w in table.windows(2) {
        if let &[[a, ya], [b, yb]] = w {
            let slope = (yb - ya) / (b - a);
            let edge = if (a - first).abs() <= T::ZERO {
                -ya
            } else {
                T::ZERO
            };
            sum = sum + kk_node(energy, a, edge, previous - slope);
            previous = slope;
        }
    }
    sum = sum + kk_node(energy, last, y_last, previous);
    finite((T::TWO / T::PI).fma(sum, eps_inf))
}

// Signed endpoint loss is zero at interior nodes; slope is left slope minus right slope.
fn kk_node<T: Float>(energy: T, x: T, loss: T, slope: T) -> T {
    let minus = (loss + slope * (energy - x)) * T::HALF;
    let plus = (loss - slope * (x + energy)) * T::HALF;
    let log_term = |coefficient: T, argument: T| {
        if coefficient.abs() <= T::ZERO {
            T::ZERO
        } else {
            coefficient * argument.abs().ln()
        }
    };
    log_term(minus, x - energy) + log_term(plus, x + energy)
}

#[rustfmt::skip]
#[path = "generated/tabulated.rs"]
mod forms;
pub use forms::*;
