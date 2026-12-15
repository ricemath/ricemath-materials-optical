The merged batch API exceeds the 400-line budget by 73 lines.
I will inspect the implementation and reduce repeated code while preserving behavior.
I will keep fixture data unchanged and verify batch tests before the full gate.
The final check must end with GATE GREEN.
Inspected the batch API and cumulative additions; repeated regression setup and lane checks can be shared without dropping coverage.
Focused batch and documentation tests pass. Shared lane assertions and in-memory checker regression remove 60 lines; shared report replay removes the remaining excess.
Gate caught its scalar-reference audit on a renamed test variable; restored the scalar_lane naming used by the original test. Code reductions exceed the required 73 lines.
Batch, documentation, and verification tests pass; length-error cases now share setup and still assert no writes after each failure. Rerunning the full gate.
Full gate has passed formatting, Clippy, fixture/spec checks, and language lints; Rust test suites are running.
Rust and no_std checks pass. Go lint hit a read-only stale external cache; rerunning with fresh temporary cache directories.
Fresh-cache gate has reached C tests; all earlier checks pass. Kept the reduced regression diagnostics and all length cases.
Go lint passes with temporary caches; race tests are running. Final focused batch, documentation, and verification tests all pass.
