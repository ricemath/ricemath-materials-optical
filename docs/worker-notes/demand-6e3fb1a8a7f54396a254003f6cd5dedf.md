Round 2: fix the post-check findings (bloat 549 lines > 400, 18 funcs > 12; refurb report error).
Plan: shrink convert.rs (trait methods -> 5 generic helpers, result kinds inline in the macro),
pack the wrap! table in functions.rs, trim the parity test, drop tools/pytest-local.sh.
Behaviour stays the same; then run the gate.
- start: read diff, 578 insertions over 9 files.
