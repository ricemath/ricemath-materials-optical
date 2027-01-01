Read the repository plan and rules before changing the Python binding.
Address the two reported unused imports without changing binding behavior.
Run focused checks for the affected Python file; the factory runs the full gate.
Confirmed vulture reproduced both findings; direct cast types conflict with ruff TC006, so use the collections.abc module for both callable annotations and quoted row types. Focused ruff and vulture checks now pass; next run the binding regression.
The mw-test wrapper rejected duplicate offline/jobs arguments and then collected zero tests with a name filter. Direct offline locked cargo runs proved the binding malformed-row regression (1 passed, 0.24 s) and the finding-disposition regression (1 passed). Ruff, vulture and pyright passed; full gate remains reserved for the factory.
Finished the two post-check findings: Python-wide ruff check and format pass, affected-file vulture reports no findings, pyright reports 100% completeness, and both named Rust regressions pass. The mw-test wrapper still filters all tests even without a name filter; direct Cargo evidence is recorded above. No full gate was run as instructed.
