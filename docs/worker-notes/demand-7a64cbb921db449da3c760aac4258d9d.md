Implement the allocation-free refractiveindex.info reader from the loader module contract.
Start with replay and property tests and demonstrate failure before adding the public items.
Keep changes to the loader module, its tests and status, plus this required worker note.
Run focused Rust tests and the declared gate; preserve fixtures and shared infrastructure.
Replay and property tests are written; initial compile fails on missing parser imports. Corrected the pointer-range probe to operate on bytes; implementing the documented grammar next.
Implemented line/item scanning, borrowed references, formula parsing, and two-pass table validation. All 40 replay rows and four property tests pass; running the full gate now.
Gate lint and standard tests pass. Added grammar edge coverage for first-item/key selection, DATA boundaries, block references, signed zero, and untouched trailing buffer rows; checking the final test set.
First full gate reached GATE GREEN, including the microcontroller build. Final added edge test passed but Clippy requested assert_eq for empty references; corrected it and rerunning the gate.
Completed: final gate exits 0 with GATE GREEN; all five loader tests, 40 fixture rows, no_std tests, docs, lint, and microcontroller build pass. No fixture or shared infrastructure changes; implementation and required notes are ready for launcher capture.
