I will compare the README task groups with the existing how-to pages.
I will add the remaining pages and a question-to-function guide index using repository sources only.
I will copy each new Rust example into tests/doc_examples.rs and check repository links.
I will run the focused Rust tests and tools/gate.sh before handing in the change.

Index audit: all six linked README task pages already exist; remaining six module groups are planned, so the index will identify them as pages still to write.
Source inspection corrects stale README status: remaining modules are implemented and public through module paths. I will write all six remaining guides, using root public modules like the existing guides.
The new index test failed as expected before the index existed. Six remaining guides, their copied example tests, and the index are now written; next run formatting and focused tests.
Focused tests caught two ambiguous float types, now explicitly f64, and one rustfmt block mismatch, now synchronized. Next run the focused tests and full offline gate.
All 18 focused tests pass, including every Markdown link and copied Rust block. The full gate passed clippy and both Rust test modes; I am keeping the documentation and test additions within the row line budget.
Complete: six new task guides and the index cover every task group; link and example checks pass. The final tools/gate.sh run ended GATE GREEN, including no_std and microcontroller checks; git diff --check passed.
