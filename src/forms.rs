//! The gas, retro and exotic models: refractiveindex.info formulas 6, 8 and 9.
//!
//! The specification is in `spec/forms.yaml` and the tests are in `tests/forms.rs`.
//!
//! Items to write (keep the signatures exactly; the spec file holds the formulas, the input rules,
//! the citations and the routes):
//!
//! ```text
//! pub fn gas<T: Float>(lambda: T, a: T, terms: &[[T; 2]]) -> Result<T, Error>
//! pub fn retro<T: Float>(lambda: T, c: &[T; 4]) -> Result<T, Error>
//! pub fn exotic<T: Float>(lambda: T, c: &[T; 6]) -> Result<T, Error>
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
//! gas: formula 6, n = 1 + a + sum b_i / (c_i - lambda^-2) over the terms [b_i, c_i]. Rules: lambda
//! P, a F, terms [F, F]. Method: u = T::ONE / (lambda * lambda); m = a; per term d = c - u, d = 0
//! is NoValue, m = m + b / d; n = T::ONE + m. A result n that is not finite or not greater than 0
//! is NoValue.
//!
//! retro: formula 8, (n^2 - 1) / (n^2 + 2) = C1 + C2 lambda^2 / (lambda^2 - C3) + C4 lambda^2.
//! Rules: lambda P, each of c F (name "c"). Method: l2 = lambda * lambda; d = lambda.fma(lambda,
//! -c3); d = 0 is NoValue; r = (c1 + (c2 * l2) / d) + c4 * l2; r >= T::ONE is NoValue; s = (T::ONE
//! + T::TWO * r) / (T::ONE - r); n = sqrt(s).
//!
//! exotic: formula 9, n^2 = C1 + C2 / (lambda^2 - C3) + C4 (lambda - C5) / ((lambda - C5)^2 + C6).
//! Rules: lambda P, each of c F (name "c"). Method: d = lambda.fma(lambda, -c3); d = 0 is NoValue;
//! e = lambda - c5; g = e * e + c6; g = 0 is NoValue; s = (c1 + c2 / d) + (c4 * e) / g; n =
//! sqrt(s).
//!
//! retro and exotic: a sum s = n^2 that is not finite or not greater than 0 is NoValue.
//! ```
//!
//! Errors and values: `crate::error::no_value(reason)` and `crate::error::finite(v)` give
//! `Error::NoValue`. Copy the docs and tests of `crate::sellmeier` (seed): each public item has a
//! doc comment with the formula, the rules and an `# Errors` section.

use crate::error::{Error, Rule, check, check_rows, finite, no_value};
use crate::float::Float;

const AT_POLE: &str = "the wavelength is at a pole of the model";

/// Returns the real refractive index from a finite, positive square.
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

/// Tells you the refractive index of a gas at one wavelength. Use it for formula 6 of the
/// database.
///
/// The gas refractive index (formula 6):
/// `n = 1 + a + sum b_i / (c_i - lambda^-2)` for terms `[b_i, c_i]`.
///
/// `lambda` must be finite and positive; `a` and every term coefficient must be finite.
/// The inverse squared wavelength is computed before the terms are summed in order.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument (`lambda`, `a` or `terms`).
/// [`Error::NoValue`] indicates a zero denominator or a nonfinite or nonpositive index.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::forms::gas;
/// // Test numbers: no dispersive terms, so n = 1 + a exactly.
/// assert_eq!(gas(2.0_f64, 0.25, &[]).unwrap().to_bits(), 1.25_f64.to_bits());
/// ```
///
/// # Usage
///
/// Use for formula 6 (gas) coefficients. `lambda` is in the unit of the coefficients.
///
/// # How it fits
///
/// [`retro`] and [`exotic`] are the two other special
/// forms. [`refractive_index`](crate::materials::refractive_index) uses this formula for the two
/// air records.
///
/// # See also
///
/// - [`retro`]: formula 8.
/// - [`exotic`]: formula 9.
///
/// # References
///
/// - Method: `docs/methods/forms.md#gas`.
/// - Sources: `riidocs` (2014), formula, locator Formulas 6 and 7, page 1, read via; `riidocs` (2014), see-also, locator missing, not read.
pub fn gas<T: Float>(lambda: T, a: T, terms: &[[T; 2]]) -> Result<T, Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    let a = check("a", a, Rule::Finite)?;
    check_rows("terms", terms, [Rule::Finite; 2])?;
    let u = T::ONE / (lambda * lambda);
    let mut m = a;
    for &[b, c] in terms {
        let d = c - u;
        if d.abs() <= T::ZERO {
            return Err(no_value(AT_POLE));
        }
        m = m + b / d;
    }
    let n = finite(T::ONE + m)?;
    if n > T::ZERO {
        Ok(n)
    } else {
        Err(no_value("n is not greater than 0"))
    }
}

/// Tells you the refractive index for formula 8 of the database. Use it when a material lists
/// four numbers for that formula.
///
/// The Lorentz-Lorenz refractive index (formula 8):
/// `(n^2 - 1) / (n^2 + 2) = C1 + C2 lambda^2 / (lambda^2 - C3) + C4 lambda^2`.
///
/// `lambda` must be finite and positive; every coefficient in `c = [C1, ..., C4]`
/// must be finite. The resonance denominator uses a fused multiply-add.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument (`lambda` or `c`).
/// [`Error::NoValue`] indicates a zero denominator, a right-hand side at least 1,
/// or a nonfinite or nonpositive `n^2`.
///
/// # Usage
///
/// Use for formula 8 coefficients. `lambda` is in micrometres.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::forms::retro;
/// // Test numbers: all coefficients zero, so n^2 = 1 and n = 1.
/// assert_eq!(retro(1.0_f64, &[0.0; 4]).unwrap(), 1.0);
/// ```
///
/// # How it fits
///
/// [`gas`] and [`exotic`] are the other special forms.
/// [`evaluate`](crate::formula::evaluate) calls this function for formula 8. Background:
/// [Lorentz-Lorenz equation](https://en.wikipedia.org/wiki/Lorentz%E2%80%93Lorenz_equation).
///
/// # See also
///
/// - [`gas`]: formula 6.
/// - [`exotic`]: formula 9.
///
/// # References
///
/// - Method: `docs/methods/forms.md#retro`.
/// - Sources: `riidocs` (2014), formula, locator Formulas 8 and 9, page 1, read via; `riidocs` (2014), see-also, locator missing, not read.
pub fn retro<T: Float>(lambda: T, c: &[T; 4]) -> Result<T, Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    check_rows("c", core::slice::from_ref(c), [Rule::Finite; 4])?;
    let &[c1, c2, c3, c4] = c;
    let l2 = lambda * lambda;
    let d = lambda.fma(lambda, -c3);
    if d.abs() <= T::ZERO {
        return Err(no_value(AT_POLE));
    }
    let r = (c1 + (c2 * l2) / d) + c4 * l2;
    if r >= T::ONE {
        return Err(no_value("the Lorentz-Lorenz sum is at least 1"));
    }
    let s = (T::ONE + T::TWO * r) / (T::ONE - r);
    index_from_square(s)
}

/// Tells you the refractive index for formula 9 of the database. Use it when a material lists six
/// numbers for that formula.
///
/// The exotic refractive index (formula 9):
/// `n^2 = C1 + C2 / (lambda^2 - C3) + C4 (lambda - C5) / ((lambda - C5)^2 + C6)`.
///
/// `lambda` must be finite and positive; every coefficient in `c = [C1, ..., C6]`
/// must be finite. The first denominator uses a fused multiply-add.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first invalid argument (`lambda` or `c`).
/// [`Error::NoValue`] indicates either zero denominator or nonfinite or nonpositive `n^2`.
///
/// # Usage
///
/// Use for formula 9 coefficients. `lambda` is in micrometres.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::forms::exotic;
/// // Test numbers: C2 = C4 = 0, so n^2 = C1 = 2.25 and n = 1.5.
/// let n = exotic(1.0_f64, &[2.25, 0.0, 0.0, 0.0, 0.0, 1.0]).unwrap();
/// assert!((n - 1.5).abs() <= 4.0 * f64::EPSILON);
/// ```
///
/// # How it fits
///
/// [`gas`] and [`retro`] are the other special forms.
/// [`evaluate`](crate::formula::evaluate) calls this function for formula 9.
///
/// # See also
///
/// - [`gas`]: formula 6.
/// - [`retro`]: formula 8.
///
/// # References
///
/// - Method: `docs/methods/forms.md#exotic`.
/// - Sources: `riidocs` (2014), formula, locator Formulas 8 and 9, page 1, read via; `riidocs` (2014), see-also, locator missing, not read.
pub fn exotic<T: Float>(lambda: T, c: &[T; 6]) -> Result<T, Error> {
    let lambda = check("lambda", lambda, Rule::Positive)?;
    check_rows("c", core::slice::from_ref(c), [Rule::Finite; 6])?;
    let &[c1, c2, c3, c4, c5, c6] = c;
    let d = lambda.fma(lambda, -c3);
    if d.abs() <= T::ZERO {
        return Err(no_value(AT_POLE));
    }
    let e = lambda - c5;
    let g = e * e + c6;
    if g.abs() <= T::ZERO {
        return Err(no_value(AT_POLE));
    }
    let s = (c1 + c2 / d) + (c4 * e) / g;
    index_from_square(s)
}

/// Gives the index of formula 6 (gases) and its first two slopes in one call. Use it when you
/// need the derivatives for a gas.
///
/// Gas index and wavelength derivatives `[n, dn/dlambda, d2n/dlambda2]`.
/// With `u = lambda^-2`, each term contributes `b u'/d^2` and
/// `b (u'' + 2 u'^2/d)/d^2`, where `d = c-u`.
/// # Errors
/// The rules and errors of [`gas`] apply, in the same order. A nonfinite derivative
/// gives [`Error::NoValue`]. The index has exactly the bits returned by [`gas`].
/// # Usage
/// Use the coefficient wavelength unit; derivatives have its inverse powers.
/// # Examples
/// ```
/// use ricemath_materials_optical::forms::gas_derivatives;
/// assert_eq!(gas_derivatives(1.0_f64, 0.25, &[]).unwrap(), [1.25, 0.0, 0.0]);
/// ```
///
/// # How it fits
///
/// Call [`gas`] when you need the index alone. The derivatives feed
/// [`group_index`](crate::derived::group_index) and
/// [`group_velocity_dispersion`](crate::derived::group_velocity_dispersion).
///
/// # See also
/// [`gas`], [`retro_derivatives`], [`exotic_derivatives`].
///
/// # References
///
/// - Method: `docs/methods/forms.md#gas_derivatives`.
/// - Sources: `riidocs` (2014), formula, locator Formulas 6 and 7, page 1, read via; `riidocs` (2014), see-also, locator missing, not read.
pub fn gas_derivatives<T: Float>(lambda: T, a: T, terms: &[[T; 2]]) -> Result<[T; 3], Error> {
    let n = gas(lambda, a, terms)?;
    let u = T::ONE / (lambda * lambda);
    let up = -T::TWO * u / lambda;
    let upp = T::from_f64(6.0) * (u / lambda) / lambda;
    let (mut dn, mut d2n) = (T::ZERO, T::ZERO);
    for &[b, c] in terms {
        if b.abs() <= T::ZERO {
            continue;
        }
        let d = c - u;
        let q = (b / d) / d;
        dn = dn + q * up;
        d2n = d2n + q * (upp + T::TWO * up * (up / d));
    }
    Ok([n, finite(dn)?, finite(d2n)?])
}

/// Gives the index of formula 8 and its first two slopes in one call. Use it when you need the
/// derivatives of the Lorentz-Lorenz form.
///
/// Retro index and wavelength derivatives `[n, dn/dlambda, d2n/dlambda2]`.
/// Differentiate `r`, then `s=(1+2r)/(1-r)`: `s'=3r'/(1-r)^2`,
/// `s''=3(r''+2r'^2/(1-r))/(1-r)^2`, and finally `n=sqrt(s)`.
/// # Errors
/// The rules and errors of [`retro`] apply, in the same order. A nonfinite derivative
/// gives [`Error::NoValue`]. The index has exactly the bits returned by [`retro`].
/// # Usage
/// Use the coefficient wavelength unit; derivatives have its inverse powers.
/// # Examples
/// ```
/// use ricemath_materials_optical::forms::retro_derivatives;
/// assert_eq!(retro_derivatives(1.0_f64, &[0.0; 4]).unwrap(), [1.0, 0.0, 0.0]);
/// ```
///
/// # How it fits
///
/// Call [`retro`] when you need the index alone. The derivatives feed
/// [`group_index`](crate::derived::group_index) and
/// [`group_velocity_dispersion`](crate::derived::group_velocity_dispersion).
///
/// # See also
/// [`retro`], [`gas_derivatives`], [`exotic_derivatives`].
///
/// # References
///
/// - Method: `docs/methods/forms.md#retro_derivatives`.
/// - Sources: `riidocs` (2014), formula, locator Formulas 8 and 9, page 1, read via; `riidocs` (2014), see-also, locator missing, not read.
pub fn retro_derivatives<T: Float>(lambda: T, c: &[T; 4]) -> Result<[T; 3], Error> {
    let n = retro(lambda, c)?;
    let &[c1, c2, c3, c4] = c;
    let l2 = lambda * lambda;
    let d = lambda.fma(lambda, -c3);
    let r = (c1 + (c2 * l2) / d) + c4 * l2;
    let q = (c2 / d) * (c3 / d);
    let rp = -T::TWO * q * lambda + T::TWO * c4 * lambda;
    let rpp = q * (T::from_f64(8.0) * (l2 / d) - T::TWO) + T::TWO * c4;
    let h = T::ONE - r;
    let sp = T::from_f64(3.0) * (rp / h) / h;
    let spp = (T::from_f64(3.0) / h) * ((rpp + T::TWO * rp * (rp / h)) / h);
    let dn = sp / (T::TWO * n);
    let d2n = (spp - T::TWO * dn * dn) / (T::TWO * n);
    Ok([n, finite(dn)?, finite(d2n)?])
}

/// Gives the index of formula 9 and its first two slopes in one call. Use it when you need the
/// derivatives of the exotic form.
///
/// Exotic index and wavelength derivatives `[n, dn/dlambda, d2n/dlambda2]`.
/// Differentiate `s=n^2` using `d=lambda^2-C3`, `e=lambda-C5`, `g=e^2+C6`.
/// Then `dn=s'/(2n)` and `d2n=(s''-2dn^2)/(2n)`.
/// # Errors
/// The rules and errors of [`exotic`] apply, in the same order. A nonfinite derivative
/// gives [`Error::NoValue`]. The index has exactly the bits returned by [`exotic`].
/// # Usage
/// Use the coefficient wavelength unit; derivatives have its inverse powers.
/// # Examples
/// ```
/// use ricemath_materials_optical::forms::exotic_derivatives;
/// let y = exotic_derivatives(1.0_f64, &[2.25, 0.0, 0.0, 0.0, 0.0, 1.0]).unwrap();
/// assert_eq!(y, [1.5, 0.0, 0.0]);
/// ```
///
/// # How it fits
///
/// Call [`exotic`] when you need the index alone. The derivatives feed
/// [`group_index`](crate::derived::group_index) and
/// [`group_velocity_dispersion`](crate::derived::group_velocity_dispersion).
///
/// # See also
/// [`exotic`], [`gas_derivatives`], [`retro_derivatives`].
///
/// # References
///
/// - Method: `docs/methods/forms.md#exotic_derivatives`.
/// - Sources: `riidocs` (2014), formula, locator Formulas 8 and 9, page 1, read via; `riidocs` (2014), see-also, locator missing, not read.
pub fn exotic_derivatives<T: Float>(lambda: T, c: &[T; 6]) -> Result<[T; 3], Error> {
    let n = exotic(lambda, c)?;
    let &[_, c2, c3, c4, c5, c6] = c;
    let d = lambda.fma(lambda, -c3);
    let e = lambda - c5;
    let g = e * e + c6;
    let q = (c2 / d) / d;
    let t = (c4 / g) / g;
    let sp = -T::TWO * q * lambda + t * (c6 - e * e);
    let spp = q * (T::from_f64(8.0) * ((lambda * lambda) / d) - T::TWO)
        + T::TWO * t * (e / g) * (e * e - T::from_f64(3.0) * c6);
    let dn = sp / (T::TWO * n);
    let d2n = (spp - T::TWO * dn * dn) / (T::TWO * n);
    Ok([n, finite(dn)?, finite(d2n)?])
}

#[expect(
    clippy::module_inception,
    reason = "the generator names its wrapper module forms in every parent module"
)]
#[rustfmt::skip]
#[path = "generated/forms.rs"]
mod forms;
pub use forms::*;

/// Propagate independent measured wavelength and coefficients through [`retro`].
///
/// # Usage
/// Arguments and units follow [`retro`]; coefficients are independent.
/// # Precision
/// Nominal bits come from the plain call. Slopes use agreeing central differences
/// in f64; standard deviations use first-order propagation.
/// # Errors
/// Returns the errors of [`retro`], including `Error::InvalidInput` and `Error::NoValue`,
/// invalid deviations, unavailable finite slopes or deviation overflow.
/// # Examples
/// ```
/// use ricemath_materials_optical::{forms::retro_u, uncertain::Measured};
/// let c = [0.1, 0.05, 0.25, 0.001].map(Measured::exact);
/// let result = retro_u(Measured::exact(2.0_f64), &c).unwrap();
/// assert_eq!(result.std_dev, 0.0);
/// ```
/// # See also
/// [`retro`], [`crate::uncertain::Measured`].
///
/// # References
///
/// - Sources: Same method as `retro`.
pub fn retro_u<T: Float>(
    lambda: crate::uncertain::Measured<T>,
    c: &[crate::uncertain::Measured<T>; 4],
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    let coefficients = c.map(|m| m.value());
    let value = retro(lambda.value(), &coefficients)?;
    let mut x = [0.0; 5];
    let mut u = [0.0; 5];
    x[0] = lambda.value().to_f64();
    u[0] = lambda.std_dev().to_f64();
    for ((xi, ui), m) in x.iter_mut().zip(&mut u).skip(1).zip(c) {
        *xi = m.value().to_f64();
        *ui = m.std_dev().to_f64();
    }
    let names = core::array::from_fn(|i| if i == 0 { "lambda" } else { "c" });
    crate::uncertain::inputs(u, names, None)?;
    let (sd, warning) = crate::numeric_slope::std_devs(
        |x: &[f64; 5]| {
            let coefficients = core::array::from_fn(|i| x.get(i + 1).copied().unwrap_or(0.0));
            retro(x[0], &coefficients).ok().map(|v| [v])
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

/// Propagate independent measured wavelength and coefficients through [`exotic`].
///
/// # Usage
/// Arguments and units follow [`exotic`]; coefficients are independent.
/// # Precision
/// Nominal bits come from the plain call. Slopes use agreeing central differences
/// in f64; standard deviations use first-order propagation.
/// # Errors
/// Returns the errors of [`retro`], including `Error::InvalidInput` and `Error::NoValue`,
/// invalid deviations, unavailable finite slopes or deviation overflow.
/// # Examples
/// ```
/// use ricemath_materials_optical::{forms::exotic_u, uncertain::Measured};
/// let c = [2.0, 0.3, 0.25, 0.2, 0.4, 0.5].map(Measured::exact);
/// let result = exotic_u(Measured::exact(2.0_f64), &c).unwrap();
/// assert_eq!(result.std_dev, 0.0);
/// ```
/// # See also
/// [`exotic`], [`crate::uncertain::Measured`].
///
/// # References
///
/// - Sources: Same method as `exotic`.
pub fn exotic_u<T: Float>(
    lambda: crate::uncertain::Measured<T>,
    c: &[crate::uncertain::Measured<T>; 6],
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    let coefficients = c.map(|m| m.value());
    let value = exotic(lambda.value(), &coefficients)?;
    let mut x = [0.0; 7];
    let mut u = [0.0; 7];
    x[0] = lambda.value().to_f64();
    u[0] = lambda.std_dev().to_f64();
    for ((xi, ui), m) in x.iter_mut().zip(&mut u).skip(1).zip(c) {
        *xi = m.value().to_f64();
        *ui = m.std_dev().to_f64();
    }
    let names = core::array::from_fn(|i| if i == 0 { "lambda" } else { "c" });
    crate::uncertain::inputs(u, names, None)?;
    let (sd, warning) = crate::numeric_slope::std_devs(
        |x: &[f64; 7]| {
            let coefficients = core::array::from_fn(|i| x.get(i + 1).copied().unwrap_or(0.0));
            exotic(x[0], &coefficients).ok().map(|v| [v])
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

/// Propagate independent measured inputs through [`gas`].
/// # Usage
/// Units follow [`gas`]. `work` must have at least `terms.len()` rows;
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
/// use ricemath_materials_optical::{forms::gas_u, uncertain::Measured};
/// let result = gas_u(Measured::exact(2.0_f64), Measured::exact(1.5), &[], &mut []).unwrap();
/// assert_eq!(result.std_dev, 0.0);
/// ```
/// # See also
/// [`gas`], [`crate::uncertain::Measured`].
///
/// # References
///
/// - Sources: Same method as `gas`.
pub fn gas_u<T: Float>(
    lambda: crate::uncertain::Measured<T>,
    a: crate::uncertain::Measured<T>,
    terms: &[[crate::uncertain::Measured<T>; 2]],
    work: &mut [[T; 2]],
) -> Result<crate::uncertain::Uncertain<T>, crate::uncertain::UncertainError> {
    let work = work
        .get_mut(..terms.len())
        .ok_or_else(|| crate::error::invalid("work", "fewer rows than terms"))?;
    for (row, measured) in work.iter_mut().zip(terms) {
        *row = measured.map(|m| m.value());
    }
    let value = gas(lambda.value(), a.value(), work)?;
    let l = lambda.value().to_f64();
    let u = [lambda.std_dev().to_f64(), a.std_dev().to_f64()];
    crate::uncertain::inputs(u, ["lambda", "a"], None)?;
    let mut sd = u[1];
    let mut warning =
        crate::uncertain::limits([l, a.value().to_f64()], u, ["lambda", "a"], [true, false]);
    if u[0] > 0.0 {
        let derivative = gas_derivatives(lambda.value(), a.value(), work)?[1].to_f64();
        sd = libm::hypot(sd, derivative * u[0]);
    }
    for row in terms {
        let [b, p] = row.map(|m| m.value().to_f64());
        let deviations = row.map(|m| m.std_dev().to_f64());
        crate::uncertain::inputs(deviations, ["terms", "terms"], None)?;
        let d = p - 1.0 / (l * l);
        let gradients = [1.0 / d, -b / (d * d)];
        for (g, u) in gradients.into_iter().zip(deviations) {
            if u > 0.0 {
                sd = libm::hypot(sd, g * u);
            }
        }
    }
    // A nominal sample two deviations away is a warning, not a rejection.
    if u[0] > 0.0
        && (gas(T::from_f64(l - 2.0 * u[0]), a.value(), work).is_err()
            || gas(T::from_f64(l + 2.0 * u[0]), a.value(), work).is_err())
    {
        warning = Some(crate::uncertain::near("lambda"));
    }
    let std_dev = T::from_f64(sd);
    if !std_dev.is_finite() {
        return Err(crate::uncertain::unavailable("output std_dev overflow").into());
    }
    Ok(crate::uncertain::Uncertain {
        value,
        std_dev,
        warning,
    })
}
