Mutants not caught before this row: 13; killed by this row: 13; listed as equivalent: 1 (the timeout mutant, below, which is not one of the 13).

cargo-mutants was not run on this machine; the 13 mutants are killed by tests in `capi/tests/mutants_1_error_kind.rs`, which check the exact code, kind and kind name of every kind and the version text.

## Equivalent mutants

| Location | Mutation | Reason |
|---|---|---|
| capi/src/lib.rs `copy_text`, `end -= 1` | `-=` to `/=` | The loop body runs only when `end` is not on a char boundary, and every text passed to `copy_text` is an ASCII static string of this crate, so the body never runs. |

## Timeout mutant

`copy_text` line 139, `-=` to `/=`: with `end / 1` the value of `end` does not change, so a loop that starts would never stop. The loop has no other limit than `end` reaching a char boundary (index 0 is always one). It cannot start for the ASCII texts that the crate passes, so no test run can reach it. No code is changed in this row.
