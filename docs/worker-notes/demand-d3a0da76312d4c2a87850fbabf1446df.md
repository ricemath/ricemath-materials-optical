# MATOPT-SWIFT-1-PACKAGE-TESTS-AND-PAGE

Plan: build a Swift 6 Linux package over the C library, generated from the two C headers by tools/gen_swift.py, with XCTest coverage and Java-matching replay, swift/gate.sh, and a user page that check_pages.py accepts.

Why: swift/README.md still says the package is in preparation. The C headers and the Java replay are the sources of the wrapper, the tests and the function table.

Next: read the headers, the Java replay, check_pages.py and a finished language package so the generator matches their shape.
