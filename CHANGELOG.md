# Changelog

## Unreleased

- Add the Python ctypes package, thread replay tests and a checked example documented in `docs/python.md`.
- Document the 95 C functions in `capi/`, with a C99 example checked against static and shared libraries.
- Add a WebAssembly module (`wasm/`) and a JavaScript wrapper (`wasm/js/`), documented in `docs/wasm.md` with a Node example checked by the gate.

## 0.1.0 (unpublished)

- Implement all 31 public functions for dispersion formulas 1 to 9, Conrady,
  Drude, Lorentz, Drude-Lorentz and Brendel-Bormann models; conversions,
  derived dispersion, tabulated interpolation, YAML reading and material lookup.
- Re-export the public functions, types and 13 material records at the crate root.
- Support f32, f64 and no_std without allocation; libm is the only dependency.
- Check generated fixtures with oracle and property routes; commit the validation
  report and publish measured errors in README and PLAN tables.
- Add the owner release checklist, package inventory and blocking data review.
  Material records and citations still require source checks before publication.
- Retain `publish = false`; no release has been published.
