//! The built-in material coefficients (13 records from papers, CC0 database layout) and their
//! refractive index.
//!
//! Status: planned. Row `BUILT-IN-MATERIALS` writes this module and its test file
//! `tests/materials.rs`, and sets `status: implemented` in `spec/materials.yaml` and
//! `spec/material_table.yaml`. Nothing else is in this file yet.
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
//! Input rules and method (the exact text for the row; design point G4 of `PLAN.md`):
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
//! DATA RULE (ricemathplan file 32): the records are paper coefficients in the layout of the CC0
//! refractiveindex.info database; no manufacturer datasheet (specs shelf), no Palik or CRC table.
//! The values were typed by the seed author from memory and are checked against the CC0 files
//! before the first publish (PLAN.md, section "Data"). A row does not add, remove or change a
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
