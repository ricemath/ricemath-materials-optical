# demand-f3c50b07 worker notes

Goal: make tools/gate.sh green again (review found ruff E402 in a python file around `_EXPORTS = list(_functions.exports)`).
Plan: find the file, fix import order lint-only, run ruff + focused pytest + gate, commit.
- moved relative import above pyo3 probe (E402 fix); running ruff + gate
