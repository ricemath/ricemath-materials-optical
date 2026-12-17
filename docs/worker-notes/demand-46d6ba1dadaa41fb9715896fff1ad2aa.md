Plan: clear every counted exception in tools/lint/baseline.txt by fixing code (helper structs, split fns, safe casts).
Keep only what cannot be satisfied, each with a specific reason at its site. Behaviour and bits unchanged; gate must pass.
- Fixed all 5 C exceptions (cast, typedef, separate harness TUs); kept float.rs and lib.rs with reasons. Next: run gate.
