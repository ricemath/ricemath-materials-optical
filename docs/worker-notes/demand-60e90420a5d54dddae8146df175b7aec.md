I will resolve the retained XLL lint and gate findings without changing the task plan.
I will inspect the existing implementation and keep changes within the authorized files.
I will run focused XLL checks and the declared project gate, then record results.
The existing XLL implementation is present. I am reproducing the reported clang-tidy include failure before editing.
Replaced direct corecrt.h includes with standard stddef.h in the XLL and harness. Focused clang-tidy and the full gate will verify this across build and runtime checks.
clang-tidy 18 attributes MinGW size_t to corecrt.h even with stddef.h included. Kept both headers and added narrow, documented include-cleaner exceptions for newer versions that report corecrt.h unused.
Focused clang-tidy passed for both XLL files on version 18.1.3. The gate prerequisite regressions passed all 55 tests; Rust tests passed and the no_std gate run is underway.
The first full gate stopped because the added lint exceptions changed the fixed baseline. I removed those exceptions and am testing an exported standard header in xll_abi.h instead; no baseline change is permitted or needed.
Exporting both MinGW corecrt.h and stddef.h from the ABI header passed focused clang-tidy without adding lint exceptions. The full gate is running again with per-step elapsed times captured in memory.
The second gate run passed the fixed lint baseline and standard Rust tests. It is continuing through no_std and language-wrapper checks.
The rerun passed Rust tests in both std and no_std modes, documentation, and the microcontroller build. Go and other wrapper checks are now running; XLL timings follow at the end.
The gate stopped at Go staticcheck because its default cache is outside the writable sandbox. I am rerunning the unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/gate-cache.
No product changes beyond XLL header ownership are needed so far. The gate rerun uses writable build caches and continues toward the XLL cross-build and Wine harness.
The writable-cache gate rerun passed Go static analysis and reached the race tests. I also started the exact XLL gate section to verify the Windows target and harness directly.
The XLL static library and -Werror cross-build passed. The full gate passed Go race tests and is cross-building its supported Go targets; XLL static analysis is underway.
XLL clang-tidy, cppcheck, and cross-build passed. Wine was blocked by the sandbox runtime directory /run/user/1001; I am testing with XDG_RUNTIME_DIR in /tmp and will use the same environment for final gate validation.
Changing XDG_RUNTIME_DIR did not redirect this Wine build from /run/user/1001. The full gate has passed C, wasm, Python, Perl, and MATLAB checks so far. I am checking Wine runtime options without changing project code.
Final validation: the full gate passed every preceding check, including XLL static library (0.09 s), cross-build with -Werror (2.25 s), and clang-tidy/cppcheck (10.17 s).
The Wine step stopped after 0.26 s: wineserver could not create /run/user/1001/wine/server-801-59389f on the read-only filesystem. XDG_RUNTIME_DIR and TMPDIR overrides did not change its directory choice. Fresh and kept-prefix harness timings are unavailable in this sandbox.
Finished the retained include-cleaner fix: the ABI header exports the Windows CRT and standard size-type headers; the implementation and harness no longer include corecrt.h directly. No new lint exceptions were added. The Wine harness and a final GATE GREEN run remain for a host with a writable Wine runtime directory.
