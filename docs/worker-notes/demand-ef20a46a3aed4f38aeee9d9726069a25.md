Inspect the merged mutation tests and equivalent-mutant report.
Add only test coverage permitted by the packet; preserve production behavior.
Validate mutation outcomes, focused Rust tests, and the declared project gate.
The existing endpoint assertions checked only the error kind; strengthened them to check the public divergence reason.
Full cargo-mutants run started (857 candidates); focused baseline test compilation is in progress.
Focused tests pass (7 tests, 0.00s). Gate found pre-existing formatting issues in the task test file; formatted that file only.
Clippy passes. Added a private real-axis Faddeeva test using exact Gaussian underflow to cover selection of the large-argument method.
Added Faddeeva test is queued behind the gate build lock. Full mutation run has reported no MISSED/TIMEOUT lines yet.
Full mutation run found the zero-plasma >= mutant still survived; changed damping to zero so the unwanted division becomes nonfinite.
Stopped the full run after 19 candidates because each rebuild takes about 30s; validating the named mutation locations with library and focused regression tests first.
Workspace tests and doctests passed in the gate; validation report matches. Gate is now checking no_std mode.
The reduced mutation run selected 54 operator variants at the packet locations. Standard and no_std tests, docs, and microcontroller build pass; Go gate checks continue.
Gate stopped at Go staticcheck because its default cache is read-only; rerunning with XDG_CACHE_HOME under target/.
