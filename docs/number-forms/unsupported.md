# Number forms and generator limits

The twelve assigned module lists contain complete examples and reasons for unavailable
forms. Existing generic functions accept `f64` and `f32`; the lists call that support
`native`. Existing measured forms remain available, and missing measured forms are
marked `uncertain: to do`.

The generator's authorized delimiter and callback-signature corrections allow the
ratio wrappers to compile. Rounded forms convert each scalar ratio once to `f64`;
arrays and structured inputs retain the types of the plain function. Exact forms
return `Fraction` for `abbe_number`, `wavenumber_per_cm`,
`wavelength_from_wavenumber_um`, `frequency_thz`, and `wavelength_from_frequency_um`.
Their expressions come from the respective plain functions in `src/derived.rs` and
`src/optical.rs`; the speed and length-unit conversion factors are exact.

`group_index` remains disabled: its exact expression uses the parameter `lambda`,
which is a Python keyword and cannot be parsed by the generator's formula parser.
`nk_from_permittivity` takes a complex input; the generator supports scalar real
ratio inputs. `material` and `find` take an index or text. `parse_formula` and
`parse_tabulated` parse text into the chosen native float type rather than taking
real-valued input arguments. Their lists document these limits.

Generated tests compare ratio examples with plain calls and check unrepresentable
integer inputs. `tests/number_forms.rs` checks list coverage in the repository and
runs every example in each native precision. Cargo packages omit the repository's
TSV lists; only the list-reading assertion is skipped when Cargo's original
manifest identifies an unpacked package and the list directory is absent. The
executable examples and generated ratio tests still run in the package.

Documentation and bibliography checks exclude `src/generated/` because these forms
inherit their plain functions' documentation and citations. Regression tests keep
handwritten functions with the same suffix subject to the original checks.
