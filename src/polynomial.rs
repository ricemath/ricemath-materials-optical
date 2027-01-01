//! The polynomial model and the general model of refractiveindex.info: formulas 3 and 4.
//!
//! The specification is in `spec/polynomial.yaml` and the tests are in `tests/polynomial.rs`.
//!
//! Items to write (keep the signatures exactly; the spec file holds the formulas, the input rules,
//! the citations and the routes):
//!
//! ```text
//! pub fn polynomial<T: Float>(lambda: T, a: T, terms: &[[T; 2]]) -> Result<T, Error>
//! pub fn formula4<T: Float>(lambda: T, c: &[T; 17]) -> Result<T, Error>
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
//! polynomial: formula 3, n^2 = a + sum c_i lambda^p_i over the terms [c_i, p_i]. Rules: lambda P,
//! a F, terms [F, F]. Method: s = a; per term s = s + c * lambda.powf(p); n = sqrt(s).
//!
//! formula4: n^2 = C1 + C2 lambda^C3 / (lambda^2 - C4^C5) + C6 lambda^C7 / (lambda^2 - C8^C9) + C10
//! lambda^C11 + C12 lambda^C13 + C14 lambda^C15 + C16 lambda^C17, with c[0] = C1, ..., c[16] = C17.
//! Rules: lambda P; each of c F, and C4 and C8 N (name "c"). Method: s = C1; for (k, e, r, f) in
//! (C2, C3, C4, C5) and (C6, C7, C8, C9): skip the term when k is 0; d = lambda.fma(lambda,
//! -r.powf(f)); d = 0 is NoValue; s = s + k * lambda.powf(e) / d. Then for (k, e) in (C10, C11),
//! (C12, C13), (C14, C15), (C16, C17): skip when k is 0; s = s + k * lambda.powf(e). n = sqrt(s).
//!
//! Both: a sum s = n^2 that is not finite or not greater than 0 is NoValue. A zero coefficient
//! skips its term, so 0 * lambda^e / 0 never makes a NaN.
//! ```
//!
//! Derivatives (tests in `tests/polynomial_derivatives.rs`,
//! spec in `spec/polynomial_derivatives.yaml`): [`polynomial_derivatives`] and
//! [`formula4_derivatives`] return `[n, dn/dlambda, d2n/dlambda2]`.
//!
//! Errors and values: `crate::error::no_value(reason)` and `crate::error::finite(v)` give
//! `Error::NoValue`. Copy the docs and tests of `crate::sellmeier` (seed): each public item has a
//! doc comment with the formula, the rules and an `# Errors` section.

use crate::error::{Error, Rule, check, check_rows, finite, no_value};
use crate::float::Float;

/// Returns the real index for a finite, positive square.
fn index_from_square<T: Float>(s: T) -> Result<T, Error> {
    let s = finite(s)?;
    if s > T::ZERO {
        Ok(s.sqrt())
    } else {
        Err(no_value(
            "n^2 is not greater than 0: no real refractive index",
        ))
    }
}

/// Tells you the refractive index when the material is given as a power series. Use it for
/// formula 3 of the database.
///
/// The refractive index of formula 3: `n^2 = a + sum c_i lambda^p_i`,
/// over the rows `[c_i, p_i]` of `terms`.
///
/// `lambda` must be finite and positive; `a` and all coefficients and exponents
/// must be finite. Terms are added in order; zero coefficients skip their powers.
/// Wavelength uses the unit of the coefficients.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument (`lambda`, `a`, or
/// `terms`). [`Error::NoValue`] means `n^2` is nonfinite or not positive.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::polynomial::polynomial;
/// // Test numbers: n^2 = 1 + 2 * 2^2 = 9.
/// let n = polynomial(2.0_f64, 1.0, &[[2.0, 2.0]]).unwrap();
/// assert_eq!(n.to_bits(), 3.0_f64.to_bits());
/// ```
///
/// # Usage
///
/// Use for formula 3 coefficients. `lambda` is in the unit of the coefficients.
///
/// # How it fits
///
/// [`formula4`] is the longer form of the same idea.
/// [`evaluate`](crate::formula::evaluate) calls this function for formula 3. Background: [power
/// series](https://en.wikipedia.org/wiki/Power_series).
///
/// # See also
///
/// - [`formula4`]: formula 4.
/// - [`crate::sellmeier::sellmeier`]: formula 1.
///
/// # References
///
/// - Method: `docs/methods/polynomial.md#polynomial`.
/// - Sources: `riidocs` (2014), formula, locator Formulas 3 and 4, page 1, read via; `riidocs` (2014), see-also, locator missing, not read.
pub fn polynomial<T: Float>(lambda: T, a: T, terms: &[[T; 2]]) -> Result<T, Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    let mut s = check("a", a, Rule::Finite)?;
    check_rows("terms", terms, [Rule::Finite, Rule::Finite])?;
    for &[c, p] in terms {
        if c.abs() <= T::ZERO {
            continue;
        }
        s = s + c * lambda.powf(p);
    }
    index_from_square(s)
}

/// Tells you the refractive index for formula 4 of the database. Use it when a material lists 17
/// numbers for that formula.
///
/// The refractive index of formula 4:
///
/// ```text
/// n^2 = C1 + C2 lambda^C3 / (lambda^2 - C4^C5)
/// + C6 lambda^C7 / (lambda^2 - C8^C9)
/// + C10 lambda^C11 + C12 lambda^C13 + C14 lambda^C15 + C16 lambda^C17
/// ```
///
/// Array `c` holds `C1` through `C17` in order.
///
/// `lambda` must be finite and positive. All coefficients must be finite;
/// `C4` and `C8` must also be nonnegative. Denominators use fused multiply-add.
/// Terms are summed in order, skipping zero coefficients before computing powers
/// or testing poles. Wavelength uses the unit of the coefficients.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument (`lambda` or `c`).
/// [`Error::NoValue`] means a nonzero term is at a pole, or `n^2` is nonfinite
/// or not positive.
///
/// # Usage
///
/// Use for formula 4 coefficients. `lambda` is in the unit of the coefficients.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::polynomial::formula4;
/// // Test numbers: only C1 = 2.25 is not zero, so n = 1.5.
/// let mut c = [0.0_f64; 17];
/// c[0] = 2.25;
/// let n = formula4(1.0, &c).unwrap();
/// assert!((n - 1.5).abs() <= 4.0 * f64::EPSILON);
/// ```
///
/// # How it fits
///
/// [`polynomial`] is the short form (formula 3).
/// [`evaluate`](crate::formula::evaluate) calls this function for formula 4 and fills missing
/// coefficients with 0. Background: [rational
/// function](https://en.wikipedia.org/wiki/Rational_function).
///
/// # See also
///
/// - [`polynomial`]: formula 3.
/// - [`crate::formula::evaluate`]: dispatch by formula number.
///
/// # References
///
/// - Method: `docs/methods/polynomial.md#formula4`.
/// - Sources: `riidocs` (2014), formula, locator Formulas 3 and 4, page 1, read via; `riidocs` (2014), see-also, locator missing, not read.
pub fn formula4<T: Float>(lambda: T, c: &[T; 17]) -> Result<T, Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    for (i, &value) in c.iter().enumerate() {
        let rule = if i == 3 || i == 7 {
            Rule::NonNegative
        } else {
            Rule::Finite
        };
        check("c", value, rule)?;
    }
    let mut s = c[0];
    for (k, e, r, f) in [(c[1], c[2], c[3], c[4]), (c[5], c[6], c[7], c[8])] {
        if k.abs() <= T::ZERO {
            continue;
        }
        let d = lambda.fma(lambda, -r.powf(f));
        if d.abs() <= T::ZERO {
            return Err(no_value("the wavelength is at a resonance of the model"));
        }
        s = s + k * lambda.powf(e) / d;
    }
    for (k, e) in [
        (c[9], c[10]),
        (c[11], c[12]),
        (c[13], c[14]),
        (c[15], c[16]),
    ] {
        if k.abs() <= T::ZERO {
            continue;
        }
        s = s + k * lambda.powf(e);
    }
    index_from_square(s)
}

/// Adds a power term `k lambda^e` to the sums `s`, `s1`, `s2` (`n^2` and its derivatives).
fn add_power<T: Float>(sums: &mut [T; 3], lambda: T, k: T, e: T) {
    let [s, s1, s2] = *sums;
    sums[0] = s + k * lambda.powf(e);
    if e.abs() > T::ZERO {
        sums[1] = s1 + k * e * lambda.powf(e - T::ONE);
        if (e - T::ONE).abs() > T::ZERO {
            sums[2] = s2 + k * e * (e - T::ONE) * lambda.powf(e - T::TWO);
        }
    }
}

/// Turns the sums `n^2`, its first and second derivative into `[n, dn, d2n]`.
fn from_sums<T: Float>(sums: [T; 3]) -> Result<[T; 3], Error> {
    let [s, s1, s2] = sums;
    let n = index_from_square(s)?;
    let dn = finite(s1 / (T::TWO * n))?;
    let d2n = finite((s2 - T::TWO * dn * dn) / (T::TWO * n))?;
    Ok([n, dn, d2n])
}

/// Gives the index of formula 3 and its first two slopes in one call. Use it when you need the
/// derivatives of a polynomial model.
///
/// The refractive index of formula 3 and its first two derivatives with respect to the
/// wavelength: `[n, dn/dlambda, d2n/dlambda2]`.
///
/// Rules and the value `n`: as [`polynomial`] (`n` has the same bits). Method: with `s = n^2`,
/// each term `k lambda^e` adds `k lambda^e` to `s`, `k e lambda^(e-1)` to `s'` and
/// `k e (e-1) lambda^(e-2)` to `s''`; then `dn = s' / (2 n)` and
/// `d2n = (s'' - 2 dn^2) / (2 n)`. Zero coefficients skip their terms.
///
/// # Usage
///
/// Use when formula 3 dispersion needs `[n, dn/dlambda, d2n/dlambda2]`. `lambda` is in the
/// unit of the coefficients; the derivatives are in the inverse unit and its square.
///
/// # Errors
///
/// [`Error::InvalidInput`] as [`polynomial`]. [`Error::NoValue`] if `n^2` is nonfinite or not
/// positive, or if a derivative is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::polynomial::polynomial_derivatives;
/// // Test numbers: n^2 = 1 + 2 lambda^2 = 9 at 2, so n = 3, dn = 8 / 6, d2n = (4 - 2 dn^2) / 6.
/// let [n, dn, d2n] = polynomial_derivatives(2.0_f64, 1.0, &[[2.0, 2.0]]).unwrap();
/// assert_eq!(n.to_bits(), 3.0_f64.to_bits());
/// assert!((dn - 4.0 / 3.0).abs() <= 8.0 * f64::EPSILON);
/// assert!((d2n - (4.0 - 2.0 * dn * dn) / 6.0).abs() <= 8.0 * f64::EPSILON);
/// ```
///
/// # How it fits
///
/// Call [`polynomial`] when you need the index alone. The
/// derivatives feed [`group_index`](crate::derived::group_index) and
/// [`group_velocity_dispersion`](crate::derived::group_velocity_dispersion).
///
/// # See also
///
/// - [`polynomial`]: the index alone.
/// - [`formula4_derivatives`]: derivatives of formula 4.
///
/// # References
///
/// - Method: `docs/methods/polynomial.md#polynomial_derivatives`.
/// - Sources: `riidocs` (2014), formula, locator Formulas 3 and 4, page 1, read via; `riidocs` (2014), see-also, locator missing, not read.
pub fn polynomial_derivatives<T: Float>(
    lambda: T,
    a: T,
    terms: &[[T; 2]],
) -> Result<[T; 3], Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    let a = check("a", a, Rule::Finite)?;
    check_rows("terms", terms, [Rule::Finite, Rule::Finite])?;
    let mut sums = [a, T::ZERO, T::ZERO];
    for &[c, p] in terms {
        if c.abs() <= T::ZERO {
            continue;
        }
        add_power(&mut sums, lambda, c, p);
    }
    from_sums(sums)
}

/// Gives the index of formula 4 and its first two slopes in one call. Use it when you need the
/// derivatives of the general formula.
///
/// The refractive index of formula 4 and its first two derivatives with respect to the
/// wavelength: `[n, dn/dlambda, d2n/dlambda2]`.
///
/// Rules and the value `n`: as [`formula4`] (`n` has the same bits). Method: a pole term
/// `t = k lambda^e / d`, with `d` as in [`formula4`], adds `t` to `s = n^2`; with
/// `u = e / lambda - 2 lambda / d` it adds `t u` to `s'` and
/// `t (u^2 - e / lambda^2 - 2 / d + 4 lambda^2 / d^2)` to `s''`. A power term adds as in
/// [`polynomial_derivatives`]. Then `dn = s' / (2 n)` and `d2n = (s'' - 2 dn^2) / (2 n)`.
///
/// # Usage
///
/// Use when formula 4 dispersion needs `[n, dn/dlambda, d2n/dlambda2]`. `lambda` is in the
/// unit of the coefficients; the derivatives are in the inverse unit and its square.
///
/// # Errors
///
/// [`Error::InvalidInput`] as [`formula4`]. [`Error::NoValue`] at a pole of a nonzero term, if
/// `n^2` is nonfinite or not positive, or if a derivative is nonfinite.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::polynomial::{formula4, formula4_derivatives};
/// // Test numbers: n^2 = 2.25 + 0.5 lambda^2.
/// let mut c = [0.0_f64; 17];
/// c[0] = 2.25;
/// c[9] = 0.5;
/// c[10] = 2.0;
/// let [n, dn, _] = formula4_derivatives(1.0, &c).unwrap();
/// assert_eq!(n.to_bits(), formula4(1.0, &c).unwrap().to_bits());
/// assert!(dn > 0.0);
/// ```
///
/// # How it fits
///
/// Call [`formula4`] when you need the index alone. The derivatives
/// feed [`group_index`](crate::derived::group_index) and
/// [`group_velocity_dispersion`](crate::derived::group_velocity_dispersion).
///
/// # See also
///
/// - [`formula4`]: the index alone.
/// - [`polynomial_derivatives`]: derivatives of formula 3.
///
/// # References
///
/// - Method: `docs/methods/polynomial.md#formula4_derivatives`.
/// - Sources: `riidocs` (2014), formula, locator Formulas 3 and 4, page 1, read via; `riidocs` (2014), see-also, locator missing, not read.
pub fn formula4_derivatives<T: Float>(lambda: T, c: &[T; 17]) -> Result<[T; 3], Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    for (i, &value) in c.iter().enumerate() {
        let rule = if i == 3 || i == 7 {
            Rule::NonNegative
        } else {
            Rule::Finite
        };
        check("c", value, rule)?;
    }
    let mut sums = [c[0], T::ZERO, T::ZERO];
    for (k, e, r, f) in [(c[1], c[2], c[3], c[4]), (c[5], c[6], c[7], c[8])] {
        if k.abs() <= T::ZERO {
            continue;
        }
        let d = lambda.fma(lambda, -r.powf(f));
        if d.abs() <= T::ZERO {
            return Err(no_value("the wavelength is at a resonance of the model"));
        }
        let t = k * lambda.powf(e) / d;
        let u = e / lambda - T::TWO * lambda / d;
        let four = T::TWO * T::TWO;
        let q = u * u - e / (lambda * lambda) - T::TWO / d + four * (lambda * lambda) / (d * d);
        sums[0] = sums[0] + t;
        sums[1] = sums[1] + t * u;
        sums[2] = sums[2] + t * q;
    }
    for (k, e) in [
        (c[9], c[10]),
        (c[11], c[12]),
        (c[13], c[14]),
        (c[15], c[16]),
    ] {
        if k.abs() <= T::ZERO {
            continue;
        }
        add_power(&mut sums, lambda, k, e);
    }
    from_sums(sums)
}

#[rustfmt::skip]
#[path = "generated/polynomial.rs"]
mod forms;
pub use forms::*;

/// Propagate independent measured wavelength and coefficients through [`formula4`].
///
/// # Usage
/// Arguments and units follow [`formula4`]; coefficients are independent.
/// # Precision
/// Nominal bits come from the plain call. Slopes use agreeing central differences
/// in f64; standard deviations use first-order propagation.
/// # Errors
/// Returns the errors of [`formula4`], including `Error::InvalidInput` and `Error::NoValue`,
/// invalid deviations, unavailable finite slopes or deviation overflow.
/// # Examples
/// ```
/// use ricemath_materials_optical::{polynomial::formula4_u, uncertain::Measured};
/// let c = [2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.1, -2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0].map(Measured::exact);
/// let result = formula4_u(Measured::exact(2.0_f64), &c).unwrap();
/// assert_eq!(result.std_dev, 0.0);
/// ```
/// # See also
/// [`formula4`], [`crate::uncertain::Measured`].
///
/// # References
///
/// - Sources: Same method as `formula4`.
pub fn formula4_u<T: Float>(
    lambda: crate::uncertain::Measured<T>,
    c: &[crate::uncertain::Measured<T>; 17],
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    let coefficients = c.map(|m| m.value());
    let value = formula4(lambda.value(), &coefficients)?;
    let mut x = [0.0; 18];
    let mut u = [0.0; 18];
    x[0] = lambda.value().to_f64();
    u[0] = lambda.std_dev().to_f64();
    for ((xi, ui), m) in x.iter_mut().zip(&mut u).skip(1).zip(c) {
        *xi = m.value().to_f64();
        *ui = m.std_dev().to_f64();
    }
    let names = core::array::from_fn(|i| if i == 0 { "lambda" } else { "c" });
    crate::uncertain::inputs(u, names, None)?;
    let (sd, warning) = crate::numeric_slope::std_devs(
        |x: &[f64; 18]| {
            let coefficients = core::array::from_fn(|i| x.get(i + 1).copied().unwrap_or(0.0));
            formula4(x[0], &coefficients).ok().map(|v| [v])
        },
        &names,
        &x,
        &u,
    )?;
    let std_dev = T::from_f64(sd[0]);
    if !std_dev.is_finite() {
        return Err(crate::uncertain::unavailable("output std_dev overflow").into());
    }
    Ok(crate::uncertain::Uncertain {
        value,
        std_dev,
        warning,
    })
}
