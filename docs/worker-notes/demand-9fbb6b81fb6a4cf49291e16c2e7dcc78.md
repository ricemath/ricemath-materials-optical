I will inspect the retained lint script and the focused tests for the reported Excel timeout.
I will preserve the language lint checks and fix the regression under the authorized paths.
I will run focused lint and regression tests; the whole gate is reserved for merge validation.
The retained Excel dispatch test slices through all later gate steps; the prerequisite test already stops before XLL. I will bound the dispatch test the same way and assert the boundaries exist.
The dispatch test now checks section boundaries and runs only Excel plus the completion marker. The focused wasm build passed. mw-test selection incorrectly added --collect-only to cargo; retrying with --full, and running the TypeScript test directly because mw-test recognizes only JavaScript suffixes.
The corrected dispatch suite passed 10 tests, including the missing-tools scenario in about 90 ms; all 77 prerequisite tests and all six lint-script tests passed. Formatting passed. Finishing all-language lint, source inventory, and packaged-crate regression checks.
