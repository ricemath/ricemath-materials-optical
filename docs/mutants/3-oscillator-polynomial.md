Previously uncaught: 4; killed by this row: 1; equivalent: 3.

| Location | Mutation | Reason for equivalence |
|---|---|---|
| `src/oscillator.rs:269`, `tauc_lorentz` | `energy > eg` to `energy >= eg` | Only equality changes the branch, where the squared energy difference gives positive zero loss for a finite evaluation; degenerate normalization or a nonfinite integral is already rejected by `finite_permittivity` in both versions. |
| `src/oscillator.rs:279`, `tauc_integral` | `T::TWO * T::TWO` to `T::TWO + T::TWO` | Both expressions produce exactly four in each supported float type (`f32` and `f64`). |
| `src/polynomial.rs:306`, `formula4_derivatives` | `T::TWO * T::TWO` to `T::TWO + T::TWO` | Both expressions produce exactly four in each supported float type (`f32` and `f64`). |

The regression `interior_node_after_large_drop_returns_stored_bits` in
`tests/mutants_3_oscillator_polynomial.rs` targets `src/tabulated.rs:110`,
`interpolate_nk`, changing `lambda < upper` to `lambda <= upper`.
Given an interior node following a large drop, querying that node must return
its stored `n` and `k` bits in both float types. The mutation instead selects
the previous interval, where subtraction discards the small upper values;
even fused multiply-add at a weight of one cannot recover them.
The test uses exact powers of two and exact node values, not material data.

`equal_gap_has_zero_loss_and_rejects_underflowed_normalization` covers the
equality boundary and a rejected normalization edge in both float types.

Validation with cargo-mutants 27.1.0, filtering the four reported locations,
finished with one caught mutant and three missed equivalents, with no timeouts.
Both new Rust tests pass with default features and with `--no-default-features`;
the focused unmutated tests finish in less than one second.

The complete repository gate exits zero with `GATE GREEN` when run as
`XDG_CACHE_HOME="$PWD/target/cache" nice -n 10 tools/gate.sh`; the cache override
keeps staticcheck's cache inside the writable checkout. No production source
line was changed.

The initial full sweep tested 503 mutants: 423 caught, 76 unviable, and the
four reported misses, with no timeouts. The full-scope rerun used the same
command with `--iterate`, which excluded the 499 previously caught or unviable
candidates. Its remaining four candidates produced one caught mutant and
exactly the three equivalents listed above, with no timeouts.
