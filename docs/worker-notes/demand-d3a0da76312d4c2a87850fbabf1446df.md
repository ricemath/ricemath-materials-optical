# MATOPT-SWIFT-1-PACKAGE-TESTS-AND-PAGE

Intent: add a Swift 6 Linux package over the C API, a generator, XCTest replay/coverage, swift/gate.sh, and a user page.

Plan: read AGENTS.md, the C headers, the Java package and page checker, then write tools/gen_swift.py and the Swift sources it emits. Generate wrappers, tests, the page, and the gate. Run ruff, bash -n, check_pages, and swift/gate.sh if swift is present.

Limits: no push, no whole tools/gate.sh, no edits outside swift/ and tools/gen_swift.py unless check_pages.py must change.
- 2026-12-28T02:43:33Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-d3a0da76312d4c2a87850fbabf1446df.md, swift/Package.swift, swift/README.md, swift/Sources/CRiceMathMaterialsOptical/module.modulemap, swift/Sources/RiceMathMaterialsOptical/Functions.swift, swift/Sources/RiceMathMaterialsOptical/Support.swift, swift/Sources/RiceMathMaterialsOpticalExample/Example.swift, swift/gate.sh, swift/tests/RiceMathMaterialsOpticalTests/CoverageTests.swift, swift/tests/RiceMathMaterialsOpticalTests/ErrorTests.swift, swift/tests/RiceMathMaterialsOpticalTests/ReplayTests.swift, swift/tests/RiceMathMaterialsOpticalTests/ThreadTests.swift.
