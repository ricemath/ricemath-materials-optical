# Scalar batch conversions
Status: implemented. Module: `batch`. Row: MATOPT-SIMD-1-BATCH-API-SCALAR-KERNELS.
Types: f32 and f64. Test: `tests/batch.rs`.
```rust
pub fn photon_energy_ev_batch<T: Float>(lambda_um: &[T], out: &mut [Result<T, Error>]) -> Result<(), BatchError>
pub fn wavelength_um_batch<T: Float>(energy_ev: &[T], out: &mut [Result<T, Error>]) -> Result<(), BatchError>
pub fn absorption_coefficient_batch<T: Float>(k: &[T], lambda: &[T], out: &mut [Result<T, Error>]) -> Result<(), BatchError>
pub const fn batch_kernel() -> &'static str
```

`optical.yaml` defines each lane's units, rules, arithmetic, errors and bits.
Call the scalar once per lane, in chunks of at most 64, without allocation or unsafe code.
`batch_kernel` returns `"scalar"`. Empty slices are valid.
Check lengths before writing: `lambda`, then `out`, against the first input.
A mismatch returns `BatchError { name, expected, actual }` without writing.
Otherwise write every scalar result or error and return `Ok(())`.
Routes O and X replay existing scalar fixtures through `tests/common/`.
Route P: `tests/batch.rs::fixture_bits_lengths_and_isolated_errors` proves:
Given each fixture, when lengths 0, 1, 63, 64, 65 and 200 run in both types, then each lane matches scalar bits or errors.
Given NaN, infinity or an invalid value in one lane, when run, then later lanes still match the scalar.
Given shorter or longer slices, when run, then the named length fault leaves output unchanged.
Given the kernel query, when called, then it returns scalar.
Citation: `spec/optical.yaml`, read: direct, locator: signatures and validation; external citations retain read: none.
