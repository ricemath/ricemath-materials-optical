Implement the five optical conversion functions using the module's prescribed formulas and checks.
First add Rust replay and property tests and confirm they fail against the stub.
Keep source changes within the optical module, its tests and spec; this required note is the session exception.
Run focused tests and the repository gate, preserving fixtures and shared code.
Added replay and property tests first; cargo test failed on the five missing imports. Implemented the prescribed formulas and input checks next, with docs and spec status; now checking fixture replay.
