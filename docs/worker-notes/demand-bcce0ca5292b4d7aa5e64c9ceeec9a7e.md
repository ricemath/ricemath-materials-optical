Implement the five optical conversion functions using the module's prescribed formulas and checks.
First add Rust replay and property tests and confirm they fail against the stub.
Keep source changes within the optical module, its tests and spec; this required note is the session exception.
Run focused tests and the repository gate, preserving fixtures and shared code.
Added replay and property tests first; cargo test failed on the five missing imports. Implemented the prescribed formulas and input checks next, with docs and spec status; now checking fixture replay.
All seven optical tests pass in 0.02 s, including exact replay counts and both float types. The gate has passed fixture integrity, spec consistency, formatting and lint checks; full-suite validation is running.
Finished: tools/gate.sh exited 0 with GATE GREEN; default/no_std suites, doctests, lint, documentation and microcontroller build all passed. No fixture or shared-code edits; delivered optical source, tests, spec status and this required note.
