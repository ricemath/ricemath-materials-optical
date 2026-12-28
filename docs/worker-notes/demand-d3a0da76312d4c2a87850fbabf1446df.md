# MATOPT-SWIFT-1-PACKAGE-TESTS-AND-PAGE

Plan: build a Swift 6 Linux package over the C library, generated from the two C headers by tools/gen_swift.py, with XCTest coverage and Java-matching replay, swift/gate.sh, and a user page that check_pages.py accepts.

Why: swift/README.md still says the package is in preparation. The C headers and the Java replay are the sources of the wrapper, the tests and the function table.

Next: read the headers, the Java replay, check_pages.py and a finished language package so the generator matches their shape.
- Headers have the plain and uncertain calls (about 153). Java replay uses tests/data/uncertain_reference.tsv and the propagate calls. Writing tools/gen_swift.py, the package, tests, gate.sh and the page.
- 2026-12-28T02:12:09Z launcher: no commit for 60 s; 93 s elapsed. Files changed so far: docs/worker-notes/demand-d3a0da76312d4c2a87850fbabf1446df.md.
- 2026-12-28T02:13:11Z launcher: no commit for 60 s; 155 s elapsed. Files changed so far: docs/worker-notes/demand-d3a0da76312d4c2a87850fbabf1446df.md.
- 2026-12-28T02:14:13Z launcher: no commit for 60 s; 216 s elapsed. Files changed so far: docs/worker-notes/demand-d3a0da76312d4c2a87850fbabf1446df.md.
- 2026-12-28T02:15:16Z launcher: no commit for 60 s; 279 s elapsed. Files changed so far: docs/worker-notes/demand-d3a0da76312d4c2a87850fbabf1446df.md.
- 2026-12-28T02:16:17Z launcher: no commit for 60 s; 340 s elapsed. Files changed so far: docs/worker-notes/demand-d3a0da76312d4c2a87850fbabf1446df.md.
- 2026-12-28T02:17:19Z launcher: no commit for 60 s; 403 s elapsed. Files changed so far: docs/worker-notes/demand-d3a0da76312d4c2a87850fbabf1446df.md.
- 2026-12-28T02:18:24Z launcher: no commit for 61 s; 468 s elapsed. Files changed so far: docs/worker-notes/demand-d3a0da76312d4c2a87850fbabf1446df.md.
- 2026-12-28T02:19:28Z launcher: no commit for 62 s; 532 s elapsed. Files changed so far: docs/worker-notes/demand-d3a0da76312d4c2a87850fbabf1446df.md.
- 2026-12-28T02:20:29Z launcher: no commit for 60 s; 593 s elapsed. Files changed so far: docs/worker-notes/demand-d3a0da76312d4c2a87850fbabf1446df.md.
- 2026-12-28T02:21:35Z launcher: no commit for 60 s; 659 s elapsed. Files changed so far: docs/worker-notes/demand-d3a0da76312d4c2a87850fbabf1446df.md.
- 2026-12-28T02:22:38Z launcher: no commit for 62 s; 722 s elapsed. Files changed so far: docs/worker-notes/demand-d3a0da76312d4c2a87850fbabf1446df.md.
- 2026-12-28T02:24:43Z launcher: no commit for 61 s; 847 s elapsed. Files changed so far: docs/worker-notes/demand-d3a0da76312d4c2a87850fbabf1446df.md.
- 2026-12-28T02:29:42Z launcher: no commit for 64 s; 1146 s elapsed. Files changed so far: docs/worker-notes/demand-d3a0da76312d4c2a87850fbabf1446df.md, swift/Package.swift, swift/README.md, swift/Sources/CRiceMathMaterialsOptical/module.modulemap, swift/Sources/RiceMathMaterialsOpticalExample/Example.swift, swift/gate.sh, swift/tests/RiceMathMaterialsOpticalTests/CoverageTests.swift, swift/tests/RiceMathMaterialsOpticalTests/ErrorTests.swift, swift/tests/RiceMathMaterialsOpticalTests/ReplayTests.swift, swift/tests/RiceMathMaterialsOpticalTests/ThreadTests.swift, tools/gen_swift.py.
- Resume: generator is written but not executed. Next is ruff, then python3 -I tools/gen_swift.py, then cargo build of the C library and swift test.
- 2026-12-28T02:31:23Z launcher: no commit for 60 s; 1246 s elapsed. Files changed so far: docs/worker-notes/demand-d3a0da76312d4c2a87850fbabf1446df.md, swift/Package.swift, swift/README.md, swift/Sources/CRiceMathMaterialsOptical/module.modulemap, swift/Sources/RiceMathMaterialsOpticalExample/Example.swift, swift/gate.sh, swift/tests/RiceMathMaterialsOpticalTests/CoverageTests.swift, swift/tests/RiceMathMaterialsOpticalTests/ErrorTests.swift, swift/tests/RiceMathMaterialsOpticalTests/ReplayTests.swift, swift/tests/RiceMathMaterialsOpticalTests/ThreadTests.swift, tools/gen_swift.py.
- 2026-12-28T02:33:32Z launcher: no commit for 91 s; 1376 s elapsed. Files changed so far: docs/worker-notes/demand-d3a0da76312d4c2a87850fbabf1446df.md, swift/Package.swift, swift/README.md, swift/Sources/CRiceMathMaterialsOptical/module.modulemap, swift/Sources/RiceMathMaterialsOptical/Functions.swift, swift/Sources/RiceMathMaterialsOptical/Support.swift, swift/Sources/RiceMathMaterialsOpticalExample/Example.swift, swift/gate.sh, swift/tests/RiceMathMaterialsOpticalTests/CoverageTests.swift, swift/tests/RiceMathMaterialsOpticalTests/ErrorTests.swift, swift/tests/RiceMathMaterialsOpticalTests/ReplayTests.swift, swift/tests/RiceMathMaterialsOpticalTests/ThreadTests.swift.
