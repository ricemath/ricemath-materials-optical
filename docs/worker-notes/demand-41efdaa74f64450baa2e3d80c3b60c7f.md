Read the repository plan and rules before changing the Python binding.
Address the two reported unused imports without changing binding behavior.
Run focused checks for the affected Python file; the factory runs the full gate.
Confirmed vulture reproduced both findings; direct cast types conflict with ruff TC006, so use the collections.abc module for both callable annotations and quoted row types. Focused ruff and vulture checks now pass; next run the binding regression.
