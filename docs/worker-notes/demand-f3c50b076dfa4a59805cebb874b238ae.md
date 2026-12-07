# demand-f3c50b07 worker notes

Goal: fix the gate ruff failure (module-level import / FURB123 at python/pyrmmaterialsoptical/__init__.py:22).
Plan: run ruff, apply the lint-only fix, run gate, commit.
- applied FURB123 fix (exports.copy()); running gate
