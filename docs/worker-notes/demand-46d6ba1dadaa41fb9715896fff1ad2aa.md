Plan: clear every counted exception in tools/lint/baseline.txt by fixing code (helper structs, split fns, safe casts).
Keep only what cannot be satisfied, each with a specific reason at its site. Behaviour and bits unchanged; gate must pass.
- Fixed all 5 C exceptions (cast, typedef, separate harness TUs); kept float.rs and lib.rs with reasons. Next: run gate.
- 2026-12-17T15:28:20Z launcher: no commit for 60 s; 341 s elapsed. Files changed so far: docs/worker-notes/demand-46d6ba1dadaa41fb9715896fff1ad2aa.md, excel-xll/src/xll.c, excel-xll/tests/docs.c, excel-xll/tests/harness.c, excel-xll/tests/harness.h, excel-xll/tests/replay.c, src/float.rs, tools/gate.sh, tools/lint/baseline.txt.
