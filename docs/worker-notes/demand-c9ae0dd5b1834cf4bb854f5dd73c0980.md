Check the reported SciPy import in the polynomial derivative generator.
Preserve the derivative implementation and generated reference data.
Make the smallest permitted fix, then run focused Rust tests and the project gate.
Reproduced the SciPy import diagnostic; SciPy is used only for version metadata. Replaced that import with importlib.metadata and initialized both error-path outputs for Pyright.
Focused Rust tests pass (3 tests, 0.01 s). Oracle-environment Pyright exposed real-valued mpmath typing ambiguities; added type casts without changing numerical operations.
Validation complete: Pyright (oracle interpreter) and Ruff pass; generator reproduced both 66-row reference files unchanged; all 3 focused Rust tests pass; tools/gate.sh ended GATE GREEN. No numerical source or fixture changes were needed.
