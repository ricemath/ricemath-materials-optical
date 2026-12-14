# Scalar batch conversions

Status: implemented. Module: `batch`. Row: MATOPT-SIMD-1-BATCH-API-SCALAR-KERNELS.
Types: f32 and f64. Test: `tests/batch.rs`.

```rust
pub fn photon_energy_ev_batch<T: Float>(lambda_um: &[T], out: &mut [Result<T, Error>]) -> Result<(), BatchError>
pub fn wavelength_um_batch<T: Float>(energy_ev: &[T], out: &mut [Result<T, Error>]) -> Result<(), BatchError>
pub fn absorption_coefficient_batch<T: Float>(k: &[T], lambda: &[T], out: &mut [Result<T, Error>]) -> Result<(), BatchError>
pub const fn batch_kernel() -> &'static str
```

The scalar contracts in `optical.yaml` define each lane, including units, input
rules, operation order, errors and result bits. The batch calls the scalar
function once per lane. It adds no arithmetic and does not fuse operations.
Chunks have at most 64 lanes. No scratch array, heap allocation or unsafe code
is needed. This implementation has no CPU feature requirement.

`photon_energy_ev_batch` computes `hc / (e lambda_um)` in eV.
`wavelength_um_batch` computes `hc / (e energy_ev)` in um.
`absorption_coefficient_batch` computes `4 pi k / lambda` per unit of wavelength.
`batch_kernel` always returns `"scalar"` and cannot fail.

All slices must have the length of the first input. Zero length is valid.
For absorption, check `lambda` first, then `out`. For the unary functions,
check `out`. On mismatch, return `BatchError { name, expected, actual }`, where
`expected` is the first input length. Write no output on this path.
On success write every output slot, including scalar errors. A lane error does
not stop other lanes. Return `Ok(())` even when some or all lanes fail.
`BatchError` implements Debug, Display, Copy, Eq and core::error::Error.

Validation uses the existing scalar fixtures without adding data:

- Route O: replay the selected scalar fixture keys through the batch functions
  with `tests/common/`. The scalar fixture bounds apply to each lane.
- Route X: the same replay checks the independent X column.
- Route P: compare each lane with scalar bits or the exact scalar error in
  both types. Check lengths 0, 1, 63, 64, 65 and 200, single bad lanes, and
  shorter and longer output and secondary input slices. Length faults leave
  output unchanged. Check that `batch_kernel` returns `scalar`.

Given each scalar fixture, when each batch size runs, then all lanes have the
scalar bits or errors (`fixture_bits_lengths_and_isolated_errors`).
Given each length mismatch, when a batch runs, then it returns the named length
fault and leaves output unchanged (the same test).

Citations: existing scalar contracts `spec/optical.yaml`, read: direct,
locator: signatures, formula, range_note and validation. No new external source
was read. External citations keep the scalar specification's read: none.
