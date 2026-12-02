Implement the five optical unit conversions within the assigned file set.
Read the repository plan, provenance, and validation conventions before coding.
Start with a failing Rust test, generate independent reference data, and replay both float types.
Run the focused tests and project gate; record results and any limits here.
The initial optical_units test fails because all five functions are missing; implemented the specified arithmetic and validation next. Reusing the existing generator harness for independent routes and measured tolerances.
Added the independent generator, spec, and replay. The route-S cross-check caught a factor-of-two error in its alternate absorption expression; corrected that expression before generating any reference files.
Focused replay and properties passed. The first gate found a missing test semicolon; fixed it, passed generator ruff, and reduced the patch to respect the 400-line limit while retaining all requested cases.
