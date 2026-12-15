Part 1 chose `absorption_coefficient` for fixed products and division over spectra, and `photon_energy_ev` for fixed division over wavelength grids. These cover two-input and one-input slices. `Complex` helpers are value operations rather than spectrum models. The feature `simd` is off by default. Without it, `batch_kernel()` returns `scalar`.

## Measured results

Each value is the best of five runs, in nanoseconds for one element (`f64`). Smaller is faster.

- Processor family: x86-64 with AVX2. The kernel name that the program printed is `avx2`.
- Compiler: rustc 1.100.0, release profile, one thread.
- The ARM64 (NEON) kernel is not measured here.

| Function | Elements | Scalar loop (ns/element) | Batch, scalar kernel (ns/element) | Batch, SIMD kernel (ns/element) |
|---|---|---|---|---|
| `absorption_coefficient_batch` | 64 | 4.46 | 5.10 | 2.84 |
| `photon_energy_ev_batch` | 64 | 2.19 | 2.98 | 2.45 |
| `absorption_coefficient_batch` | 1000 | 4.11 | 4.62 | 2.76 |
| `photon_energy_ev_batch` | 1000 | 2.01 | 2.91 | 2.27 |
| `absorption_coefficient_batch` | 100000 | 4.40 | 6.38 | 2.94 |
| `photon_energy_ev_batch` | 100000 | 2.32 | 4.43 | 2.23 |

Reading the table:

- `absorption_coefficient_batch` is about 1.5 times faster with the SIMD kernel than the scalar loop.
- `photon_energy_ev_batch` gains little. It is about the same speed as the scalar loop. The gain is smaller than expected. The scalar loop is already fast, and the batch call adds the cost of the lane checks and the result type.
- The batch with the scalar kernel is slower than the plain scalar loop. Use the SIMD kernel, or call the scalar function in a loop.
- Results have the same bits with each kernel.

To repeat the measurement, run this command:

```sh
cargo bench --offline --features simd --bench batch
```

## Functions left out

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
