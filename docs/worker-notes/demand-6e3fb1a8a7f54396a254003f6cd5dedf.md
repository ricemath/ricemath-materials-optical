# Worker notes, round 2 (MATOPT-PYTHON-PYO3-PYRMMATERIALSOPTICAL-2)

Plan: fix the post-check findings (pyright in __init__.py and test_bdd_pyo3_parity.py, function
budget 18 > 12 in the parity test) and the 17 pytest failures of round 1, then run tools/gate.sh.
__init__.py: use pyo3 only for names it has; keep __all__ a plain list literal pyright accepts.
Parity test: merge helpers, reuse test_bdd_pyo3_errors.native fixture shape, type-narrow `same`.
