//! The Cauchy, Conrady and Herzberger models: refractiveindex.info formulas 5 and 7, and the
//! Conrady formula.
//!
//! The specification is in `spec/cauchy.yaml` and the tests are in `tests/cauchy.rs`.
//!
//! Items to write (keep the signatures exactly; the spec file holds the formulas, the input rules,
//! the citations and the routes):
//!
//! ```text
//! pub fn cauchy<T: Float>(lambda: T, a: T, terms: &[[T; 2]]) -> Result<T, Error>
//! pub fn conrady<T: Float>(lambda: T, a: T, b: T, c: T) -> Result<T, Error>
//! pub fn herzberger<T: Float>(lambda: T, c: &[T; 6]) -> Result<T, Error>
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
//! cauchy: formula 5, n = a + sum c_i lambda^p_i over the terms [c_i, p_i]. Rules: lambda P, a F,
//! terms [F, F]. Method: n = a; per term n = n + c * lambda.powf(p).
//!
//! conrady: n = a + b / lambda + c / lambda^3.5. Rules: lambda P, a F, b F, c F. Method: (a + b /
//! lambda) + c / lambda.powf(T::from_f64(3.5)).
//!
//! herzberger: formula 7, n = C1 + C2 L + C3 L^2 + C4 lambda^2 + C5 lambda^4 + C6 lambda^6 with L =
//! 1 / (lambda^2 - 0.028) (lambda in um). Rules: lambda P, each of c F (name "c"). Method: d =
//! lambda.fma(lambda, -T::from_f64(0.028)); d = 0 is NoValue; L = 1 / d; l2 = lambda * lambda; n =
//! c1 + c2 * L; n = n + (c3 * L) * L; n = n + c4 * l2; n = n + (c5 * l2) * l2; n = n + ((c6 * l2) *
//! l2) * l2.
//!
//! All three: a result n that is not finite or not greater than 0 is NoValue.
//! ```
//!
//! Errors and values: `crate::error::no_value(reason)` and `crate::error::finite(v)` give
//! `Error::NoValue`. Copy the docs and tests of `crate::sellmeier` (seed): each public item has a
//! doc comment with the formula, the rules and an `# Errors` section.

use crate::error::{Error, Rule, check, check_rows, finite, no_value};
use crate::float::Float;

const AT_POLE: &str = "the wavelength is at the pole of the model";
const NOT_POSITIVE: &str = "n is not greater than 0: no refractive index";

/// `n` when it is finite and greater than 0, else [`Error::NoValue`].
fn positive_index<T: Float>(n: T) -> Result<T, Error> {
    let n = finite(n)?;
    if n > T::ZERO {
        Ok(n)
    } else {
        Err(no_value(NOT_POSITIVE))
    }
}

/// Tells you the refractive index from a Cauchy power series. Use it for formula 5 of the
/// database.
///
/// The refractive index of the Cauchy power series, refractiveindex.info formula 5:
/// `n = a + sum c_i lambda^p_i` over the terms `[c_i, p_i]`.
///
/// Rules: `lambda` P (finite, greater than 0), `a` F (finite), each term `c` F and `p` F.
/// The terms are added in their order, starting from `a`.
///
/// ```
/// use ricemath_materials_optical::cauchy::cauchy;
/// // Test numbers: n = 1.5 + 0.25 * 2^-2.
/// let n = cauchy(2.0_f64, 1.5, &[[0.25, -2.0]]).unwrap();
/// assert!((n - 1.5625).abs() <= 4.0 * f64::EPSILON);
/// ```
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first argument that breaks its rule
/// (`terms` for a term); [`Error::NoValue`] when `n` is not finite or not greater than 0.
///
/// # Usage
///
/// Use for refractiveindex.info formula 5 (power series in `lambda`). `lambda` is in the
/// unit of the coefficients.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::cauchy::cauchy;
/// // Test numbers: no terms, so n = a.
/// assert_eq!(cauchy(1.0_f64, 1.5, &[]).unwrap().to_bits(), 1.5_f64.to_bits());
/// ```
///
/// # How it fits
///
/// [`conrady`] and [`herzberger`] are other
/// fits for glass. [`evaluate`](crate::formula::evaluate) calls this function for formula 5.
/// Background: [Cauchy's equation](https://en.wikipedia.org/wiki/Cauchy%27s_equation).
///
/// # See also
///
/// - [`conrady`]: the Conrady formula.
/// - [`herzberger`]: formula 7.
///
/// # References
///
/// - Method: `docs/methods/cauchy.md#cauchy`.
/// - Sources: `riidocs` (2014), formula, locator Formula 5, page 1, read via; `riidocs` (2014), see-also, locator missing, not read.
pub fn cauchy<T: Float>(lambda: T, a: T, terms: &[[T; 2]]) -> Result<T, Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    let a = check("a", a, Rule::Finite)?;
    check_rows("terms", terms, [Rule::Finite, Rule::Finite])?;
    let mut n = a;
    for &[c, p] in terms {
        n = n + c * lambda.powf(p);
    }
    positive_index(n)
}

/// Tells you the refractive index from the three Conrady numbers of a glass.
///
/// The refractive index of the Conrady formula: `n = a + b / lambda + c / lambda^3.5`.
///
/// Rules: `lambda` P (finite, greater than 0), `a`, `b` and `c` F (finite).
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first argument that breaks its rule;
/// [`Error::NoValue`] when `n` is not finite or not greater than 0.
///
/// # Usage
///
/// Use for glass data given as the three Conrady coefficients. `lambda` is in micrometres.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::cauchy::conrady;
/// // Test numbers: b = c = 0, so n = a.
/// let n = conrady(1.0_f64, 1.5, 0.0, 0.0).unwrap();
/// assert!((n - 1.5).abs() <= 4.0 * f64::EPSILON);
/// ```
///
/// # How it fits
///
/// [`cauchy`] is the general power series.
/// [`herzberger`] is another fit, with six numbers.
///
/// # See also
///
/// - [`cauchy`]: the general power series.
/// - [`herzberger`]: formula 7.
///
/// # References
///
/// - Method: `docs/methods/cauchy.md#conrady`.
/// - Sources: `riidocs` (2014), formula, locator Formula 5, page 1, read via.
pub fn conrady<T: Float>(lambda: T, a: T, b: T, c: T) -> Result<T, Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    let a = check("a", a, Rule::Finite)?;
    let b = check("b", b, Rule::Finite)?;
    let c = check("c", c, Rule::Finite)?;
    positive_index((a + b / lambda) + c / lambda.powf(T::from_f64(3.5)))
}

/// Tells you the refractive index from the six Herzberger numbers. Use it for formula 7 of the
/// database.
///
/// The refractive index of the Herzberger formula, refractiveindex.info formula 7:
/// `n = C1 + C2 L + C3 L^2 + C4 lambda^2 + C5 lambda^4 + C6 lambda^6` with
/// `L = 1 / (lambda^2 - 0.028)`, `lambda` in micrometres and `c = [C1, ..., C6]`.
///
/// Rules: `lambda` P (finite, greater than 0), each of `c` F (finite). The denominator is
/// `fma(lambda, lambda, -0.028)` (one rounding).
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first argument that breaks its rule;
/// [`Error::NoValue`] when the denominator of `L` is 0, or when `n` is not finite or not
/// greater than 0.
///
/// # Usage
///
/// Use for formula 7 coefficients. `lambda` is in micrometres.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::cauchy::herzberger;
/// // Test numbers: only C1 is not zero, so n = C1.
/// let n = herzberger(1.0_f64, &[1.5, 0.0, 0.0, 0.0, 0.0, 0.0]).unwrap();
/// assert!((n - 1.5).abs() <= 4.0 * f64::EPSILON);
/// ```
///
/// # How it fits
///
/// [`cauchy`] and [`conrady`] are simpler fits.
/// [`evaluate`](crate::formula::evaluate) calls this function for formula 7.
///
/// # See also
///
/// - [`cauchy`]: formula 5.
/// - [`conrady`]: the Conrady formula.
///
/// # References
///
/// - Method: `docs/methods/cauchy.md#herzberger`.
/// - Sources: `riidocs` (2014), formula, locator Formulas 6 and 7, page 1, read via; `riidocs` (2014), see-also, locator missing, not read.
pub fn herzberger<T: Float>(lambda: T, c: &[T; 6]) -> Result<T, Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    for &v in c {
        check("c", v, Rule::Finite)?;
    }
    let &[c1, c2, c3, c4, c5, c6] = c;
    let d = lambda.fma(lambda, -T::from_f64(0.028));
    if d.abs() <= T::ZERO {
        return Err(no_value(AT_POLE));
    }
    let recip = T::ONE / d;
    let l2 = lambda * lambda;
    let mut n = c1 + c2 * recip;
    n = n + (c3 * recip) * recip;
    n = n + c4 * l2;
    n = n + (c5 * l2) * l2;
    n = n + ((c6 * l2) * l2) * l2;
    positive_index(n)
}

/// Gives the index of a Cauchy series and its first two slopes in one call. Use it when you need
/// the index and its derivatives from formula 5.
///
/// Cauchy index and wavelength derivatives `[n, dn/dlambda, d2n/dlambda2]`.
/// A term `c lambda^p` contributes `c p lambda^(p-1)` and `c p (p-1) lambda^(p-2)`.
///
/// # Usage
///
/// Wavelength uses the coefficient unit; derivatives use its inverse and inverse square.
/// Input rules and index bits are those of [`cauchy`].
///
/// # Errors
///
/// Returns the errors of [`cauchy`], or [`Error::NoValue`] for a nonfinite derivative.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::cauchy::cauchy_derivatives;
/// let [n, dn, d2n] = cauchy_derivatives(1.0_f64, 1.5, &[[0.01, -2.0]]).unwrap();
/// assert!(n > 1.5 && dn < 0.0 && d2n > 0.0);
/// ```
///
/// # How it fits
///
/// Call [`cauchy`] when you need the index alone. The derivatives feed
/// [`group_index`](crate::derived::group_index) and
/// [`group_velocity_dispersion`](crate::derived::group_velocity_dispersion).
///
/// # See also
///
/// [`cauchy`], [`conrady_derivatives`], [`herzberger_derivatives`].
///
/// # References
///
/// - Method: `docs/methods/cauchy.md#cauchy_derivatives`.
/// - Sources: `riidocs` (2014), formula, locator Formula 5, page 1, read via; `riidocs` (2014), see-also, locator missing, not read.
pub fn cauchy_derivatives<T: Float>(lambda: T, a: T, terms: &[[T; 2]]) -> Result<[T; 3], Error> {
    let n = cauchy(lambda, a, terms)?;
    let (dn, d2n) = power_derivatives(lambda, terms);
    Ok([n, finite(dn)?, finite(d2n)?])
}

fn power_derivatives<T: Float>(lambda: T, terms: &[[T; 2]]) -> (T, T) {
    let (mut dn, mut d2n) = (T::ZERO, T::ZERO);
    for &[c, p] in terms {
        if c.abs() <= T::ZERO || p.abs() <= T::ZERO {
            continue;
        }
        dn = dn + c * p * lambda.powf(p - T::ONE);
        if (p - T::ONE).abs() > T::ZERO {
            d2n = d2n + c * p * (p - T::ONE) * lambda.powf(p - T::TWO);
        }
    }
    (dn, d2n)
}

/// Gives the index of the Conrady formula and its first two slopes in one call. Use it when you
/// need the derivatives of a Conrady glass.
///
/// Conrady index and wavelength derivatives `[n, dn/dlambda, d2n/dlambda2]`.
/// The two powers are `-1` and `-3.5`.
///
/// # Usage
///
/// Wavelength uses the coefficient unit (usually um); derivatives use its inverse and
/// inverse square. Input rules and index bits are those of [`conrady`].
///
/// # Errors
///
/// Returns the errors of [`conrady`], or [`Error::NoValue`] for a nonfinite derivative.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::cauchy::conrady_derivatives;
/// let [_, dn, d2n] = conrady_derivatives(1.0_f32, 1.5, 0.01, 0.001).unwrap();
/// assert!(dn < 0.0 && d2n > 0.0);
/// ```
///
/// # How it fits
///
/// Call [`conrady`] when you need the index alone. The derivatives feed
/// [`group_index`](crate::derived::group_index) and
/// [`group_velocity_dispersion`](crate::derived::group_velocity_dispersion).
///
/// # See also
///
/// [`conrady`], [`cauchy_derivatives`], [`herzberger_derivatives`].
///
/// # References
///
/// - Method: `docs/methods/cauchy.md#conrady_derivatives`.
/// - Sources: `riidocs` (2014), formula, locator Formula 5, page 1, read via.
pub fn conrady_derivatives<T: Float>(lambda: T, a: T, b: T, c: T) -> Result<[T; 3], Error> {
    let n = conrady(lambda, a, b, c)?;
    let (dn, d2n) = power_derivatives(lambda, &[[b, -T::ONE], [c, -T::from_f64(3.5)]]);
    Ok([n, finite(dn)?, finite(d2n)?])
}

/// Gives the index of formula 7 and its first two slopes in one call. Use it when you need the
/// derivatives of a Herzberger glass.
///
/// Herzberger index and wavelength derivatives `[n, dn/dlambda, d2n/dlambda2]`.
/// With `L = 1/(lambda^2-0.028)`, `L' = -2 lambda L^2` and
/// `L'' = 8 lambda^2 L^3 - 2 L^2`; the polynomial terms are differentiated directly.
///
/// # Usage
///
/// Wavelength is in um; derivatives are in inverse um and inverse square um.
/// Input rules and index bits are those of [`herzberger`].
///
/// # Errors
///
/// Returns the errors of [`herzberger`], or [`Error::NoValue`] for a nonfinite derivative.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::cauchy::herzberger_derivatives;
/// let [_, dn, _] = herzberger_derivatives(1.0_f64, &[1.5, 0.01, 0.0, 0.0, 0.0, 0.0]).unwrap();
/// assert!(dn < 0.0);
/// ```
///
/// # How it fits
///
/// Call [`herzberger`] when you need the index alone. The derivatives
/// feed [`group_index`](crate::derived::group_index) and
/// [`group_velocity_dispersion`](crate::derived::group_velocity_dispersion).
///
/// # See also
///
/// [`herzberger`], [`cauchy_derivatives`], [`conrady_derivatives`].
///
/// # References
///
/// - Method: `docs/methods/cauchy.md#herzberger_derivatives`.
/// - Sources: `riidocs` (2014), formula, locator Formulas 6 and 7, page 1, read via; `riidocs` (2014), see-also, locator missing, not read.
pub fn herzberger_derivatives<T: Float>(lambda: T, c: &[T; 6]) -> Result<[T; 3], Error> {
    let n = herzberger(lambda, c)?;
    let &[_, c2, c3, c4, c5, c6] = c;
    let l = T::ONE / lambda.fma(lambda, -T::from_f64(0.028));
    let l2 = lambda * lambda;
    let lp = -T::TWO * lambda * l * l;
    let lpp = T::from_f64(8.0) * l2 * l * l * l - T::TWO * l * l;
    let dn = c2 * lp
        + T::TWO * c3 * l * lp
        + T::TWO * c4 * lambda
        + T::from_f64(4.0) * c5 * l2 * lambda
        + T::from_f64(6.0) * c6 * l2 * l2 * lambda;
    let d2n = c2 * lpp
        + T::TWO * c3 * (lp * lp + l * lpp)
        + T::TWO * c4
        + T::from_f64(12.0) * c5 * l2
        + T::from_f64(30.0) * c6 * l2 * l2;
    Ok([n, finite(dn)?, finite(d2n)?])
}

/// Propagate independent measured inputs through [`conrady`].
/// # Usage
/// Measured arguments keep the units and order of [`conrady`].
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope; see the errors of [`conrady`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{cauchy::conrady_u, uncertain::Measured};
/// let result = conrady_u(Measured::exact(1.0_f64), Measured::exact(1.5_f64), Measured::exact(0.01_f64), Measured::exact(0.001_f64)).unwrap();
/// ```
/// # See also
/// [`conrady`], [`crate::uncertain::Measured`].
///
/// # References
///
/// - Sources: Same method as `conrady`.
pub fn conrady_u<T: Float>(
    lambda: Measured<T>,
    a: Measured<T>,
    b: Measured<T>,
    c: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(crate::uncertain::measured!(conrady_uncertain, lambda, a, b, c)?.output)
}
/// Propagate a covariance matrix and return every partial derivative of [`conrady`].
/// # Usage
/// Measured arguments keep the units and order of [`conrady`].
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope; see the errors of [`conrady`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{cauchy::conrady_propagate, uncertain::Measured};
/// let result = conrady_propagate([1.0, 1.5, 0.01, 0.001], [0.0; 4], None).unwrap();
/// ```
/// # See also
/// [`conrady`], [`crate::uncertain::Measured`].
///
/// # References
///
/// - Sources: Same method as `conrady`.
pub fn conrady_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    conrady_uncertain(values, std_dev, correlation, true)
}
fn conrady_uncertain<T: Float>(
    v: [T; 4],
    u: [T; 4],
    r: Option<[[T; 4]; 4]>,
    full: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let l = inputs(u, ["lambda", "a", "b", "c"], r)?;
    let value = conrady(v[0], v[1], v[2], v[3])?;
    let x = v.map(Float::to_f64);

    let warning = limits(
        x,
        u.map(Float::to_f64),
        ["lambda", "a", "b", "c"],
        [true, false, false, false],
    );

    Ok(finish(
        value,
        [
            coefficient_power(-x[2], x[0], 2.0) + coefficient_power(-3.5 * x[3], x[0], 4.5),
            1.0,
            1.0 / x[0],
            1.0 / libm::pow(x[0], 3.5),
        ],
        u,
        &l,
        warning,
        full,
    )?)
}

use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError, finish, inputs, limits};

/// Propagate independent measured inputs through [`conrady_derivatives`].
/// # Usage
/// Measured arguments keep the units and order of [`conrady_derivatives`].
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope; see the errors of [`conrady`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{cauchy::conrady_derivatives_u, uncertain::Measured};
/// let result = conrady_derivatives_u(Measured::exact(1.0_f64), Measured::exact(1.5_f64), Measured::exact(0.01_f64), Measured::exact(0.001_f64)).unwrap();
/// ```
/// # See also
/// [`conrady_derivatives`], [`crate::uncertain::Measured`].
///
/// # References
///
/// - Sources: Same method as `conrady_derivatives`.
pub fn conrady_derivatives_u<T: Float>(
    lambda: Measured<T>,
    a: Measured<T>,
    b: Measured<T>,
    c: Measured<T>,
) -> Result<DerivativeFields<Field<T>>, UncertainError> {
    let result = crate::uncertain::measured!(conrady_derivatives_uncertain, lambda, a, b, c)?;
    Ok(DerivativeFields {
        n: result.n.map(|p| p.output),
        dn: result.dn.map(|p| p.output),
        d2n: result.d2n.map(|p| p.output),
    })
}
/// Propagate a covariance matrix and return every partial derivative of [`conrady_derivatives`].
/// # Usage
/// Measured arguments keep the units and order of [`conrady_derivatives`].
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope; see the errors of [`conrady`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{cauchy::conrady_derivatives_propagate, uncertain::Measured};
/// let result = conrady_derivatives_propagate([1.0, 1.5, 0.01, 0.001], [0.0; 4], None).unwrap();
/// ```
/// # See also
/// [`conrady_derivatives`], [`crate::uncertain::Measured`].
///
/// # References
///
/// - Sources: Same method as `conrady_derivatives`.
pub fn conrady_derivatives_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<DerivativeFields<Result<Propagated<T, 4>, Unavailable>>, UncertainError> {
    conrady_derivatives_uncertain(values, std_dev, correlation, true)
}
fn conrady_derivatives_uncertain<T: Float>(
    v: [T; 4],
    u: [T; 4],
    r: Option<[[T; 4]; 4]>,
    full: bool,
) -> Result<DerivativeFields<Result<Propagated<T, 4>, Unavailable>>, UncertainError> {
    let l = inputs(u, ["lambda", "a", "b", "c"], r)?;
    let value = conrady_derivatives(v[0], v[1], v[2], v[3])?;
    let x = v.map(Float::to_f64);
    let warning = limits(
        x,
        u.map(Float::to_f64),
        ["lambda", "a", "b", "c"],
        [true, false, false, false],
    );
    let wave = x[0];
    let gradients = [
        [
            coefficient_power(-x[2], wave, 2.0) + coefficient_power(-3.5 * x[3], wave, 4.5),
            1.0,
            1.0 / wave,
            1.0 / libm::pow(wave, 3.5),
        ],
        [
            coefficient_power(2.0 * x[2], wave, 3.0) + coefficient_power(15.75 * x[3], wave, 5.5),
            0.0,
            -1.0 / (wave * wave),
            -3.5 / libm::pow(wave, 4.5),
        ],
        [
            coefficient_power(-6.0 * x[2], wave, 4.0)
                + coefficient_power(-86.625 * x[3], wave, 6.5),
            0.0,
            2.0 / libm::pow(wave, 3.0),
            15.75 / libm::pow(wave, 5.5),
        ],
    ];
    let result = DerivativeFields {
        n: finish(value[0], gradients[0], u, &l, warning, full),
        dn: finish(value[1], gradients[1], u, &l, warning, full),
        d2n: finish(value[2], gradients[2], u, &l, warning, full),
    };
    if result.n.is_err() && result.dn.is_err() && result.d2n.is_err() {
        return Err(crate::uncertain::unavailable("all output slopes are unavailable").into());
    }
    Ok(result)
}

use crate::uncertain::{DerivativeFields, Field, Unavailable};

fn coefficient_power(c: f64, x: f64, p: f64) -> f64 {
    if c.abs() <= 0.0 {
        0.0
    } else {
        c / libm::pow(x, p)
    }
}

#[rustfmt::skip]
#[path = "generated/cauchy.rs"]
mod forms;
pub use forms::*;

/// Propagate independent measured wavelength and coefficients through [`herzberger`].
///
/// # Usage
/// Arguments and units follow [`herzberger`]; coefficients are independent.
/// # Precision
/// Nominal bits come from the plain call. Slopes use agreeing central differences
/// in f64; standard deviations use first-order propagation.
/// # Errors
/// Returns the errors of [`herzberger`], including `Error::InvalidInput` and `Error::NoValue`,
/// invalid deviations, unavailable finite slopes or deviation overflow.
/// # Examples
/// ```
/// use ricemath_materials_optical::{cauchy::herzberger_u, uncertain::Measured};
/// let c = [1.5, 0.01, 0.0, 0.0, 0.0, 0.0].map(Measured::exact);
/// let result = herzberger_u(Measured::exact(2.0_f64), &c).unwrap();
/// assert_eq!(result.std_dev, 0.0);
/// ```
/// # See also
/// [`herzberger`], [`Measured`].
///
/// # References
///
/// - Sources: Same method as `herzberger`.
pub fn herzberger_u<T: Float>(
    lambda: Measured<T>,
    c: &[Measured<T>; 6],
) -> Result<Uncertain<T>, UncertainError> {
    let coefficients = c.map(|m| m.value());
    let value = herzberger(lambda.value(), &coefficients)?;
    let mut x = [0.0; 7];
    let mut u = [0.0; 7];
    x[0] = lambda.value().to_f64();
    u[0] = lambda.std_dev().to_f64();
    for ((xi, ui), m) in x.iter_mut().zip(&mut u).skip(1).zip(c) {
        *xi = m.value().to_f64();
        *ui = m.std_dev().to_f64();
    }
    let names = core::array::from_fn(|i| if i == 0 { "lambda" } else { "c" });
    inputs(u, names, None)?;
    let (sd, warning) = crate::numeric_slope::std_devs(
        |x: &[f64; 7]| {
            let coefficients = core::array::from_fn(|i| x.get(i + 1).copied().unwrap_or(0.0));
            herzberger(x[0], &coefficients).ok().map(|v| [v])
        },
        &names,
        &x,
        &u,
    )?;
    let std_dev = T::from_f64(sd[0]);
    if !std_dev.is_finite() {
        return Err(crate::uncertain::unavailable("output std_dev overflow").into());
    }
    Ok(Uncertain {
        value,
        std_dev,
        warning,
    })
}

/// Propagate independent measured inputs through [`cauchy`].
/// # Usage
/// Units follow [`cauchy`]. `work` must have at least `terms.len()` rows;
/// its prefix receives the nominal coefficients. No allocation is performed.
/// # Precision
/// The value is the plain result bit for bit. Analytic partial derivatives use
/// f64 arithmetic and independent first-order propagation.
/// # Errors
/// Returns `Error::InvalidInput` or `Error::NoValue` as the plain call does,
/// invalid standard deviations, a short work buffer, or an
/// unavailable finite slope or output deviation.
/// # Examples
/// ```
/// use ricemath_materials_optical::{cauchy::cauchy_u, uncertain::Measured};
/// let result = cauchy_u(Measured::exact(2.0_f64), Measured::exact(1.5), &[], &mut []).unwrap();
/// assert_eq!(result.std_dev, 0.0);
/// ```
/// # See also
/// [`cauchy`], [`Measured`].
///
/// # References
///
/// - Sources: Same method as `cauchy`.
pub fn cauchy_u<T: Float>(
    lambda: Measured<T>,
    a: Measured<T>,
    terms: &[[Measured<T>; 2]],
    work: &mut [[T; 2]],
) -> Result<Uncertain<T>, UncertainError> {
    let work = work
        .get_mut(..terms.len())
        .ok_or_else(|| crate::error::invalid("work", "fewer rows than terms"))?;
    for (row, measured) in work.iter_mut().zip(terms) {
        *row = measured.map(|m| m.value());
    }
    let value = cauchy(lambda.value(), a.value(), work)?;
    let l = lambda.value().to_f64();
    let u = [lambda.std_dev().to_f64(), a.std_dev().to_f64()];
    inputs(u, ["lambda", "a"], None)?;
    let mut sd = u[1];
    let mut warning = limits([l, a.value().to_f64()], u, ["lambda", "a"], [true, false]);
    if u[0] > 0.0 {
        let derivative = cauchy_derivatives(lambda.value(), a.value(), work)?[1].to_f64();
        sd = libm::hypot(sd, derivative * u[0]);
    }
    for row in terms {
        let [b, p] = row.map(|m| m.value().to_f64());
        let deviations = row.map(|m| m.std_dev().to_f64());
        inputs(deviations, ["terms", "terms"], None)?;
        let power = libm::pow(l, p);
        let gradients = [power, b * power * libm::log(l)];
        for (g, u) in gradients.into_iter().zip(deviations) {
            if u > 0.0 {
                sd = libm::hypot(sd, g * u);
            }
        }
    }
    // A nominal sample two deviations away is a warning, not a rejection.
    if u[0] > 0.0
        && (cauchy(T::from_f64(l - 2.0 * u[0]), a.value(), work).is_err()
            || cauchy(T::from_f64(l + 2.0 * u[0]), a.value(), work).is_err())
    {
        warning = Some(crate::uncertain::near("lambda"));
    }
    let std_dev = T::from_f64(sd);
    if !std_dev.is_finite() {
        return Err(crate::uncertain::unavailable("output std_dev overflow").into());
    }
    Ok(Uncertain {
        value,
        std_dev,
        warning,
    })
}

#[cfg(test)]
mod tests {
    use super::positive_index;
    use crate::Error;

    #[test]
    fn only_a_finite_positive_value_is_an_index() {
        assert_eq!(positive_index(1.5_f64), Ok(1.5));
        for v in [0.0_f32, -1.0, f32::INFINITY, f32::NAN] {
            assert!(matches!(positive_index(v), Err(Error::NoValue { .. })));
        }
    }
}
