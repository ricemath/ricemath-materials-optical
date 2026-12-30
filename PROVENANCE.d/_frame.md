# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| refractiveindex.info database, shelves `main`, `organic`, `other` (github.com/polyanskiy/refractiveindex.info-database) and `database/doc` | - | CC0 1.0 | yes (not on disk at the seed; nothing downloaded) | the formula numbers 1 to 9, the YAML layout read by `loader`, the layout of the 13 records; cite Polyanskiy, Sci. Data 11, 94 (2024), doi:10.1038/s41597-023-02898-2 |
| refractiveindex.info shelf `specs` (manufacturer datasheets) | - | CC0 by the database author; maker terms not checked | no | NOT embedded; users read such files with `loader` (ricemathplan file 32) |
| Papers of the 13 records: Malitson 1963, 1964, 1965; Malitson and Dodge 1972; Dodge 1984; Connolly et al. 1979; Salzberg and Villa 1957; Peter 1923; Zelmon et al. 1998; Ciddor 1996; Peck and Reeder 1972 | - | article copyright; the coefficients are facts | yes (not read at the seed: `read: none`) | the coefficients and ranges of `materials`, typed from memory by the seed author; check before publish |
| Rakic, Djurisic, Elazar and Majewski, Appl. Opt. 37, 5271 (1998); Brendel and Bormann, J. Appl. Phys. 71, 1 (1992) | - | article copyright | yes (not read: `read: none`) | the Drude-Lorentz and Brendel-Bormann forms as recalled; no parameter table is embedded |
| Weideman, SIAM J. Numer. Anal. 31, 1497 (1994) | - | article copyright | yes (not read) | a possible method of the Faddeeva function for the Brendel-Bormann row |
| Palik, Handbook of Optical Constants of Solids; CRC Handbook; NIST SRD | - | book copyright; SRD terms | no | NOT used (file 32, table B) |
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (route O at 200 bits, route S at 100 digits, `mpmath.diff`, `mpmath.quad`) and the float mirror (each operation rounded to 53 or 24 bits), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | route X: float64 and complex128 of the plain forms; `numpy.interp`; the f32 rounding of the arguments |
| scipy | 1.18.1 | BSD-3-Clause | documentation | route X: `scipy.special.wofz` (Brendel-Bormann), `scipy.constants` (h, c, e) |
| Python standard library | 3.14.4 | PSF | documentation | `fractions.Fraction` for the exact constants; the generator and the gate checks |
<!-- parts -->

Values: mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 (Python 3.14.4, the oracle environment of the owner,
`ricemath-oracles`). The generator calls these packages for values. Their source code was not read.

The Rust code is written new from the mathematics: the formulas, the stable forms of design point G6,
Smith's complex division and the line grammar of the reader. No upstream code is ported.

Statement: the authors did not read, translate or run the source or tests of any optics library while
writing this repository. Nothing was downloaded. The material coefficients were typed from memory and
carry the check item of `PLAN.md`, section "Data".

## Citations of the specifications

The README of the crate gives the sources in plain words. This table gives the detail.
The column Read tells if a person read the source text. `none` means that nobody read it.
Each specification file in `spec/` records `read: none` and `locator: missing` for its citations.

| Source | Specification file | Read |
|---|---|---|
| Refractiveindex.info database documentation, formulas 1 to 9 (CC0 1.0), and the dispersion formula of W. Sellmeier | `spec/sellmeier.yaml` | none |
| Cauchy, Conrady and Herzberger textbook forms | `spec/cauchy.yaml` | none |
| The Drude-Lorentz form of Rakic, Djurisic, Elazar and Majewski | `spec/oscillator.yaml` | none |
| The Gaussian-broadened model of Brendel and Bormann | `spec/brendel_bormann.yaml` | none |
| Weideman (a possible method for the Faddeeva function) | `spec/brendel_bormann.yaml` | none |
| Database citation of M. N. Polyanskiy and the papers of the 13 built-in records (Malitson; Malitson and Dodge; Dodge; Connolly et al.; Salzberg and Villa; Peter; Zelmon et al.; Ciddor; Peck and Reeder) | `NOTICE`, `spec/material_table.yaml` | none |
| SI defining constants for the conversions | `spec/optical.yaml` | none |
| mpmath, NumPy and SciPy (the oracle packages) | this file | documentation only |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
