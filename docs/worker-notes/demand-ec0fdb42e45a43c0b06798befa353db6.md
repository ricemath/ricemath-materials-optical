Implement the assistant function catalog from the existing Python API and repository documentation.
Preserve the supplied checker and add only adaptations required by this package and lint rules.
Verify examples, search questions, and installed package resources with focused tests.
Leave the full project gate to merge tests, as required by the run instructions.
- 2026-12-31T17:34:10Z launcher: no commit for 60 s; 122 s elapsed. Files changed so far: docs/worker-notes/demand-ec0fdb42e45a43c0b06798befa353db6.md, tests/assistant.rs.
Added failing Rust checks and the supplied checker; adapting dataclass records and declared exports for the generated Python wrappers.
- 2026-12-31T17:35:42Z launcher: no commit for 60 s; 213 s elapsed. Files changed so far: docs/worker-notes/demand-ec0fdb42e45a43c0b06798befa353db6.md, tests/assistant.rs, tools/check_assistant.py.
Wrote 46 function descriptions and 46 questions, plus wheel inclusion, fallback builder support, and a gate part using the Python library environment.
Reviewed all generated results: scalar, complex, derivative and parsed-record shapes agree with documented methods; improved aliases for competing index fits.
