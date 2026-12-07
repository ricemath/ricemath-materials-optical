# demand-0bba4f8b60014f669d7efb4d7179afee notes

Plan: recheck open findings of docs/sverif/report.md after the R2 fix rows; un-ignore tests in tests/sverif.rs where fixed;
run cargo test --test sverif; retry SKIPPED rows; update report grade line and followups.md; run gate.
- t3: F1 closed by R2-1 (PLAN.md), R2-2 added boundary cases; running sverif tests and gate next
- t15: sverif 13/0/0 pass; system mpmath imports, regenerated points equal committed rows; followups.md rewritten with 4 R3 rows; gate running
- t18: report.md recheck-2 section and grade line written; waiting for gate to fill F4 result
