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

The list includes both **`tests/fixtures/` and `tools/`**. The owner decides whether
to retain them; no inclusion or exclusion setting was changed here.

Fixture file sizes in this checkout (uncompressed bytes):

| File | Bytes |
|---|---:|
| `tests/fixtures/MANIFEST` | 634 |
| `tests/fixtures/exact.tsv` | 29999 |
| `tests/fixtures/values.tsv` | 67470 |
| `tests/fixtures/values_f32.tsv` | 90795 |

Files reported by the command (including Cargo-generated metadata):

- `.cargo/config.toml`
- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/guide/convert-optical-constants-and-compute-dispersion.md`
- `docs/guide/index.md`
- `docs/guide/permittivity-from-brendel-bormann.md`
- `docs/guide/permittivity-from-drude-lorentz.md`
- `docs/guide/read-and-evaluate-refractiveindex-info-yaml.md`
- `docs/guide/refractive-index-from-cauchy-conrady-herzberger.md`
- `docs/guide/refractive-index-from-gas-retro-exotic.md`
- `docs/guide/refractive-index-from-materials-and-tables.md`
- `docs/guide/refractive-index-from-polynomial-and-formula-4.md`
- `docs/guide/refractive-index-from-sellmeier.md`
- `docs/metadata.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-0681b6a7d9d94c87a50536ed429d3828.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/brendel_bormann.yaml`
- `spec/cauchy.yaml`
- `spec/derived.yaml`
- `spec/forms.yaml`
- `spec/formula.yaml`
- `spec/loader.yaml`
- `spec/material_table.yaml`
- `spec/materials.yaml`
- `spec/optical.yaml`
- `spec/oscillator.yaml`
- `spec/polynomial.yaml`
- `spec/sellmeier.yaml`
- `spec/tabulated.yaml`
- `src/brendel_bormann.rs`
- `src/cauchy.rs`
- `src/complex.rs`
- `src/derived.rs`
- `src/error.rs`
- `src/float.rs`
- `src/forms.rs`
- `src/formula.rs`
- `src/lib.rs`
- `src/loader.rs`
- `src/materials.rs`
- `src/optical.rs`
- `src/oscillator.rs`
- `src/polynomial.rs`
- `src/sellmeier.rs`
- `src/tabulated.rs`
- `tests/brendel_bormann.rs`
- `tests/cauchy.rs`
- `tests/common/mod.rs`
- `tests/derived.rs`
- `tests/doc_examples.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/exact.tsv`
- `tests/fixtures/values.tsv`
- `tests/fixtures/values_f32.tsv`
- `tests/fixtures.rs`
- `tests/forms.rs`
- `tests/formula.rs`
- `tests/loader.rs`
- `tests/materials.rs`
- `tests/optical.rs`
- `tests/oscillator.rs`
- `tests/polynomial.rs`
- `tests/replay_guard.rs`
- `tests/sellmeier.rs`
- `tests/tabulated.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`
- `tools/oracle/materials.py`

## crates.io package

The `include` key of `Cargo.toml` limits the package to the crate and its release files.
The gate step `crates.io package: file list and size` checks the list and the size.

Output line of the gate step on this repository:

    crates.io package: 71 files, archive 157092 bytes

Extra paths beyond `src/`, `tests/`, `examples/` and the release files: none (`EXTRA = ()`).
The tests of the crate's functions read only `tests/data/` and `tests/fixtures/`, which are
in `/tests/**`.

Left-out files (owner answer 2026-12-07: the package holds the tests of the crate's
functions, not the tests of the repository). Each is an entry `"!/tests/<file>.rs"`:

- `tests/doc_examples.rs`: reads `docs/` and `spec/` with `include_str!`, so it does not
  build without the documents.
- `tests/lint_standard.rs`: reads `tools/lint/` and runs the lint tools on the repository.
- `tests/sverif.rs`: reads `docs/sverif/`, `docs/validation-report.json` and `PLAN.md`, and
  runs the Go, wasm and Python bindings.

Trusted publishing, owner steps after the first publish by hand:

1. crates.io, crate `ricemath-materials-optical`, Settings, Trusted Publishing: add
   repository `ricemath/ricemath-materials-optical-rust`, workflow `release.yml`,
   environment `crates-io`.
2. GitHub, repository settings, Environments: create `crates-io` with required reviewers.
3. Later versions: set the version in `Cargo.toml`, then push the tag `v<version>`. The
   workflow `.github/workflows/release.yml` publishes nothing for a version that is on
   crates.io.

Proof (step 7, run once, not a gate step). The packed folder was copied to a new temporary
folder outside the repository and tested there:

- `cargo package --allow-dirty --offline`, last line:
  ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.15s``
- `cargo test --offline` in the copy, last line:
  `all doctests ran in 0.60s; merged doctests compilation took 0.54s`
  (every test binary and the doc tests: `test result: ok`, 0 failed).
