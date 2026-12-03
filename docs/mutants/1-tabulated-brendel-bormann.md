Mutants not caught before this row: 26; killed by this row: 25; listed as equivalent: 1.

| Location | Mutation | Why it is equal |
|---|---|---|
| src/polynomial.rs line 306 (formula4_derivatives), col 27 | `*` to `+` in `T::TWO * T::TWO` | The constant `four` is 2 + 2 = 2 * 2 = 4 exactly in every float type, so the value does not change. |
