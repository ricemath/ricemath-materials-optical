- CI: every platform job of `release-ci.yml` (native, musl, emulated) runs all tests of the C package with `cargo test -p`, so `measured`, `propagate`, `replay` and `uncertain_abi` run on each platform. A test left out must be named in the workflow with its reason (`# capi-test-exception:`). `capi/tests/release_ci_package.rs` fails when a test file is in neither place. `capi/tests/replay.rs` compares the material records by their contents, not by their pointer addresses (the jobs now run it). This run has no network, so the workflow itself was not started here.
# Release notes

- CI: the GitHub check runs with corrected tool versions in the updated shared gate image.

- Docs: pages for Kotlin, PHP, Swift and Visual Basic say that the package is in preparation and name the page to use now. The Languages line links to them, and `tools/gate.sh` runs the `gate.sh` of each folder when it exists.
- C library: the shared library names itself by its file name, not by the folder it was built in, so a program linked with it starts on another computer; it finds the library through its rpath or a standard folder.
- Licence files: `tools/python/stage_licences.sh` copies `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` into `python/` before every `maturin build` in `wheels.yml` and in the gate (it stops when one is missing in the root). `tools/python/check_wheel_licences.py FOLDER` checks the `*.dist-info/licenses/` of each wheel before the upload of each wheel job; `tests/wheel_licences.rs` proves both calls are in the workflow.
- Source package: `tools/python/build_sdist.sh OUT_FOLDER` builds it in the gate and in the `sdist` job of `wheels.yml`. It moves `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` out of `python/` for `maturin sdist` (maturin refuses the copies) and puts them back on exit, also after a failure. `tests/sdist_licences.rs` checks this and that no workflow runs `maturin sdist` directly.
- Licences: `NOTICE` has a last section with the licence texts of the crates that the compiled packages contain (`tools/third_party_notices.py`; `tools/gate.sh` fails when it is old). The wheel carries `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` (`license-files` in `python/pyproject.toml`), the npm package and the C archive carry the same `NOTICE`. `libm` is listed as MIT only, as its `Cargo.toml` says.
- Tests: the `materials32` and `materials64` unit tests in `capi/src/lib.rs` compare record contents with `same_material` instead of `==`, which compares addresses. A compiler may place equal constants at different addresses, so the tests failed on 7 of 12 systems. A new test, `material_contents_compare`, checks the helper: equal contents at two addresses are equal, one changed byte is not.
- Package tests: `tools/gate.sh` and `release-ci.yml` run `cargo test` in the unpacked crate package. Tests of the repository itself (documents, lint, generators, language bindings) are left out of `include` in `Cargo.toml` and still run in the gate: benchmarks_doc, cobol_uncertain, doc_examples, fortran_uncertain, go_optical_uncertainty, guide_uncertainty, java_uncertain, java_uncertain_acceptance, java_uncertain_overloads, lint_standard, matlab_uncertain, plain_api_unchanged, r_uncertain, sverif, uncertainty_docs, validation_report_coverage, bibliography and test_fortran_readme_links.py.
- Ada gate: `ada/gate.sh` puts `$HOME/.local/opt/gnatcheck/gate-bin` first on PATH when it exists, so gnatcheck runs. `ada/gnatcheck.rules` uses the form `+RGoto_Statements` (four rules, complexity limit 20). A non-zero exit of gnatcheck makes the gate red and prints the findings. `Propagate_4` in `ricemath_materials_optical-derived.adb` is split into private helpers (no result changes).
- Rust API (for release 0.2.0; the package version is unchanged): `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` of `uncertain` are now the shared types of `ricemath-core`, so a measured value goes into any ricemath library with no conversion. `uncertain::Fraction` is exported, so `Measured::from_fraction` works. `Measured::new` now returns the shared `num_core::measured::UncertainError`; `From` turns it into the `UncertainError` of this library with `?`, with the same text. `Measured::value` and `Measured::std_dev` take `&self`. The `Float` trait has `MeasuredFloat` as a supertrait. No result changes.
- Docs: `docs/c-api.md` now states that `nk_from_permittivity` has the `_propagate`, `_u` and `_f32_u` calls (inputs `eps.re` and `eps.im`, outputs `n` and `k`) and gives a C example.
- Validation report: add an entry for each function with reference rows (`cauchy_derivatives`, `conrady_derivatives`, `herzberger_derivatives`, `gas_derivatives`, `retro_derivatives`, `exotic_derivatives`, `polynomial_derivatives`, `formula4_derivatives`, `extinction_coefficient`, `wavenumber_per_cm`, `wavelength_from_wavenumber_um`, `frequency_thz`, `wavelength_from_frequency_um`, `tauc_lorentz`, `kk_eps1`). Each page of a function shows its counts; `tests/validation_report_coverage.rs` checks the list.
- Ada tests: `ada/tests/alire.toml` pins AUnit to `^26.0.0` because AUnit 27.0.0 crashes in its text reporter after the tests pass. The manifest is the test manifest only, so no user install needs AUnit.
- Tests: `cargo test` now passes on a computer that has only Rust. A test that starts `cc`, `c++`, `python3`, `cobc`, `gfortran`, `node` or `go` prints `SKIP: <program> is not installed` and returns when the program is missing. With `RICEMATH_REPO_TESTS=1` (the gate sets it) a missing program fails the test. Without those programs the workspace run passes 475 tests and prints 19 SKIP lines.

- Docs: add the guide `docs/guide/numbers-with-an-uncertainty.md` (plain call first, then the uncertain call, warnings, unavailable outputs, correlated inputs), a README section, a table of the uncertain forms in `docs/pages/functions.md` and links from each language page. `tools/check_pages.py` checks the guide.

- Ada: add the `Derived.Conrady` overload that takes `Measured` inputs and returns value, standard deviation, gradient and note. The coverage test in `ada/tests/gate.mjs` lists the functions still to write.
- Python: `wheels.yml` builds a source package (installed and replayed without a built C library) and wheels for free-threaded Python 3.14t; both are `extra-` artifacts and not on PyPI.
- Excel and XLL: add a `_U` function beside each in-scope function (17 functions with one or more outputs, and `REFRACTIVE_INDEX_U`). The arguments are the inputs, then one standard deviation for each input; the result is one row [value, std_dev, note] for each output. The plain functions are unchanged. `NK_FROM_PERMITTIVITY` has no `_U` function because its input is one range.
- COBOL: add `cobol/README.md` (user page), `cobol/test/calls.cob` (the 18 functions that were missing: units, derivatives, Tauc-Lorentz, Kramers-Kronig, text readers and `find`, against the reference data) and `cobol/example/quickstart.cob`; the gate runs all COBOL tests. `replay.cob` looks up C names with `dlsym` and rounds decimals to the nearest double.
- Ada: add `Sellmeier`, `Sellmeier2`, `Sellmeier_Derivatives`, `Drude_Lorentz` and `Tauc_Lorentz` (generic packages `Sellmeier` and `Oscillator`), replayed against the reference data.

- C release: add archives for Windows on ARM64 and for `x86-64-v3` and `x86-64-v4` (Linux and Windows x86-64); each archive is replayed against the baseline results before it is packed.

- COBOL: add the `-U` entries (`cobol/copybooks/ricemathunc.cpy`, `ricemathuncp.cpy`) that call each C
  `_propagate` function with arrays by reference, with `value`, `std_dev`, `gradient`, a note per output and
  `RM-NOTE-TEXT`. Plain calls are unchanged.

- Gate: a new step installs the R package from `r/` into a temporary library and runs its testthat tests; a missing Rscript, R or testthat stops the gate.

- Fortran: add the type `rm_measured` and a measured form of each in-scope function under the same
  generic name. The plain call is unchanged. Results carry `value`, `std_dev`, `note` and `gradient`;
  `rm_note_text`, `rm_note_kind` and `rm_note_input` read a note. An optional `corr` matrix is accepted.

- Python: the 19 functions with C propagation accept caller-owned uncertain numbers (`nominal` and
  `std_dev`) under the same name; `NearLimitWarning` and `UnavailableError` are new.

- R: the 19 functions with C propagation accept S3 numbers that have `nominal()` and `std_dev()`
  methods under the same name; `unavailable()` and the `near_limit` condition are new. Plain calls and
  the package Imports do not change. The Python and R pages have a section "Uncertain values".

- Java: add `Measured`, `UncertainOutput`, `PropagationResult`, `Warning`, `UncertaintyException` and
  `MaterialsOpticalUncertain` with a `...Propagate` method for each C `_propagate` function. Unavailable
  outputs throw with their reason; warnings appear in `warnings()`, `toString()` and one WARNING log.

- Add the NuGet package `RiceMath.MaterialsOptical` with the C library for linux-x64, linux-arm64,
  osx-x64, osx-arm64 and win-x64. A `v*` tag publishes it through the workflow `nuget.yml`.

- Add the off-by-default cargo feature `simd`: AVX2 kernels of the batch functions with a run-time
  processor check. `batch_kernel()` returns `"avx2"`; each lane keeps the scalar bits.
- Add Rust-only `absorption_coefficient_batch`, `photon_energy_ev_batch` and `batch_kernel`.
  Length errors leave outputs unchanged. Each lane retains scalar bits and errors.


This file lists what is new in each release, for users of the library.
Each release has its own version number for each package.

## Unreleased

<!-- parts -->
- CI: the `gate` workflow runs on pushes to `main`, `dev-*` and `release/**` and on tags, not on every task branch push; a new push to a branch cancels its older run, except tags and release branches.

- C#: add `Measured`, an overload of the same name for each in-scope function that takes `Measured` inputs and returns an `UncertainResult` (`Value`, `StdDev`, `Gradient`, `Warnings`, `IsAvailable`), and the lower-level `<Name>Propagate` methods that call the C `_propagate` functions. New error kinds `StdDev` and `Unavailable`. Plain calls are unchanged.

- Go, C, Perl, MATLAB and Octave, and Excel are in this repository. They are in no package registry. Build them from a checkout, as the page of each language shows.
- The C interface has 95 documented functions in `capi/`, with a C99 example.

## Rust 0.1.2 and Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.
- JavaScript and TypeScript (npm) 0.1.2: 2026-12-17
- Go 0.1.2: 2026-12-17
- Perl (CPAN) 0.1.2: 2026-12-17
- C library archives 0.1.2: 2026-12-17

## Python 0.1.1 (2026-12-13)

- First release of the Python package `pyrmathmaterialsoptical` on PyPI.
- The package uses ctypes. It has thread replay tests and a checked example, documented in `docs/python.md`.
- The package version is the same as the Rust crate: 0.1.1.

## JavaScript 0.1.1 (2026-12-10)

- First release of the npm package `@ricemath/materials-optical`.
- It has a WebAssembly module and a JavaScript wrapper, documented in `docs/wasm.md`. A Node example is checked by the gate.

## Rust 0.1.1 (2026-12-08)

- Patch release of the crate `ricemath-materials-optical` on crates.io.
- It has the same version number as the Python package.

## Rust 0.1.0 (2026-12-08)

- First release of the crate `ricemath-materials-optical` on crates.io.
- 31 public functions: `sellmeier`, `sellmeier2`, `sellmeier_derivatives`, `polynomial`, `formula4`, `cauchy`, `conrady`, `herzberger`, `gas`, `retro`, `exotic`, `evaluate`, `drude`, `lorentz`, `drude_lorentz`, `brendel_bormann`, `nk_from_permittivity`, `permittivity_from_nk`, `absorption_coefficient`, `photon_energy_ev`, `wavelength_um`, `group_index`, `group_velocity_dispersion`, `dispersion_parameter`, `abbe_number`, `interpolate_nk`, `parse_formula`, `parse_tabulated`, `material`, `find` and `refractive_index`.
- They cover the dispersion formulas 1 to 9 of refractiveindex.info, the Conrady, Drude, Lorentz, Drude-Lorentz and Brendel-Bormann models, the conversions between optical numbers, the derived dispersion numbers, table interpolation, YAML reading and material lookup.
- 13 built-in material records.
- The functions work with `f32` and `f64`. They work in `no_std` mode without allocation. `libm` is the only dependency.
- The functions, types and material records are all available at the crate root.
- The README lists the measured errors of each function.

## Uncertainty propagation

Rust scalar optical, Conrady, derived, Drude, Tauc-Lorentz and material functions
now have measured-input and full covariance forms. Plain signatures and result
bits are unchanged. Measured inputs, warnings and unavailable fields are in the
`uncertain` module; see the functions page for limits and examples.
