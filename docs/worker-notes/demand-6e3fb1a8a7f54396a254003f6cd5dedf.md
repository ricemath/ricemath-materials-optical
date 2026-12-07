# Worker notes, round 2 (MATOPT-PYTHON-PYO3-PYRMMATERIALSOPTICAL-2)

Plan: fix the post-check findings (pyright in __init__.py and test_bdd_pyo3_parity.py, function
budget 18 > 12 in the parity test) and the 17 pytest failures of round 1, then run tools/gate.sh.
__init__.py: use pyo3 only for names it has; keep __all__ a plain list literal pyright accepts.
Parity test: merge helpers, reuse test_bdd_pyo3_errors.native fixture shape, type-narrow `same`.
- 2026-12-07T21:28:34Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-6e3fb1a8a7f54396a254003f6cd5dedf.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/convert.rs, python/pyo3/src/functions.rs, python/pyo3/src/lib.rs, python/pyrmmaterialsoptical/__init__.py, python/pyrmmaterialsoptical/__init__.pyi, python/tests/test_bdd_pyo3_parity.py, tools/pytest-local.sh.
