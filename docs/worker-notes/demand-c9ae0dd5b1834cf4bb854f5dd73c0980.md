Check the reported SciPy import in the polynomial derivative generator.
Preserve the derivative implementation and generated reference data.
Make the smallest permitted fix, then run focused Rust tests and the project gate.
Reproduced the SciPy import diagnostic; SciPy is used only for version metadata. Replaced that import with importlib.metadata and initialized both error-path outputs for Pyright.
