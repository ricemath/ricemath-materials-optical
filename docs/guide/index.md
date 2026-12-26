# Find an optical-materials function

Choose a Rust function for refractive index n, extinction coefficient k, dielectric permittivity, absorption, photon energy or optical dispersion, with wavelengths in micrometres (um) where specified.
## What you can compute

- [Sellmeier refractive index and derivatives](refractive-index-from-sellmeier.md): Compute n and wavelength derivatives with W. Sellmeier formulas 1 and 2.
- [Cauchy, Conrady and Herzberger refractive index](refractive-index-from-cauchy-conrady-herzberger.md): Evaluate empirical dispersion fits, including formulas 5 and 7.
- [Polynomial and formula 4 refractive index](refractive-index-from-polynomial-and-formula-4.md): Compute n from formulas 3 and 4.
- [Gas, Lorentz-Lorenz and exotic refractive index](refractive-index-from-gas-retro-exotic.md): Evaluate formulas 6, 8 and 9.
- [Drude and Lorentz permittivity](permittivity-from-drude-lorentz.md): Compute dielectric functions with Drude, Lorentz and Rakic Drude-Lorentz models.
- [Brendel-Bormann permittivity](permittivity-from-brendel-bormann.md): Compute dielectric functions with Gaussian resonance broadening.
## Convert, derive and load optical constants

These modules are implemented through public module paths in this checkout. The README's planned-module status paragraph predates their implementation. Only the Sellmeier functions have direct function re-exports at the crate root.

- [Convert optical constants and compute dispersion](convert-optical-constants-and-compute-dispersion.md): Convert permittivity, n and k, absorption and photon energy; compute group index, GVD, dispersion and Abbe number.
- [Read and evaluate refractiveindex.info YAML](read-and-evaluate-refractiveindex-info-yaml.md): Parse formula coefficients or tabulated optical constants and dispatch formulas 1–9 from C1 through C17.
- [Compute refractive index from built-in materials and tables](refractive-index-from-materials-and-tables.md): Find one of the 13 records or interpolate n and k inside a wavelength table.

## Numbers with an uncertainty

- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): Use a measured input with a standard deviation and get the standard deviation of the result. Plain calls do not change.

## Which function do I need?

| Question or synonym | Function and guide |
|---|---|
| Refractive index from resonance coefficients? dn/dlambda or d²n/dlambda²? | `sellmeier`, `sellmeier2`, `sellmeier_derivatives`: [Sellmeier](refractive-index-from-sellmeier.md) |
| Inverse-power fit, Cauchy equation, Conrady or Herzberger dispersion? | `cauchy`, `conrady`, `herzberger`: [empirical models](refractive-index-from-cauchy-conrady-herzberger.md) |
| Polynomial n² or general formula 4? | `polynomial`, `formula4`: [formulas 3 and 4](refractive-index-from-polynomial-and-formula-4.md) |
| Gas refractivity, Lorentz-Lorenz, retro or exotic formula? | `gas`, `retro`, `exotic`: [formulas 6, 8 and 9](refractive-index-from-gas-retro-exotic.md) |
| Free electrons, damped oscillators, dielectric function? | `drude`, `lorentz`, `drude_lorentz`: [Drude and Lorentz](permittivity-from-drude-lorentz.md) |
| Gaussian broadening, Brendel and Bormann? | `brendel_bormann`: [Brendel-Bormann](permittivity-from-brendel-bormann.md) |
| Epsilon to complex index? Extinction coefficient to absorption? eV to um? | `nk_from_permittivity`, `permittivity_from_nk`, `absorption_coefficient`, `photon_energy_ev`, `wavelength_um`: [conversions](convert-optical-constants-and-compute-dispersion.md) |
| Group index, beta2, GVD, chromatic dispersion D or Abbe V-number? | `group_index`, `group_velocity_dispersion`, `dispersion_parameter`, `abbe_number`: [derived quantities](convert-optical-constants-and-compute-dispersion.md) |
| Optical constants between table nodes? | `interpolate_nk`: [linear interpolation](refractive-index-from-materials-and-tables.md) |
| Load YAML, tabulated n/nk or formula coefficients? | `parse_formula`, `parse_tabulated`: [YAML reader](read-and-evaluate-refractiveindex-info-yaml.md) |
| Formula number and C1, C2, … coefficients? | `evaluate`: [formula dispatch](read-and-evaluate-refractiveindex-info-yaml.md) |
| A measured input with a standard deviation? How far off is the result? | `std_dev`, `_u` forms: [numbers with an uncertainty](numbers-with-an-uncertainty.md) |
| Fused silica, sapphire axes, Ciddor air or a named record? | `find`, `material`, `refractive_index`, `MATERIALS`: [built-in materials](refractive-index-from-materials-and-tables.md) |

Return to the [README](../../README.md#what-you-can-compute) for installation, float types and validation limits.
