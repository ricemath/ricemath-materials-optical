# Number forms: unavailable generated signatures

The twelve module lists contain complete examples and reasons. Existing generic functions
accept both `f64` and `f32`; the lists call that support `native`. Existing measured forms
remain available, and missing measured forms are marked `uncertain: to do`.

The generator counts spaces as opening delimiters while locating the end of a signature.
It therefore consumes function bodies and following documentation, and emits malformed Rust.
A focused compilation failed at `src/generated/brendel_bormann.rs` with mismatched delimiters.
Following the task's explicit fallback, the generator was left unchanged and the affected
ratio forms were disabled in the lists. No generated forms remain for these modules, so
there are no additional root exports. No plain function or fixture was changed.

These functions had malformed ratio output and were disabled:

| Module | Functions |
| --- | --- |
| `brendel_bormann` | `brendel_bormann` |
| `cauchy` | `cauchy`, `conrady`, `herzberger`, `cauchy_derivatives`, `conrady_derivatives`, `herzberger_derivatives` |
| `derived` | `group_index`, `group_velocity_dispersion`, `dispersion_parameter`, `abbe_number` |
| `forms` | `gas`, `retro`, `exotic`, `gas_derivatives`, `retro_derivatives`, `exotic_derivatives` |
| `formula` | `evaluate` |
| `optical` | `permittivity_from_nk`, `absorption_coefficient`, `extinction_coefficient` |
| `oscillator` | `drude`, `lorentz`, `drude_lorentz`, `tauc_lorentz` |
| `polynomial` | `polynomial`, `formula4`, `polynomial_derivatives`, `formula4_derivatives` |
| `sellmeier` | `sellmeier`, `sellmeier2`, `sellmeier_derivatives` |
| `tabulated` | `interpolate_nk`, `kk_eps1` |

The generator also cannot recognize the complete real parameter signature for
`nk_from_permittivity`, `photon_energy_ev`, `wavelength_um`, `wavenumber_per_cm`,
`wavelength_from_wavenumber_um`, `frequency_thz`, `wavelength_from_frequency_um`, and
`refractive_index`. Their ratio and integer forms retain an explicit reason.
`material`, `find`, `parse_formula`, and `parse_tabulated` take text, an index, or a caller
buffer rather than real input numbers, and their lists explain that distinction.

The exact formula column is empty while ratio generation is disabled: the current generator
unconditionally re-enables an exact ratio form when that column is nonempty. This does not
claim that every plain function uses transcendental operations. For example, `group_index`
and `abbe_number` have rational expressions, but cannot be generated with this parser.

`tests/number_forms.rs` checks list coverage and runs every example in each native precision.
The bibliography regression checks that generated forms inherit plain-function citations,
while handwritten functions with the same suffix still require their own citation entries.
