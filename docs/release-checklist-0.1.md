# Owner release checklist: 0.1.0

1. **DATA CHECK — blocks the first publish.** For each record of `src/materials.rs`,
   compare every coefficient, the wavelength range and the reference against both
   the CC0 refractiveindex.info file and the paper named in the record's `references`.
   See [PLAN: Data](../PLAN.md#data-hard-limits-of-ricemathplan-file-32).
   Also compare formulas **3, 4, 6, 7, 8 and 9** against the database documentation
   (`database/doc`). Resolve discrepancies before checking a row or publishing.
   File paths below are candidate locations under `database/data/`, to be confirmed
   by the owner against the database revision used; no database file or paper was
   downloaded or read for this checklist. Empty `checked` cells mean unverified.
   Record the reviewed database revision, evidence and citation locators during review.

| Record | Formula | CC0 file to compare (also compare the record's paper) | checked |
|---|---|---|---|
| `fused_silica` | 1 | `main/SiO2/nk/Malitson.yml` |  |
| `sapphire_ordinary` | 1 | `main/Al2O3/nk/Malitson-o.yml` |  |
| `sapphire_extraordinary` | 1 | `main/Al2O3/nk/Malitson-e.yml` |  |
| `calcium_fluoride` | 1 | `main/CaF2/nk/Malitson.yml` |  |
| `barium_fluoride` | 1 | `main/BaF2/nk/Malitson.yml` |  |
| `magnesium_fluoride_ordinary` | 1 | `main/MgF2/nk/Dodge-o.yml` |  |
| `magnesium_fluoride_extraordinary` | 1 | `main/MgF2/nk/Dodge-e.yml` |  |
| `zinc_selenide` | 1 | `main/ZnSe/nk/Connolly.yml` |  |
| `silicon` | 1 | `main/Si/nk/Salzberg.yml` |  |
| `diamond` | 1 | `main/C/nk/Peter.yml` |  |
| `yttrium_aluminium_garnet` | 2 | `main/Y3Al5O12/nk/Zelmon.yml` |  |
| `air_ciddor` | 6 | `other/mixed gases/air/nk/Ciddor.yml` |  |
| `air_peck_reeder` | 6 | `other/mixed gases/air/nk/Peck.yml` |  |

2. Confirm the crate name `ricemath-materials-optical`, version `0.1.0`, licences,
   NOTICE, citations and the scope in PLAN. Resolve the remaining open points below.
   Decide whether to ship the fixture files and tools shown in the inventory.
3. Remove `publish = false` from `Cargo.toml` only after the blocking review passes.
4. Run `nice -n 10 tools/gate.sh`; require exit 0 and final line `GATE GREEN`.
5. From the reviewed clean tree, run `cargo package --offline --locked --list`.
   Inspect the final package inventory again if the owner changes package inclusion.
6. Run `cargo publish --dry-run` and inspect the packaged crate and verification result.
7. Run `cargo publish` for the first publication, after all checks above pass.
8. Tag the published source revision `v0.1.0`.

These are owner steps. This task keeps the publish guard and runs no publish command
(including dry-run), creates no tag and downloads nothing.

## Open points for owner review

From PLAN's “Not measured or not done in the seed”:

- Citations still have `read: none` and `locator: missing`. Read the approved sources
  and supply truthful locators; the 13 records still require the blocking comparison.
- Formulas 3, 4, 6, 7, 8 and 9 still require the database documentation comparison above.
- libm `pow`, `exp` and `hypot` are not correctly rounded; the mirror uses correctly
  rounded functions. The fixture factors cover the tested cases, not all inputs.
- MSRV 1.85 is declared and checked by clippy, but a 1.85 toolchain build is unverified.
- No CI workflow is supplied. Speed and the full platform matrix remain unmeasured.

The seed's missing-implementation/tolerance item is resolved by the implemented
functions, fixture replay tests and committed validation report. Its provenance
checks remain open; passing numerical tests does not verify material source data.

## Package inventory

Captured with `cargo package --offline --locked --list --allow-dirty` while the
publish guard remains in place. This lists files only; it does not publish a crate.

<!-- package-inventory -->
