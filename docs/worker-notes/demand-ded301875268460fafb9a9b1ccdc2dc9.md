I will inspect the merged batch API and its tests against the work packet.
I will preserve fixtures and scalar arithmetic, and fix only the batch API and gate inventories it requires.
I will run focused Rust tests first, then the declared project gate.
I will record failures and the remaining work here as I proceed.
The inherited batch contract passes in 0.04 s; the gate has passed fixture/spec/page checks. Added mixed-lane ordering and checker mapping regressions before refining the mapping.
The new checker regression exposed missing supplemental test-data copies in its sandbox; I added them and placed the checker test with repository-only document tests so packaged batch tests stay self-contained. Mixed lanes now run for f32 and f64.
Focused batch and document tests now pass (30 tests); clippy and the spec/lint checkers pass. Restarting the full gate after the sandbox-copy correction.
Commit rationale for the launcher (git writes are prohibited in this checkout):
Choose `absorption_coefficient` for fixed products and division over spectra, and `photon_energy_ev` for fixed division over wavelength grids. These cover two-input and one-input slices. No speed claim is made. `Complex` helpers are value operations rather than spectrum models. The selector reports `scalar`; no CPU-specific kernel or feature is added.

| Candidates left out | Reason |
|---|---|
| `wavelength_um`, `wavenumber_per_cm`, `wavelength_from_wavenumber_um`, `frequency_thz`, `wavelength_from_frequency_um`, `extinction_coefficient` | Qualify, but duplicate the chosen division or absorption kernel shapes. |
| `group_index` | Its scalar definition requires fused multiply-add; it cannot meet a no-FMA kernel rule. |
| `sellmeier`, `sellmeier2`, `sellmeier_derivatives`, `gas`, `gas_derivatives` | Term loops, zero-term branches, and scalar fused operations need more kernel work. |
| `group_velocity_dispersion`, `dispersion_parameter`, `abbe_number`, `herzberger`, `herzberger_derivatives`, `retro`, `retro_derivatives`, `exotic`, `exotic_derivatives` | Arithmetic candidates deferred to keep this API small; fitted coefficients and derivatives need more API shapes. |
| `refractive_index`, `evaluate`, `cauchy`, `cauchy_derivatives`, `conrady`, `conrady_derivatives`, `polynomial`, `polynomial_derivatives`, `formula4`, `formula4_derivatives` | Power evaluations dominate; dispatch also varies the model control flow. |
| `permittivity_from_nk`, `nk_from_permittivity`, `drude`, `lorentz`, `drude_lorentz` | Complex output adds another layout. The inverse uses hypot and a sign branch; oscillators add division branches and slice inputs. |
| `brendel_bormann`, `kk_eps1`, `tauc_lorentz` | Special functions dominate: iterative evaluation, logarithmic table integration, and logarithms with arctangents, respectively. |
| `interpolate_nk`, `parse_formula`, `parse_tabulated`, `material`, `find` | Parsing, lookup or search, with early stopping for interpolation, rather than arithmetic lanes. |

The restarted gate has passed formatting, clippy, fixture hashes, specs, user pages and language lint checks; waiting for the full language test matrix.
Full gate: Rust workspace tests, no_std host tests, rustdoc, report comparison and microcontroller build passed; Go and remaining binding checks are next. No production fixture changed.
The gate stopped at Go staticcheck: the shared cache is read-only and reports stale paths from an older checkout. Retrying with fresh workspace-local XDG, Go build and golangci-lint caches; no gate check is changed.
- 2026-12-15T08:41:16Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, ada/src/ricemath_materials_optical-brendel_bormann.adb, ada/src/ricemath_materials_optical-brendel_bormann.ads, ada/src/ricemath_materials_optical-cauchy.adb, ada/src/ricemath_materials_optical-cauchy.ads, ada/src/ricemath_materials_optical-checks.ads, ada/src/ricemath_materials_optical-derived.adb, ada/src/ricemath_materials_optical-derived.ads, ada/tests/brendel_bormann_tests.adb, ada/tests/brendel_bormann_tests.ads, ada/tests/fixture_reader.adb.
Workspace-cache gate rerun has passed all Rust and documentation checks again and reached Go static analysis; waiting for fresh cache initialization and the remaining language checks.
Fresh workspace caches resolved Go staticcheck and golangci-lint failures. The gate is now running Go race tests and benchmarks, then binding checks.
Go lint, race tests, benchmarks and cross builds pass. The launcher git shim truncates binary git archive output (12,288 bytes versus 481,280 from /usr/bin/git), breaking tar. Retrying the unchanged gate with a shell function that uses system git only for read-only archive commands.
The gate is running again with workspace caches and a binary-safe read-only archive command. No source changes have been needed since the passing focused tests.
The latest gate rerun continues through the full language matrix; retaining all assertions and unchanged fixture files while the standalone and binding checks complete.
The binary-safe archive resolved the standalone Go check. Ada build, format and lint checks pass; its SPARK proof checks are running before the C, WebAssembly and remaining bindings.
Ada proofs and AUnit tests, C header/export/smoke/example checks, WebAssembly replay and independent binding verification passed. Python binding builds and the remaining language checks are running.
Python package/wheel replay and Perl lint, tests and standalone package checks passed. MATLAB and Excel gate stages remain; no new code failure has appeared.
The gate reached its final XLL harness after all other checks passed, then Wine failed to create a server socket under read-only /run/user/1000. Moving XDG_RUNTIME_DIR to a private writable target directory for the retry; no gate or source change.
The XLL harness still cannot start: installed Wine ignores XDG_RUNTIME_DIR and TMPDIR for its /run/user/1000/wine server directory. Checking for a supported Wine override; all prior gate stages passed.
Final: batch API, explicit fixture mapping and Rust regression coverage are complete. All gate stages through XLL build/lint pass with workspace caches and binary-safe git archive. The final Wine harness cannot start because Wine requires a writable /run/user/1000/wine directory; no supported environment override was found. Factory must run excel-xll/tests/harness.c under Wine. GATE GREEN was not reached here. No fixtures, dependencies or protected policies changed.
