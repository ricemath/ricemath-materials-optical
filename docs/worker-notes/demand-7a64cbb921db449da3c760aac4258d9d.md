Implement the allocation-free refractiveindex.info reader from the loader module contract.
Start with replay and property tests and demonstrate failure before adding the public items.
Keep changes to the loader module, its tests and status, plus this required worker note.
Run focused Rust tests and the declared gate; preserve fixtures and shared infrastructure.
Replay and property tests are written; initial compile fails on missing parser imports. Corrected the pointer-range probe to operate on bytes; implementing the documented grammar next.
Implemented line/item scanning, borrowed references, formula parsing, and two-pass table validation. All 40 replay rows and four property tests pass; running the full gate now.
