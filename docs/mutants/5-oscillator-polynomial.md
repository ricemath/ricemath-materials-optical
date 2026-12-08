Previously uncaught: 3; killed by this row: 0; equivalent: 3.

| Location | Mutation | Reason for equivalence |
|---|---|---|
| `src/oscillator.rs:269`, `tauc_lorentz` | `energy > eg` to `energy >= eg` | Only `energy == eg` changes the branch, where `(energy - eg) / e0` is positive zero and the loss is positive zero for finite positive `strength` and `den * e`; when `den` or `strength` is zero or nonfinite the real part is already nonfinite and `finite_permittivity` returns `NoValue` in both versions. |
| `src/oscillator.rs:279`, `tauc_integral` | `T::TWO * T::TWO` to `T::TWO + T::TWO` | Both expressions give the exact value 4 in every floating-point type. |
| `src/polynomial.rs:306`, `formula4_derivatives` | `T::TWO * T::TWO` to `T::TWO + T::TWO` | Both expressions give the exact value 4 in every floating-point type. |

These are the same three mutants that `docs/mutants/4-oscillator-polynomial.md` lists. The tests in
`tests/mutants_5_oscillator_polynomial.rs` pin the gap boundary from both sides: the first value
above `eg` gives a positive loss and the last value below `eg` gives a positive-zero loss.
