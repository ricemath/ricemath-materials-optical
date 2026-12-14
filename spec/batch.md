# Scalar batch conversions
Status: implemented. Module: `batch`. Row: MATOPT-SIMD-1-BATCH-API-SCALAR-KERNELS.
Types: f32 and f64. Test: `tests/batch.rs`.

```rust
pub fn photon_energy_ev_batch<T: Float>(lambda_um: &[T], out: &mut [Result<T, Error>]) -> Result<(), BatchError>
pub fn wavelength_um_batch<T: Float>(energy_ev: &[T], out: &mut [Result<T, Error>]) -> Result<(), BatchError>
pub fn absorption_coefficient_batch<T: Float>(k: &[T], lambda: &[T], out: &mut [Result<T, Error>]) -> Result<(), BatchError>
pub const fn batch_kernel() -> &'static str
```

The contracts in `optical.yaml` define each lane's units, rules, arithmetic,
errors and bits. Call the scalar function once per lane in chunks of at most 64.
No allocation, unsafe code, new arithmetic or CPU feature is needed.
`batch_kernel` returns `"scalar"` and cannot fail. Empty slices are valid.
All slices must have the first input's length. Check `lambda` before `out`.
A mismatch returns `BatchError { name, expected, actual }` without writing.
Otherwise write each scalar result or error and return `Ok(())`.
`BatchError` implements Debug, Display, Copy, Eq and core::error::Error.

Routes O and X: replay the existing scalar fixtures through `tests/common/`.
Route P: `fixture_bits_lengths_and_isolated_errors` in `tests/batch.rs`:
Given each fixture, when lengths 0, 1, 63, 64, 65 and 200 run in both types,
then lanes match scalar bits or errors. Given NaN, infinity or an invalid value
in one lane, when run, then other lanes still match their scalar results.
Given shorter or longer slices, when run, then the named length error leaves
output unchanged. Given the kernel query, when called, then it returns scalar.
Citation: `spec/optical.yaml`, read: direct, locator: signatures and validation.
External citations retain read: none. No external source was read.
