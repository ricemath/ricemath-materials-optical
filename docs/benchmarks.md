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

## Plain scalar calls before uncertainty support

Measured on 2026-12-23 with Rust 1.100.1, the release profile, default features,
one thread, and f64 inputs. The library sources are unchanged by this row. Their Git tree is
`1adcdb5966bc64ed59b8966d04d110774e628c5d`.
These are three representative high-use entry points: Sellmeier for dispersion,
absorption for spectra, and photon energy for wavelength conversion. There is no
usage telemetry to rank callers; the choice extends the two conversion functions
used in the batch measurements above with the seed dispersion model.

Run `nice -n 10 cargo bench --offline --locked -j 2 --bench plain_calls`.
Each reported value is the minimum of five runs of 1,000,000 calls; elapsed wall
time divided by the call count gives ns/call. Both arguments and the complete
Result pass through `core::hint::black_box`, including input checks and error
handling. There is no baseline-loop subtraction. Compilation is outside the timed
region. Scheduling noise, compiler version and target can change these timings;
this table is a reference measurement, not a performance assertion.

Test inputs: lambda=1, k=0.02; Sellmeier a=0.2 and terms [[0.3,0.1],[0.2,0.2]].

| Function | ns/call (f64) |
|---|---:|
| `sellmeier` | 24.01 |
| `absorption_coefficient` | 8.28 |
| `photon_energy_ev` | 3.87 |
