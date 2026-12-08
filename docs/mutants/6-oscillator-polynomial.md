Previously uncaught: 3; killed by this row: 0; equivalent: 3.

| Location | Mutation | Reason for equivalence |
|---|---|---|
| `src/oscillator.rs:269`, `tauc_lorentz` | `energy > eg` to `energy >= eg` | Only `energy == eg` changes the branch, where the new branch also gives positive zero loss for finite positive `strength` and `den * e`, and where a zero or nonfinite value of these makes `finite_permittivity` return `NoValue` in both versions because the real part is nonfinite. |
| `src/oscillator.rs:279`, `tauc_integral` | `T::TWO * T::TWO` to `T::TWO + T::TWO` | Both expressions give the exact value 4 in `f32` and `f64`. |
| `src/polynomial.rs:306`, `formula4_derivatives` | `T::TWO * T::TWO` to `T::TWO + T::TWO` | Both expressions give the exact value 4 in `f32` and `f64`. |

This row adds no test, because no test can tell these mutants from the real code. The tests in
`tests/mutants_4_oscillator_polynomial.rs` already pin the gap boundary of the first entry.
