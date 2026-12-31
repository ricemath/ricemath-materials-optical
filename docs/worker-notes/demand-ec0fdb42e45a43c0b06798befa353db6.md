Implement the assistant function catalog from the existing Python API and repository documentation.
Preserve the supplied checker and add only adaptations required by this package and lint rules.
Verify examples, search questions, and installed package resources with focused tests.
Leave the full project gate to merge tests, as required by the run instructions.
- 2026-12-31T17:34:10Z launcher: no commit for 60 s; 122 s elapsed. Files changed so far: docs/worker-notes/demand-ec0fdb42e45a43c0b06798befa353db6.md, tests/assistant.rs.
Added failing Rust checks and the supplied checker; adapting dataclass records and declared exports for the generated Python wrappers.
- 2026-12-31T17:35:42Z launcher: no commit for 60 s; 213 s elapsed. Files changed so far: docs/worker-notes/demand-ec0fdb42e45a43c0b06798befa353db6.md, tests/assistant.rs, tools/check_assistant.py.
Wrote 46 function descriptions and 46 questions, plus wheel inclusion, fallback builder support, and a gate part using the Python library environment.
Reviewed all generated results: scalar, complex, derivative and parsed-record shapes agree with documented methods; improved aliases for competing index fits.
- 2026-12-31T17:39:46Z launcher: no commit for 61 s; 457 s elapsed. Files changed so far: CHANGELOG.d/assistant.md, docs/assistant/README.md, docs/assistant/functions.json, docs/assistant/questions.tsv, docs/worker-notes/demand-ec0fdb42e45a43c0b06798befa353db6.md, python/pyproject.toml, python/pyrmathmaterialsoptical/assistant.json, tests/assistant.rs, tools/check_assistant.py, tools/gate.d/55-assistant.sh, tools/python/check_assistant_resource.py, tools/wheel.py.
Focused Rust checks pass (3 tests); adding edge checks for newly exported functions, real form/source names, mutation-free examples, and installed-wheel resource access.
All six focused Rust tests pass, including an installed fallback wheel; Ruff and Clippy pass. Checking the maturin wheel and final documentation integration next.
Both wheel builders include assistant.json. Installed maturin-wheel examples and resources match, and all six Rust checks pass; full gate remains reserved for merge tests.
Complete: 46 catalog entries and search questions, package resource, checker and gate integration written. Six focused Rust tests pass with both installed wheel builds; Clippy, Ruff, formatting, page checks and diff checks pass. Full gate was not run, per merge-test-only instruction.
