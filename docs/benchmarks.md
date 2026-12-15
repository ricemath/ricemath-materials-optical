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
