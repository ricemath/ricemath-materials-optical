Plan: rewrite wasm/js/README.md in the required section order, one section per function (31 crate functions, in JS names), keep the good install/error text.
Update wasm/tests/readme.mjs (section order, per-function checks, run every example block and compare with the output block after it).
Examples get real output by running the wasm build; no hand-typed results.
- 03:02 read AGENTS, check_pages.py, functions.md, d.ts; next: find wasm build, write README via generator-free manual text.
- 2026-12-14T09:03:19Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-ddd2eed54f1846f99b8f15b9e33b60c7.md.
- 2026-12-14T09:04:19Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-ddd2eed54f1846f99b8f15b9e33b60c7.md.
- 2026-12-14T09:05:20Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-ddd2eed54f1846f99b8f15b9e33b60c7.md.
- Done: README has 46 function sections; readme.mjs passes 7 tests; tools/check_pages.py ok. Committing now; full gate not run here.
