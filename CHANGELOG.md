# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64; libm `sqrt`, `powf`, `exp`, `ln`, `hypot`, `sin`,
  `cos`, `atan2`, `fma`), `Complex` (Smith division), `Error` with the input rules.
- `sellmeier`: `sellmeier` (refractiveindex.info formula 1, stable near a resonance), `sellmeier2`
  (formula 2, `fma`), `sellmeier_derivatives` (n, dn/dlambda, d2n/dlambda2); unit tests and the replay
  of every fixture row.
- Stub modules and specs for the other 28 items; fixtures for all 31 functions from an mpmath oracle
  with an independent second route; fixture and spec checks in the gate.
