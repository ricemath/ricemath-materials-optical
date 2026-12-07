I will compare release scope and public API documentation using repository sources only.
The packet permits README.md, tests/doc_examples.rs and tools/gate.sh; implementation stays unchanged.
I will add Rust documentation checks, reconcile README claims, and run focused tests and the gate.
Confirmed the allowed scope excludes PLAN.md and public source comments; README can document current API paths and policy, but those protected contradictions require an owner scope decision.
Three new README checks failed before documentation edits; all 21 documentation tests now pass. Added supplementary paths, spec coverage, record/index distinction, packed C status and explicit current-versus-required material computation policy; running formatting and gate next.
