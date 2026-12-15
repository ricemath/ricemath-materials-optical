# Batch candidate selection

This change adds scalar batch kernels. It makes no speed claim.
Choose `absorption_coefficient`: fixed products and division over measured spectra.
Choose `photon_energy_ev`: fixed division over wavelength grids.
These two functions cover two-input and one-input slices with simple scalar results.
Keep the other candidates out of this first API to keep its contract small.

| Candidates left out | Reason |
|---|---|
| `wavelength_um`, `wavenumber_per_cm`, `wavelength_from_wavenumber_um`, `frequency_thz`, `wavelength_from_frequency_um` | Qualify as fixed divisions, but duplicate the chosen energy kernel shape. |
| `extinction_coefficient` | Qualifies, but duplicates the chosen absorption kernel shape. |
| `permittivity_from_nk` | Qualifies; a complex output adds a second output layout. |
| `nk_from_permittivity` | Uses hypot and a sign branch; leave it until complex output kernels are needed. |
| `group_velocity_dispersion`, `dispersion_parameter`, `abbe_number` | Qualify; deferred to keep the first API to two spectrum conversions. |
| `group_index` | Its scalar definition requires fused multiply-add; it cannot meet a no-FMA kernel rule. |
| `sellmeier`, `sellmeier2`, `sellmeier_derivatives` | Term loops, zero-term branches, and scalar fused operations need more kernel work. |
| `herzberger`, `herzberger_derivatives`, `retro`, `retro_derivatives`, `exotic`, `exotic_derivatives` | Arithmetic candidates, but fixed model coefficients and derivative outputs need additional API shapes. |
| `gas`, `gas_derivatives` | Term loops and scalar fused operations need more kernel work. |
| `cauchy`, `cauchy_derivatives`, `conrady`, `conrady_derivatives` | Power evaluations dominate. |
| `polynomial`, `polynomial_derivatives`, `formula4`, `formula4_derivatives` | General power evaluations dominate. |
| `drude`, `lorentz`, `drude_lorentz` | Arithmetic candidates, but complex division branches and oscillator slices add kernel and API shapes. |
| `brendel_bormann` | Iterative special-function evaluation dominates. |
| `tauc_lorentz` | Logarithm and arctangent evaluations dominate. |
| `interpolate_nk` | Table search and early stopping. |
| `kk_eps1` | Table integration and logarithm evaluations. |
| `parse_formula`, `parse_tabulated` | Text parsing, rather than arithmetic lanes. |
| `material`, `find` | Lookup or name search, rather than arithmetic lanes. |
| `refractive_index`, `evaluate` | Dispatch to models with different control flow and power evaluations. |

`Complex` constructors and arithmetic helpers are value operations rather than spectrum models.
The batch selector reports `scalar`. No CPU-specific kernel or feature is added here.
