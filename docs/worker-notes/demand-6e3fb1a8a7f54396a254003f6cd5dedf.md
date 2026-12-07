# Worker notes: MATOPT-PYTHON-PYO3-PYRMMATERIALSOPTICAL-2

Plan: add the public functions of the ctypes layer to python/pyo3/src (one module per source module),
f64 and f32 forms, buffer-protocol slices, no unsafe, no numpy, GIL released around math.
Then the __init__ fallback (pyo3 when present, else ctypes), plain pytest parity test
python/tests/test_bdd_pyo3_parity.py (owner rule: no pytest-bdd), and the .pyi stubs.
Keep pyo3 at the pinned =0.27.1 that part (a) locked (the offline gate builds with it).

- start: read lib.rs, _functions.py, _native.py, gate.sh.
- 2026-12-07T21:19:52Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-6e3fb1a8a7f54396a254003f6cd5dedf.md.
