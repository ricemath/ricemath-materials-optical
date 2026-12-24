Start: inspect repo for r/ dir and python/ dir; do docs if they exist.
Read python _uncertain.py and R glue; next: add rm_propagate .Call in r/src/ricemath.c + S3 path in r/R, tests, docs.
wrote C glue rm_propagate/rm_note_text
wrote R/uncertain.R, tests/r_uncertain.rs; running cargo test
R tests pass (tests/r_uncertain.rs). Next: docs r/README.md, python/README.md, docs/python.md, then check_pages + gate
docs + tests/uncertainty_docs.rs pass; running gate
clippy fixed; rerunning gate
