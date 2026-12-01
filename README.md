# ricemath-materials-optical

Optical dispersion of materials in Rust: the refractive index `n` and the complex permittivity of the
common dispersion models for `f32` and `f64`. The refractiveindex.info formulas 1 to 9 (Sellmeier,
polynomial, formula 4, Cauchy, gases, Herzberger, Lorentz-Lorenz, exotic) and the Conrady formula;
the Drude, Lorentz, Drude-Lorentz and Brendel-Bormann permittivity models; `n + i k` from the
permittivity and back, the absorption coefficient and the photon energy; the group index, the group
velocity dispersion, the dispersion parameter and the Abbe number; linear interpolation of tabulated
`n` and `k`; a reader for refractiveindex.info YAML files; and 13 material records from papers.
`no_std`, no allocation, no unsafe code, results bit-identical on every platform (all float math
through `libm`).

## Status: started, nothing published

The repository is seeded: the float trait, the complex type, the error type, the Sellmeier models
(formulas 1 and 2 and the derivatives), the oracle fixtures of every planned function and the gate.
The SkyBuild factory writes the other functions row by row (`PLAN.md`). Nothing is on crates.io; the
crate has `publish = false`.

The functions are checked against mpmath at 200 bits, a second mpmath route (another form, numerical
derivatives, numerical integrals) and numpy or scipy in float64.

```rust
use ricemath_materials_optical::sellmeier::{sellmeier, sellmeier_derivatives};

// Test numbers: a three-term Sellmeier model of a silica-like glass, lambda in um.
let terms = [[0.696_166_3_f64, 0.068_404_3], [0.407_942_6, 0.116_241_4], [0.897_479_4, 9.896_161]];
let n = sellmeier(0.5876_f64, 0.0, &terms).unwrap();
assert!(n > 1.458 && n < 1.459);

// The group index n - lambda dn/dlambda at 1.55 um.
let [n, dn, _] = sellmeier_derivatives(1.55_f64, 0.0, &terms).unwrap();
let group = n - 1.55 * dn;
assert!(group > 1.46 && group < 1.47);
```

Units: a wavelength is in the unit of the coefficients (micrometres for refractiveindex.info data and
the built-in records). The frequencies of the permittivity models are in any one unit.

## Data

The built-in records are paper coefficients in the layout of the CC0 refractiveindex.info database
(cite M. N. Polyanskiy, Sci. Data 11, 94 (2024), doi:10.1038/s41597-023-02898-2, and the paper of each
record). Manufacturer glass catalogues are not embedded: read such a file at run time with the
`loader` module. See `NOTICE` and `PLAN.md`, section "Data".

## Functions

The release row fills this table (function, domain, method, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
