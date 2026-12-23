//! The group index, the group velocity dispersion, the dispersion parameter and the Abbe number.
//!
//! Status: implemented. The test file is `tests/derived.rs`.
//!
//! Items (the spec file holds the formulas, the input rules, the citations and the routes):
//!
//! ```text
//! pub fn group_index<T: Float>(lambda: T, n: T, dn_dlambda: T) -> Result<T, Error>
//! pub fn group_velocity_dispersion<T: Float>(lambda: T, d2n_dlambda2: T) -> Result<T, Error>
//! pub fn dispersion_parameter<T: Float>(lambda: T, d2n_dlambda2: T) -> Result<T, Error>
//! pub fn abbe_number<T: Float>(n_d: T, n_f: T, n_c: T) -> Result<T, Error>
//! ```
//!
//! Input rules and method (design point G4 of `PLAN.md`):
//!
//! ```text
//! Rules are checked first, in the order of the signature, with crate::error::check and
//! crate::error::check_rows: P finite and greater than 0, N finite and not negative, F finite. An
//! error of a slice or array names the slice (terms, oscillators, c, table). A zero test is x.abs()
//! <= T::ZERO (no == on floats, no negated comparison).
//!
//! Take n and its derivatives from crate::sellmeier::sellmeier_derivatives or any model; lambda in
//! um, dn/dlambda in 1/um, d2n/dlambda2 in 1/um^2.
//!
//! group_index: n_g = n - lambda dn/dlambda. Rules: lambda P, n P, dn_dlambda F. Method:
//! (-lambda).fma(dn_dlambda, n) (one rounding).
//!
//! group_velocity_dispersion: beta2 = lambda^3 d2n / (2 pi c^2) in ps^2/km (c = 299.792458 um/ps).
//! Rules: lambda P, d2n_dlambda2 F. Method: (((lambda * lambda) * lambda) * d2n_dlambda2) *
//! T::from_f64(K_GVD), K_GVD = 1_770.837_563_524_078 (= 1e9 / (2 pi c^2); a private const).
//!
//! dispersion_parameter: D = -(lambda / c) d2n in ps/(nm km). Rules: lambda P, d2n_dlambda2 F.
//! Method: -((lambda * d2n_dlambda2) * T::from_f64(K_D)), K_D = 3_335.640_951_981_520_6 (= 1e6 / c;
//! a private const).
//!
//! abbe_number: V = (n_d - 1) / (n_f - n_c) (the indices at the d, F and C lines that the caller
//! chooses). Rules: n_d P, n_f P, n_c P. Method: d = n_f - n_c; d = 0 is NoValue; (n_d - T::ONE) /
//! d.
//!
//! All: a result that is not finite is NoValue.
//! ```

use crate::error::{Error, Rule, check, finite, no_value};
use crate::float::Float;

/// `1e9 / (2 pi c^2)` with `c = 299.792458` um/ps: beta2 in ps^2/km.
const K_GVD: f64 = 1_770.837_563_524_078;
/// `1e6 / c` with `c = 299.792458` um/ps: D in ps/(nm km).
const K_D: f64 = 3_335.640_951_981_520_6;
const NO_SPREAD: &str = "n_f equals n_c: the Abbe number has no value";

/// Tells you how fast a pulse of light travels in a material, as an index. Use it for short
/// pulses and fibre timing.
///
/// The group index `n_g = n - lambda dn/dlambda`, with `lambda` in um and `dn_dlambda` in
/// 1/um.
///
/// Rules: `lambda` P (finite, greater than 0), `n` P, `dn_dlambda` F (finite). The method is
/// `fma(-lambda, dn_dlambda, n)` (one rounding).
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::derived::group_index;
/// // Test numbers: 1.5 - 2 * (-0.25) = 2.
/// let n_g = group_index(2.0_f64, 1.5, -0.25).unwrap();
/// assert_eq!(n_g.to_bits(), 2.0_f64.to_bits());
/// ```
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first argument that breaks its rule;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Usage
///
/// Use with the index and its first derivative from the same model. `lambda` and
/// `dn_dlambda` must use the same length unit.
///
/// # How it fits
///
/// Get `n` and `dn_dlambda` from
/// [`sellmeier_derivatives`](crate::sellmeier::sellmeier_derivatives). The next step is
/// [`group_velocity_dispersion`]. Background: [group
/// velocity](https://en.wikipedia.org/wiki/Group_velocity).
///
/// # See also
///
/// - [`group_velocity_dispersion`]: the second-derivative quantity in ps^2/km.
/// - [`abbe_number`]: a dispersion measure from three indices.
pub fn group_index<T: Float>(lambda: T, n: T, dn_dlambda: T) -> Result<T, Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    let n = check("n", n, Rule::Positive)?;
    let dn_dlambda = check("dn_dlambda", dn_dlambda, Rule::Finite)?;
    finite((-lambda).fma(dn_dlambda, n))
}

/// Tells you how much a pulse of light spreads out as it travels in a material. Use it for fibre
/// and waveguide design.
///
/// The group velocity dispersion `beta2 = lambda^3 d2n / (2 pi c^2)` in ps^2/km, with
/// `lambda` in um, `d2n_dlambda2` in 1/um^2 and `c = 299.792458` um/ps.
///
/// Rules: `lambda` P (finite, greater than 0), `d2n_dlambda2` F (finite).
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first argument that breaks its rule;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Usage
///
/// Use for fibre or waveguide dispersion from the second derivative of the index. `lambda`
/// is in micrometres.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::derived::group_velocity_dispersion;
/// // Test numbers: a zero second derivative gives zero dispersion.
/// assert_eq!(group_velocity_dispersion(1.0_f64, 0.0).unwrap(), 0.0);
/// ```
///
/// # How it fits
///
/// Get `d2n_dlambda2` from [`sellmeier_derivatives`](crate::sellmeier::sellmeier_derivatives).
/// [`dispersion_parameter`] gives the same effect in the
/// units of telecom. [`group_index`] uses the first derivative.
/// Background: [group velocity
/// dispersion](https://en.wikipedia.org/wiki/Group_velocity_dispersion).
///
/// # See also
///
/// - [`dispersion_parameter`]: the same derivative in ps/(nm km).
/// - [`group_index`]: the first-derivative quantity.
pub fn group_velocity_dispersion<T: Float>(lambda: T, d2n_dlambda2: T) -> Result<T, Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    let d2n = check("d2n_dlambda2", d2n_dlambda2, Rule::Finite)?;
    finite((((lambda * lambda) * lambda) * d2n) * T::from_f64(K_GVD))
}

/// Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D
/// number).
///
/// The dispersion parameter `D = -(lambda / c) d2n` in ps/(nm km), with `lambda` in um,
/// `d2n_dlambda2` in 1/um^2 and `c = 299.792458` um/ps.
///
/// Rules: `lambda` P (finite, greater than 0), `d2n_dlambda2` F (finite).
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first argument that breaks its rule;
/// [`Error::NoValue`] when the result is not finite.
///
/// # Usage
///
/// Use for the telecom dispersion parameter from the second derivative of the index.
/// `lambda` is in micrometres.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::derived::dispersion_parameter;
/// // Test numbers: a zero second derivative gives zero dispersion.
/// assert_eq!(dispersion_parameter(1.0_f64, 0.0).unwrap(), 0.0);
/// ```
///
/// # How it fits
///
/// Get `d2n_dlambda2` from [`sellmeier_derivatives`](crate::sellmeier::sellmeier_derivatives).
/// [`group_velocity_dispersion`] gives the same effect
/// in ps^2/km. Background: [chromatic
/// dispersion](https://en.wikipedia.org/wiki/Chromatic_dispersion).
///
/// # See also
///
/// - [`group_velocity_dispersion`]: the same derivative in ps^2/km.
/// - [`abbe_number`]: a dispersion measure from three indices.
pub fn dispersion_parameter<T: Float>(lambda: T, d2n_dlambda2: T) -> Result<T, Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    let d2n = check("d2n_dlambda2", d2n_dlambda2, Rule::Finite)?;
    finite(-((lambda * d2n) * T::from_f64(K_D)))
}

/// Tells you how strongly a glass spreads colours. A high number means little spread. Use it to
/// sort glasses.
///
/// The Abbe number `V = (n_d - 1) / (n_f - n_c)` from the indices at the d, F and C lines
/// that the caller chooses.
///
/// Rules: `n_d`, `n_f` and `n_c` P (finite, greater than 0).
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first argument that breaks its rule;
/// [`Error::NoValue`] when `n_f - n_c` is zero or the result is not finite.
///
/// # Usage
///
/// Use for glass classification. The caller gives the indices at the three lines.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::derived::abbe_number;
/// // Test numbers: (2 - 1) / (1.5 - 1) = 2.
/// assert_eq!(abbe_number(2.0_f64, 1.5, 1.0).unwrap(), 2.0);
/// ```
///
/// # How it fits
///
/// Get the three indices from [`refractive_index`](crate::materials::refractive_index) or
/// [`sellmeier`](crate::sellmeier::sellmeier), one call for each colour.
/// [`group_index`] and
/// [`dispersion_parameter`] are other measures of
/// dispersion. Background: [Abbe number](https://en.wikipedia.org/wiki/Abbe_number).
///
/// # See also
///
/// - [`dispersion_parameter`]: dispersion from a second derivative.
/// - [`group_index`]: the group index.
pub fn abbe_number<T: Float>(n_d: T, n_f: T, n_c: T) -> Result<T, Error> {
    let n_d = check("n_d", n_d, Rule::Positive)?;
    let n_f = check("n_f", n_f, Rule::Positive)?;
    let n_c = check("n_c", n_c, Rule::Positive)?;
    let d = n_f - n_c;
    if d.abs() <= T::ZERO {
        return Err(no_value(NO_SPREAD));
    }
    finite((n_d - T::ONE) / d)
}

/// Propagate independent measured inputs through [`group_index`].
///
/// Uses analytic first derivatives in f64; the nominal result retains the plain result bits.
/// # Usage
/// Inputs have the units and order of [`group_index`]. Standard deviations use the same units.
/// A two-standard-deviation interval that reaches a limit produces a warning.
/// # Errors
/// Returns plain nominal errors, invalid standard deviations or correlations, or an unavailable slope.
/// # Examples
/// ```
/// use ricemath_materials_optical::{derived::group_index_u, uncertain::Measured};
/// let result = group_index_u(Measured::exact(2.0_f64), Measured::exact(1.5_f64), Measured::exact(-0.25_f64)).unwrap();
/// ```
/// # See also
/// [`group_index`], [`crate::uncertain::Measured`].
pub fn group_index_u<T: Float>(
    lambda: Measured<T>,
    n: Measured<T>,
    dn_dlambda: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(group_index_uncertain(
        [lambda.value(), n.value(), dn_dlambda.value()],
        [lambda.std_dev(), n.std_dev(), dn_dlambda.std_dev()],
        None,
        false,
    )?
    .output)
}
/// Propagate a covariance matrix and return every partial derivative of [`group_index`].
///
/// Uses analytic first derivatives in f64; the nominal result retains the plain result bits.
/// # Usage
/// Inputs have the units and order of [`group_index`]. Standard deviations use the same units.
/// A two-standard-deviation interval that reaches a limit produces a warning.
/// # Errors
/// Returns plain nominal errors, invalid standard deviations or correlations, or an unavailable slope.
/// # Examples
/// ```
/// use ricemath_materials_optical::{derived::group_index_propagate, uncertain::Measured};
/// let result = group_index_propagate([2.0, 1.5, -0.25], [0.0; 3], None).unwrap();
/// ```
/// # See also
/// [`group_index`], [`crate::uncertain::Measured`].
pub fn group_index_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    group_index_uncertain(values, std_dev, correlation, true)
}
fn group_index_uncertain<T: Float>(
    v: [T; 3],
    u: [T; 3],
    r: Option<[[T; 3]; 3]>,
    full: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let l = inputs(u, ["lambda", "n", "dn_dlambda"], r)?;
    let value = group_index(v[0], v[1], v[2])?;
    let x = v.map(Float::to_f64);

    let warning = limits(
        x,
        u.map(Float::to_f64),
        ["lambda", "n", "dn_dlambda"],
        [true, true, false],
    );

    Ok(finish(
        value,
        ([-x[2], 1.0, -x[0]], ["lambda", "n", "dn_dlambda"]),
        u,
        &l,
        warning,
        full,
    )?)
}

/// Propagate independent measured inputs through [`group_velocity_dispersion`].
///
/// Uses analytic first derivatives in f64; the nominal result retains the plain result bits.
/// # Usage
/// Inputs have the units and order of [`group_velocity_dispersion`]. Standard deviations use the same units.
/// A two-standard-deviation interval that reaches a limit produces a warning.
/// # Errors
/// Returns plain nominal errors, invalid standard deviations or correlations, or an unavailable slope.
/// # Examples
/// ```
/// use ricemath_materials_optical::{derived::group_velocity_dispersion_u, uncertain::Measured};
/// let result = group_velocity_dispersion_u(Measured::exact(1.0_f64), Measured::exact(0.01_f64)).unwrap();
/// ```
/// # See also
/// [`group_velocity_dispersion`], [`crate::uncertain::Measured`].
pub fn group_velocity_dispersion_u<T: Float>(
    lambda: Measured<T>,
    d2n_dlambda2: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(group_velocity_dispersion_uncertain(
        [lambda.value(), d2n_dlambda2.value()],
        [lambda.std_dev(), d2n_dlambda2.std_dev()],
        None,
        false,
    )?
    .output)
}
/// Propagate a covariance matrix and return every partial derivative of [`group_velocity_dispersion`].
///
/// Uses analytic first derivatives in f64; the nominal result retains the plain result bits.
/// # Usage
/// Inputs have the units and order of [`group_velocity_dispersion`]. Standard deviations use the same units.
/// A two-standard-deviation interval that reaches a limit produces a warning.
/// # Errors
/// Returns plain nominal errors, invalid standard deviations or correlations, or an unavailable slope.
/// # Examples
/// ```
/// use ricemath_materials_optical::{derived::group_velocity_dispersion_propagate, uncertain::Measured};
/// let result = group_velocity_dispersion_propagate([1.0, 0.01], [0.0; 2], None).unwrap();
/// ```
/// # See also
/// [`group_velocity_dispersion`], [`crate::uncertain::Measured`].
pub fn group_velocity_dispersion_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    group_velocity_dispersion_uncertain(values, std_dev, correlation, true)
}
fn group_velocity_dispersion_uncertain<T: Float>(
    v: [T; 2],
    u: [T; 2],
    r: Option<[[T; 2]; 2]>,
    full: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let l = inputs(u, ["lambda", "d2n_dlambda2"], r)?;
    let value = group_velocity_dispersion(v[0], v[1])?;
    let x = v.map(Float::to_f64);

    let warning = limits(
        x,
        u.map(Float::to_f64),
        ["lambda", "d2n_dlambda2"],
        [true, false],
    );

    Ok(finish(
        value,
        (
            [3.0 * x[0] * x[0] * x[1] * K_GVD, x[0] * x[0] * x[0] * K_GVD],
            ["lambda", "d2n_dlambda2"],
        ),
        u,
        &l,
        warning,
        full,
    )?)
}

/// Propagate independent measured inputs through [`dispersion_parameter`].
///
/// Uses analytic first derivatives in f64; the nominal result retains the plain result bits.
/// # Usage
/// Inputs have the units and order of [`dispersion_parameter`]. Standard deviations use the same units.
/// A two-standard-deviation interval that reaches a limit produces a warning.
/// # Errors
/// Returns plain nominal errors, invalid standard deviations or correlations, or an unavailable slope.
/// # Examples
/// ```
/// use ricemath_materials_optical::{derived::dispersion_parameter_u, uncertain::Measured};
/// let result = dispersion_parameter_u(Measured::exact(1.0_f64), Measured::exact(0.01_f64)).unwrap();
/// ```
/// # See also
/// [`dispersion_parameter`], [`crate::uncertain::Measured`].
pub fn dispersion_parameter_u<T: Float>(
    lambda: Measured<T>,
    d2n_dlambda2: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(dispersion_parameter_uncertain(
        [lambda.value(), d2n_dlambda2.value()],
        [lambda.std_dev(), d2n_dlambda2.std_dev()],
        None,
        false,
    )?
    .output)
}
/// Propagate a covariance matrix and return every partial derivative of [`dispersion_parameter`].
///
/// Uses analytic first derivatives in f64; the nominal result retains the plain result bits.
/// # Usage
/// Inputs have the units and order of [`dispersion_parameter`]. Standard deviations use the same units.
/// A two-standard-deviation interval that reaches a limit produces a warning.
/// # Errors
/// Returns plain nominal errors, invalid standard deviations or correlations, or an unavailable slope.
/// # Examples
/// ```
/// use ricemath_materials_optical::{derived::dispersion_parameter_propagate, uncertain::Measured};
/// let result = dispersion_parameter_propagate([1.0, 0.01], [0.0; 2], None).unwrap();
/// ```
/// # See also
/// [`dispersion_parameter`], [`crate::uncertain::Measured`].
pub fn dispersion_parameter_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    dispersion_parameter_uncertain(values, std_dev, correlation, true)
}
fn dispersion_parameter_uncertain<T: Float>(
    v: [T; 2],
    u: [T; 2],
    r: Option<[[T; 2]; 2]>,
    full: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let l = inputs(u, ["lambda", "d2n_dlambda2"], r)?;
    let value = dispersion_parameter(v[0], v[1])?;
    let x = v.map(Float::to_f64);

    let warning = limits(
        x,
        u.map(Float::to_f64),
        ["lambda", "d2n_dlambda2"],
        [true, false],
    );

    Ok(finish(
        value,
        ([-x[1] * K_D, -x[0] * K_D], ["lambda", "d2n_dlambda2"]),
        u,
        &l,
        warning,
        full,
    )?)
}

/// Propagate independent measured inputs through [`abbe_number`].
///
/// Uses analytic first derivatives in f64; the nominal result retains the plain result bits.
/// # Usage
/// Inputs have the units and order of [`abbe_number`]. Standard deviations use the same units.
/// A two-standard-deviation interval that reaches a limit produces a warning.
/// # Errors
/// Returns plain nominal errors, invalid standard deviations or correlations, or an unavailable slope.
/// # Examples
/// ```
/// use ricemath_materials_optical::{derived::abbe_number_u, uncertain::Measured};
/// let result = abbe_number_u(Measured::exact(1.5_f64), Measured::exact(1.6_f64), Measured::exact(1.4_f64)).unwrap();
/// ```
/// # See also
/// [`abbe_number`], [`crate::uncertain::Measured`].
pub fn abbe_number_u<T: Float>(
    n_d: Measured<T>,
    n_f: Measured<T>,
    n_c: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(abbe_number_uncertain(
        [n_d.value(), n_f.value(), n_c.value()],
        [n_d.std_dev(), n_f.std_dev(), n_c.std_dev()],
        None,
        false,
    )?
    .output)
}
/// Propagate a covariance matrix and return every partial derivative of [`abbe_number`].
///
/// Uses analytic first derivatives in f64; the nominal result retains the plain result bits.
/// # Usage
/// Inputs have the units and order of [`abbe_number`]. Standard deviations use the same units.
/// A two-standard-deviation interval that reaches a limit produces a warning.
/// # Errors
/// Returns plain nominal errors, invalid standard deviations or correlations, or an unavailable slope.
/// # Examples
/// ```
/// use ricemath_materials_optical::{derived::abbe_number_propagate, uncertain::Measured};
/// let result = abbe_number_propagate([1.5, 1.6, 1.4], [0.0; 3], None).unwrap();
/// ```
/// # See also
/// [`abbe_number`], [`crate::uncertain::Measured`].
pub fn abbe_number_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    abbe_number_uncertain(values, std_dev, correlation, true)
}
fn abbe_number_uncertain<T: Float>(
    v: [T; 3],
    u: [T; 3],
    r: Option<[[T; 3]; 3]>,
    full: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let l = inputs(u, ["n_d", "n_f", "n_c"], r)?;
    let value = abbe_number(v[0], v[1], v[2])?;
    let x = v.map(Float::to_f64);
    let d = x[1] - x[2];
    let mut warning = limits(
        x,
        u.map(Float::to_f64),
        ["n_d", "n_f", "n_c"],
        [true, true, true],
    );

    let spread = finish(
        0.0_f64,
        ([0.0, 1.0, -1.0], ["n_d", "n_f", "n_c"]),
        u.map(Float::to_f64),
        &l,
        None,
        true,
    )?
    .output
    .std_dev;
    if spread > 0.0 && d.abs() <= 2.0 * spread {
        warning = Some(near("n_f - n_c"));
    }

    Ok(finish(
        value,
        (
            [1.0 / d, -(x[0] - 1.0) / (d * d), (x[0] - 1.0) / (d * d)],
            ["n_d", "n_f", "n_c"],
        ),
        u,
        &l,
        warning,
        full,
    )?)
}

use crate::uncertain::near;
use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError, finish, inputs, limits};
