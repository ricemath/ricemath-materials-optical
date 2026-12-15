Mutants not caught before this row: 3; killed by this row: 0; listed as equivalent: 3.

| Location | Mutation | Reason |
|---|---|---|
| src/oscillator.rs:269 (tauc_lorentz) | `energy > eg` to `energy >= eg` | At energy == eg the numerator `(energy - eg)` is exactly 0, so the `>=` branch gives 0 / (den * e) = 0, the same as the else branch (den and e are positive and finite). |
| src/oscillator.rs:279 (tauc_integral) | `T::TWO * T::TWO` to `T::TWO + T::TWO` | Both expressions are exactly 4 in floating point, so `four` has the same bits. |
| src/polynomial.rs:306 (formula4_derivatives) | `T::TWO * T::TWO` to `T::TWO + T::TWO` | Both expressions are exactly 4 in floating point, so `four` has the same bits. |
