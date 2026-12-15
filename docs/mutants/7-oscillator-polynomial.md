Mutants not caught before this row: 3; killed by this row: 0; listed as equivalent: 3.

| Location | Mutation | Reason |
|---|---|---|
| src/oscillator.rs line 269 (tauc_lorentz) | `>` to `>=` in `energy > eg` | At energy equal to eg the term (energy - eg) is exactly 0, so the first branch gives +0 like the else branch. |
| src/oscillator.rs line 279 (tauc_integral) | `*` to `+` in `T::TWO * T::TWO` | Both operations give exactly 4 for the constant 2. |
| src/polynomial.rs line 306 (formula4_derivatives) | `*` to `+` in `T::TWO * T::TWO` | Both operations give exactly 4 for the constant 2. |
