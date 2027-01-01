//! The built-in material coefficients (13 records from papers, CC0 database layout) and their
//! refractive index.
//!
//! The specification is in `spec/materials.yaml` and the tests are in `tests/materials.rs`.
//!
//! Items to write (keep the signatures exactly; the spec file holds the formulas, the input rules,
//! the citations and the routes):
//!
//! ```text
//! pub struct Material {
//!     pub name: &'static str,
//!     pub formula: u8,
//!     pub coefficients: &'static [f64],
//!     pub range_um: [f64; 2],
//!     pub references: &'static str,
//! }
//! pub const MATERIALS: [Material; 13]
//! pub fn material(index: usize) -> Option<&'static Material>
//! pub fn find(name: &str) -> Option<&'static Material>
//! pub fn refractive_index<T: Float>(material: &Material, lambda_um: T) -> Result<T, Error>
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
//! Derive Clone, Copy, Debug, PartialEq for Material and give each field a doc comment (formula:
//! the refractiveindex.info formula number; coefficients: C1, C2, ... as listed; range_um: the
//! wavelength range of the record in um; references: the paper).
//!
//! MATERIALS holds exactly the records of the table below, in this order (name | formula |
//! coefficients | range_um | references). Type the Rust table from this text; write each literal
//! with `_` separators where clippy asks (the value must not change). The test compares every
//! record with the `material` rows of exact.tsv bit for bit.
//!
//! material(index): MATERIALS.get(index). find(name): the record with exactly this name (case and
//! spaces count), or None.
//!
//! refractive_index: Rules: lambda_um finite and range_um[0] <= lambda_um.to_f64() <= range_um[1]
//! (InvalidInput "lambda_um": no extrapolation outside the data). Then copy the coefficients with
//! T::from_f64 into a local [T; 17] and return crate::formula::evaluate(formula, &c[..len],
//! lambda_um).
//!
//! Data rule: the records are paper coefficients in the layout of the CC0
//! refractiveindex.info database; no manufacturer datasheet, no Palik or CRC table.
//! The values were typed by the seed author from memory and are checked against the CC0 files
//! before the first publish. A change to the code does not add, remove or change a
//! record.
//!
//! Fixture layout: exact.tsv `material` args the index, value
//! `name|formula|c1,...|lo,hi|references` with floats as 16 hex digits (common::hex), `none` past
//! the end; `find` args the name, value the index or `none`; values.tsv `refractive_index` args
//! `index,lambda_um`.
//! ```
//!
//! ```text
//! fused_silica | 1 | [0.0, 0.6961663, 0.0684043, 0.4079426, 0.1162414, 0.8974794, 9.896161] | [0.21, 6.7] | I. H. Malitson. Interspecimen comparison of the refractive index of fused silica, J. Opt. Soc. Am. 55, 1205-1209 (1965)
//! sapphire_ordinary | 1 | [0.0, 1.4313493, 0.0726631, 0.65054713, 0.1193242, 5.3414021, 18.028251] | [0.2, 5.0] | I. H. Malitson and M. J. Dodge. Refractive index and birefringence of synthetic sapphire, J. Opt. Soc. Am. 62, 1405 (1972)
//! sapphire_extraordinary | 1 | [0.0, 1.5039759, 0.0740288, 0.55069141, 0.1216529, 6.5927379, 20.072248] | [0.2, 5.0] | I. H. Malitson and M. J. Dodge. Refractive index and birefringence of synthetic sapphire, J. Opt. Soc. Am. 62, 1405 (1972)
//! calcium_fluoride | 1 | [0.0, 0.5675888, 0.050263605, 0.4710914, 0.1003909, 3.8484723, 34.64904] | [0.23, 9.7] | I. H. Malitson. A redetermination of some optical properties of calcium fluoride, Appl. Opt. 2, 1103-1107 (1963)
//! barium_fluoride | 1 | [0.0, 0.643356, 0.057789, 0.506762, 0.10968, 3.8261, 46.3864] | [0.27, 10.3] | I. H. Malitson. Refractive properties of barium fluoride, J. Opt. Soc. Am. 54, 628-632 (1964)
//! magnesium_fluoride_ordinary | 1 | [0.0, 0.48755108, 0.04338408, 0.39875031, 0.09461442, 2.3120353, 23.793604] | [0.2, 7.0] | M. J. Dodge. Refractive properties of magnesium fluoride, Appl. Opt. 23, 1980-1985 (1984)
//! magnesium_fluoride_extraordinary | 1 | [0.0, 0.41344023, 0.03684262, 0.50497499, 0.09076162, 2.4904862, 23.771995] | [0.2, 7.0] | M. J. Dodge. Refractive properties of magnesium fluoride, Appl. Opt. 23, 1980-1985 (1984)
//! zinc_selenide | 1 | [0.0, 4.45813734, 0.200859853, 0.467216334, 0.391371166, 2.8956629, 47.1362108] | [0.54, 18.2] | J. Connolly, B. diBenedetto and R. Donadio. Specifications of Raytran material, Proc. SPIE 181, 141-144 (1979)
//! silicon | 1 | [0.0, 10.6684293, 0.301516485, 0.0030434748, 1.13475115, 1.54133408, 1104.0] | [1.36, 11.0] | C. D. Salzberg and J. J. Villa. Infrared refractive indexes of silicon, germanium and modified selenium glass, J. Opt. Soc. Am. 47, 244-246 (1957)
//! diamond | 1 | [0.0, 0.3306, 0.175, 4.3356, 0.106] | [0.225, 0.644] | F. Peter. Ueber Brechungsindizes und Absorptionskonstanten des Diamanten zwischen 644 und 226 mu, Z. Phys. 15, 358-368 (1923)
//! yttrium_aluminium_garnet | 2 | [0.0, 2.282, 0.01185, 3.27644, 282.734] | [0.4, 5.0] | D. E. Zelmon, D. L. Small and R. Page. Refractive-index measurements of undoped yttrium aluminum garnet from 0.4 to 5.0 um, Appl. Opt. 37, 4933-4935 (1998)
//! air_ciddor | 6 | [0.0, 0.05792105, 238.0185, 0.00167917, 57.362] | [0.23, 1.69] | P. E. Ciddor. Refractive index of air: new equations for the visible and near infrared, Appl. Opt. 35, 1566-1573 (1996)
//! air_peck_reeder | 6 | [8.06051e-05, 0.0248099, 132.274, 0.000174557, 39.32957] | [0.23, 1.69] | E. R. Peck and K. Reeder. Dispersion of air, J. Opt. Soc. Am. 62, 958-962 (1972)
//! ```
//!
//! Errors and values: `crate::error::no_value(reason)` and `crate::error::finite(v)` give
//! `Error::NoValue`. Copy the docs and tests of `crate::sellmeier` (seed): each public item has a
//! doc comment with the formula, the rules and an `# Errors` section.

use crate::error::{Error, Rule, check, invalid};
use crate::float::Float;
/// Paper coefficients and the valid wavelength range of one material model.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    /// The exact lookup name of the record.
    pub name: &'static str,
    /// The refractiveindex.info formula number.
    pub formula: u8,
    /// Coefficients C1, C2, ... as listed.
    pub coefficients: &'static [f64],
    /// The wavelength range of the record in micrometres, inclusive.
    pub range_um: [f64; 2],
    /// The paper reporting the coefficients.
    pub references: &'static str,
}
/// The 13 paper-coefficient records in the CC0 refractiveindex.info database layout.
///
/// Values and references follow the table in the module documentation. Their check
/// against the database files remains a release requirement described in spec/materials.yaml.
pub const MATERIALS: [Material; 13] = [
    Material {
        name: "fused_silica",
        formula: 1,
        coefficients: &[
            0.0,
            0.696_166_3,
            0.068_404_3,
            0.407_942_6,
            0.116_241_4,
            0.897_479_4,
            9.896_161,
        ],
        range_um: [0.21, 6.7],
        references: "I. H. Malitson. Interspecimen comparison of the refractive index of fused silica, J. Opt. Soc. Am. 55, 1205-1209 (1965)",
    },
    Material {
        name: "sapphire_ordinary",
        formula: 1,
        coefficients: &[
            0.0,
            1.431_349_3,
            0.072_663_1,
            0.650_547_13,
            0.119_324_2,
            5.341_402_1,
            18.028_251,
        ],
        range_um: [0.2, 5.0],
        references: "I. H. Malitson and M. J. Dodge. Refractive index and birefringence of synthetic sapphire, J. Opt. Soc. Am. 62, 1405 (1972)",
    },
    Material {
        name: "sapphire_extraordinary",
        formula: 1,
        coefficients: &[
            0.0,
            1.503_975_9,
            0.074_028_8,
            0.550_691_41,
            0.121_652_9,
            6.592_737_9,
            20.072_248,
        ],
        range_um: [0.2, 5.0],
        references: "I. H. Malitson and M. J. Dodge. Refractive index and birefringence of synthetic sapphire, J. Opt. Soc. Am. 62, 1405 (1972)",
    },
    Material {
        name: "calcium_fluoride",
        formula: 1,
        coefficients: &[
            0.0,
            0.567_588_8,
            0.050_263_605,
            0.471_091_4,
            0.100_390_9,
            3.848_472_3,
            34.649_04,
        ],
        range_um: [0.23, 9.7],
        references: "I. H. Malitson. A redetermination of some optical properties of calcium fluoride, Appl. Opt. 2, 1103-1107 (1963)",
    },
    Material {
        name: "barium_fluoride",
        formula: 1,
        coefficients: &[
            0.0, 0.643_356, 0.057_789, 0.506_762, 0.109_68, 3.8261, 46.3864,
        ],
        range_um: [0.27, 10.3],
        references: "I. H. Malitson. Refractive properties of barium fluoride, J. Opt. Soc. Am. 54, 628-632 (1964)",
    },
    Material {
        name: "magnesium_fluoride_ordinary",
        formula: 1,
        coefficients: &[
            0.0,
            0.487_551_08,
            0.043_384_08,
            0.398_750_31,
            0.094_614_42,
            2.312_035_3,
            23.793_604,
        ],
        range_um: [0.2, 7.0],
        references: "M. J. Dodge. Refractive properties of magnesium fluoride, Appl. Opt. 23, 1980-1985 (1984)",
    },
    Material {
        name: "magnesium_fluoride_extraordinary",
        formula: 1,
        coefficients: &[
            0.0,
            0.413_440_23,
            0.036_842_62,
            0.504_974_99,
            0.090_761_62,
            2.490_486_2,
            23.771_995,
        ],
        range_um: [0.2, 7.0],
        references: "M. J. Dodge. Refractive properties of magnesium fluoride, Appl. Opt. 23, 1980-1985 (1984)",
    },
    Material {
        name: "zinc_selenide",
        formula: 1,
        coefficients: &[
            0.0,
            4.458_137_34,
            0.200_859_853,
            0.467_216_334,
            0.391_371_166,
            2.895_662_9,
            47.136_210_8,
        ],
        range_um: [0.54, 18.2],
        references: "J. Connolly, B. diBenedetto and R. Donadio. Specifications of Raytran material, Proc. SPIE 181, 141-144 (1979)",
    },
    Material {
        name: "silicon",
        formula: 1,
        coefficients: &[
            0.0,
            10.668_429_3,
            0.301_516_485,
            0.003_043_474_8,
            1.134_751_15,
            1.541_334_08,
            1104.0,
        ],
        range_um: [1.36, 11.0],
        references: "C. D. Salzberg and J. J. Villa. Infrared refractive indexes of silicon, germanium and modified selenium glass, J. Opt. Soc. Am. 47, 244-246 (1957)",
    },
    Material {
        name: "diamond",
        formula: 1,
        coefficients: &[0.0, 0.3306, 0.175, 4.3356, 0.106],
        range_um: [0.225, 0.644],
        references: "F. Peter. Ueber Brechungsindizes und Absorptionskonstanten des Diamanten zwischen 644 und 226 mu, Z. Phys. 15, 358-368 (1923)",
    },
    Material {
        name: "yttrium_aluminium_garnet",
        formula: 2,
        coefficients: &[0.0, 2.282, 0.011_85, 3.276_44, 282.734],
        range_um: [0.4, 5.0],
        references: "D. E. Zelmon, D. L. Small and R. Page. Refractive-index measurements of undoped yttrium aluminum garnet from 0.4 to 5.0 um, Appl. Opt. 37, 4933-4935 (1998)",
    },
    Material {
        name: "air_ciddor",
        formula: 6,
        coefficients: &[0.0, 0.057_921_05, 238.0185, 0.001_679_17, 57.362],
        range_um: [0.23, 1.69],
        references: "P. E. Ciddor. Refractive index of air: new equations for the visible and near infrared, Appl. Opt. 35, 1566-1573 (1996)",
    },
    Material {
        name: "air_peck_reeder",
        formula: 6,
        coefficients: &[8.060_51e-05, 0.024_809_9, 132.274, 0.000_174_557, 39.329_57],
        range_um: [0.23, 1.69],
        references: "E. R. Peck and K. Reeder. Dispersion of air, J. Opt. Soc. Am. 62, 958-962 (1972)",
    },
];
/// Return the built-in record at `index`, or `None` past the end of [`MATERIALS`].
#[must_use]
/// Gives you one of the 13 built-in material records by its place in the list. Use it to step
/// through all records.
///
///
/// # Usage
///
/// Use to walk the 13 built-in records by position.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::material;
/// assert!(material(0).is_some());
/// assert!(material(13).is_none());
/// ```
///
/// # How it fits
///
/// Use [`find`] to look up a record by name. Pass the record to
/// [`refractive_index`].
///
/// # See also
///
/// - [`find`]: look up a record by name.
/// - [`refractive_index`]: evaluate a record.
///
/// # References
///
/// - Method: `docs/methods/materials.md#material`.
/// - Sources: definition in this library, see the method section.
pub fn material(index: usize) -> Option<&'static Material> {
    MATERIALS.get(index)
}
/// Find a built-in record by its exact name; case and spaces count.
/// Returns `None` when the name is absent.
#[must_use]
/// Gives you a built-in material record by its name. Use it when you know the name.
///
///
/// # Usage
///
/// Use when you know the exact name of a built-in record.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::{find, material};
/// let first = material(0).unwrap();
/// assert!(find(first.name).is_some());
/// assert!(find("no such material").is_none());
/// ```
///
/// # How it fits
///
/// Use [`material`] to walk the records by place. Pass the record to
/// [`refractive_index`].
///
/// # See also
///
/// - [`material`]: look up a record by position.
/// - [`refractive_index`]: evaluate a record.
///
/// # References
///
/// - Method: `docs/methods/materials.md#find`.
/// - Sources: definition in this library, see the method section.
pub fn find(name: &str) -> Option<&'static Material> {
    MATERIALS.iter().find(|record| record.name == name)
}
/// Tells you the refractive index of a built-in material at one wavelength. Use it when you want
/// a number for a known material and no setup.
///
/// Evaluate the record's refractiveindex.info formula at `lambda_um` in micrometres.
///
/// Checks that the wavelength is finite and inside the inclusive `range_um` using
/// its exact f64 value, then calls [`crate::formula::evaluate`] with the published
/// f64 coefficients and the wavelength widened to f64. The result is rounded once
/// to the caller's number type. No extrapolation is performed.
///
/// The caller chooses the number type, `f32` or `f64`. Published coefficients
/// stay in `f64`; the caller wavelength is widened to `f64`, and the result
/// is rounded once to the caller type.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `lambda_um` for a nonfinite or out-of-range
/// wavelength. The formula evaluator's errors are returned unchanged, including
/// invalid formula numbers or coefficients and [`Error::NoValue`] at a pole,
/// outside the real-index domain, or on overflow.
///
/// # Usage
///
/// Use to get `n` of a built-in record. `lambda_um` is in micrometres and inside the
/// `range_um` of the record.
///
/// # Examples
///
/// ```
/// use ricemath_materials_optical::{material, refractive_index};
/// let record = material(0).unwrap();
/// let lambda = 0.5 * (record.range_um[0] + record.range_um[1]);
/// let n = refractive_index(record, lambda)?;
/// assert!(n.is_finite() && n > 0.0);
/// # Ok::<(), ricemath_materials_optical::Error>(())
/// ```
///
/// # How it fits
///
/// Get the record with [`find`] or
/// [`material`]. For your own coefficients, call
/// [`evaluate`](crate::formula::evaluate) or one formula function such as
/// [`sellmeier`](crate::sellmeier::sellmeier).
///
/// # See also
///
/// - [`find`]: look up a record by name.
/// - [`crate::formula::evaluate`]: evaluate your own coefficients.
///
/// # References
///
/// - Method: `docs/methods/materials.md#refractive_index`.
/// - Sources: `polyanskiy2024` (2024), constants, locator missing, not read. Not complete: the source was not read (read: none, locator: missing).
pub fn refractive_index<T: Float>(material: &Material, lambda_um: T) -> Result<T, Error> {
    let lambda_um = check("lambda_um", lambda_um, Rule::Finite)?;
    let [lo, hi] = material.range_um;
    if !(lo..=hi).contains(&lambda_um.to_f64()) {
        return Err(invalid(
            "lambda_um",
            "must be inside the material wavelength range",
        ));
    }
    // D45: published coefficients are f64; evaluate in f64 and round once.
    let mut c = [0.0_f64; 17];
    let len = material.coefficients.len();
    let Some(coefficients) = c.get_mut(..len) else {
        return Err(invalid("coefficients", "must have at most 17 entries"));
    };
    coefficients.copy_from_slice(material.coefficients);
    let n = crate::formula::evaluate(material.formula, coefficients, lambda_um.to_f64())?;
    Ok(T::from_f64(n))
}

use crate::uncertain::{Measured, Propagated, Uncertain, UncertainError, finish, inputs};

/// Propagate wavelength uncertainty through [`refractive_index`].
/// # Usage
/// Material coefficients are fixed metadata. Wavelength and its deviation are in um.
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope; see the errors of [`refractive_index`].
/// # Examples
/// ```
/// use ricemath_materials_optical::{materials::{MATERIALS, refractive_index_u}, uncertain::Measured};
/// let result = refractive_index_u(&MATERIALS[0], Measured::exact(0.55_f64)).unwrap();
/// assert_eq!(result.std_dev, 0.0);
/// ```
/// # See also
/// [`refractive_index`], [`refractive_index_propagate`].
///
/// # References
///
/// - Sources: Same method as `refractive_index`.
pub fn refractive_index_u<T: Float>(
    material: &Material,
    lambda_um: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    Ok(material_uncertain(
        material,
        [lambda_um.value()],
        [lambda_um.std_dev()],
        None,
        false,
    )?
    .output)
}
/// Propagate wavelength covariance and return the full wavelength derivative.
/// # Usage
/// A one-input correlation matrix must contain only 1. Wavelength is in um.
/// # Errors
/// Returns [`Error::InvalidInput`] or [`Error::NoValue`] as the plain call does, invalid standard deviations or correlations, or an unavailable slope; see the errors of [`refractive_index`].
/// # Examples
/// ```
/// use ricemath_materials_optical::materials::{MATERIALS, refractive_index_propagate};
/// let result = refractive_index_propagate(&MATERIALS[0], [0.55_f64], [0.001], None).unwrap();
/// assert!(result.output.std_dev > 0.0);
/// ```
/// # See also
/// [`refractive_index`], [`refractive_index_u`].
///
/// # References
///
/// - Sources: Same method as `refractive_index`.
pub fn refractive_index_propagate<T: Float>(
    material: &Material,
    values: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    material_uncertain(material, values, std_dev, correlation, true)
}
fn material_uncertain<T: Float>(
    m: &Material,
    v: [T; 1],
    u: [T; 1],
    r: Option<[[T; 1]; 1]>,
    full: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let l = inputs(u, ["lambda_um"], r)?;
    let value = refractive_index(m, v[0])?;
    let x = v[0].to_f64();
    let sigma = u[0].to_f64();
    let warning =
        if sigma > 0.0 && (x - 2.0 * sigma < m.range_um[0] || x + 2.0 * sigma > m.range_um[1]) {
            Some(crate::uncertain::near("lambda_um"))
        } else {
            None
        };
    let slope = material_slope(m, x, refractive_index(m, x)?).unwrap_or(f64::NAN);
    Ok(finish(value, [slope], u, &l, warning, full)?)
}
fn material_slope(m: &Material, x: f64, n: f64) -> Result<f64, Error> {
    let mut c = [0.0; 17];
    for (slot, v) in c.iter_mut().zip(m.coefficients) {
        *slot = *v;
    }
    let [a, tail @ ..] = c;
    let mut terms = [[0.0; 2]; 8];
    let mut count = 0;
    let nonzero = tail.chunks_exact(2).filter_map(|pair| match pair {
        &[b, r] if b.abs() > 0.0 => Some([b, r]),
        _ => None,
    });
    for (slot, pair) in terms.iter_mut().zip(nonzero) {
        *slot = pair;
        count += 1;
    }
    let (terms, _) = terms.split_at(count);
    Ok(match m.formula {
        1 | 2 => {
            let mut derivative = 0.0;
            for &[b, r] in terms {
                if b.abs() > 0.0 {
                    let resonance = if m.formula == 1 { r * r } else { r };
                    let den = if m.formula == 1 {
                        (x - r) * (x + r)
                    } else {
                        x.fma(x, -r)
                    };
                    derivative -= 2.0 * b * x * resonance / (den * den);
                }
            }
            derivative / (2.0 * n)
        }
        3 => crate::polynomial::polynomial_derivatives(x, a, terms)?[1],
        4 => crate::polynomial::formula4_derivatives(x, &c)?[1],
        5 => crate::cauchy::cauchy_derivatives(x, a, terms)?[1],
        6 => crate::forms::gas_derivatives(x, a, terms)?[1],
        7 => crate::cauchy::herzberger_derivatives(x, &[c[0], c[1], c[2], c[3], c[4], c[5]])?[1],
        8 => crate::forms::retro_derivatives(x, &[c[0], c[1], c[2], c[3]])?[1],
        _ => crate::forms::exotic_derivatives(x, &[c[0], c[1], c[2], c[3], c[4], c[5]])?[1],
    })
}

#[rustfmt::skip]
#[path = "generated/materials.rs"]
mod forms;
pub use forms::*;
