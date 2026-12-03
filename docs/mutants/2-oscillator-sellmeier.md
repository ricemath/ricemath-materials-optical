Previously uncaught: 3; killed by this row: 1; equivalent: 2.

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `src/oscillator.rs:269`, `tauc_lorentz` | `energy > eg` to `energy >= eg` | Only equal energies take a different branch, where the two exact zero differences give positive zero absorption whenever the real part is finite; degenerate normalized inputs already return `NoValue` from the real part. |
| `src/oscillator.rs:279`, `tauc_integral` | `T::TWO * T::TWO` to `T::TWO + T::TWO` | `Float` is sealed to `f32` and `f64`, and both operations on their exact constant 2 give exactly 4. |

The threshold comparison uses validated finite inputs, with positive energy,
resonance and width and nonnegative strength and gap. At equal energy and gap,
both subtractions in the absorption numerator yield positive zero. A zero
strength returns before the comparison. For a successful real part, the reduced
energy and quartic denominator are positive, and the strength is finite.
Their product cannot round to zero: for reduced energy below one half the
factored detuning keeps the denominator away from zero; at or above one half
multiplying a positive representable denominator cannot round to zero except
at the smallest subnormal times exactly one half, where the detuning is again
nonzero. Overflow of that product still gives zero absorption. Thus changing
the comparison preserves the result bits, including the sign of zero, and
preserves errors because the real part is checked first.

`tests/mutants_2_oscillator_sellmeier.rs` checks the exact threshold bits in both
precisions and kills the Sellmeier mutation through both public formula-1 APIs,
with nonzero and zero term strengths. At an exact pole the original `factors`
returns the resonance error immediately; the mutant instead divides by zero
and eventually returns a different error reason. Checking only the error kind
misses this difference.
