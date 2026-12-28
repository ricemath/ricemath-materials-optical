# MATOPT-SWIFT-1-PACKAGE-TESTS-AND-PAGE

Intent: add a Swift 6 Linux package over the C API, a generator, XCTest replay/coverage, swift/gate.sh, and a user page.

Plan: read AGENTS.md, the C headers, the Java package and page checker, then write tools/gen_swift.py and the Swift sources it emits. Generate wrappers, tests, the page, and the gate. Run ruff, bash -n, check_pages, and swift/gate.sh if swift is present.

Limits: no push, no whole tools/gate.sh, no edits outside swift/ and tools/gen_swift.py unless check_pages.py must change.
