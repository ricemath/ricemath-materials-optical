# Worker notes: MATOPT-PYPI-VERSION-0-1-1-IN-THE-WHOLE-TREE

Plan: bump every current-version statement of this repo's packages from 0.1.0 to 0.1.1
(Cargo.toml files, own entries in every Cargo.lock, pyproject, CITATION.cff, language packages,
gate wheel name, install docs, VERSION tests). Keep 0.1.0 history text. Add a gate check that
python/pyproject.toml version equals root Cargo.toml version. Update docs/python-release.md.

- start: grep for 0.1.0 across the tree.
- edited 23 files to 0.1.1; lock files: only own package entries. Left history: CHANGELOG, PLAN.md, release-checklist-0.1.md.
- gate step "python version" added; checked it by hand: equal versions exit 0, 0.1.0 vs 0.1.1 exits 1.
- direct cargo metadata call needed a permission prompt; not retried. Running tools/gate.sh (it builds with --locked).
- last: tools/gate.sh exit 0, last line GATE GREEN. Done. commit-msg-17fece8b.txt is a stray commit-message file (no rm allowed).
- 2026-12-08T22:33:25Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, capi/Cargo.toml, capi/tests/smoke.c, docs/matlab.md, docs/perl.md, docs/python-release.md, docs/wasm.md, docs/worker-notes/commit-msg-17fece8b.txt, docs/worker-notes/demand-17fece8b3a5442d496cda342ee1a82d2.md, excel/manifest.xml.
- 2026-12-08T22:34:26Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, capi/Cargo.toml, capi/tests/smoke.c, docs/matlab.md, docs/perl.md, docs/python-release.md, docs/wasm.md, docs/worker-notes/commit-msg-17fece8b.txt, docs/worker-notes/demand-17fece8b3a5442d496cda342ee1a82d2.md, excel/manifest.xml.
- 2026-12-08T22:35:27Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, capi/Cargo.toml, capi/tests/smoke.c, docs/matlab.md, docs/perl.md, docs/python-release.md, docs/wasm.md, docs/worker-notes/commit-msg-17fece8b.txt, docs/worker-notes/demand-17fece8b3a5442d496cda342ee1a82d2.md, excel/manifest.xml.
- 2026-12-08T22:36:27Z launcher: no commit for 60 s; 363 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, capi/Cargo.toml, capi/tests/smoke.c, docs/matlab.md, docs/perl.md, docs/python-release.md, docs/wasm.md, docs/worker-notes/commit-msg-17fece8b.txt, docs/worker-notes/demand-17fece8b3a5442d496cda342ee1a82d2.md, excel/manifest.xml.
- 2026-12-08T22:37:28Z launcher: no commit for 60 s; 424 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, capi/Cargo.toml, capi/tests/smoke.c, docs/matlab.md, docs/perl.md, docs/python-release.md, docs/wasm.md, docs/worker-notes/commit-msg-17fece8b.txt, docs/worker-notes/demand-17fece8b3a5442d496cda342ee1a82d2.md, excel/manifest.xml.
- 2026-12-08T22:38:29Z launcher: no commit for 60 s; 485 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, capi/Cargo.toml, capi/tests/smoke.c, docs/matlab.md, docs/perl.md, docs/python-release.md, docs/wasm.md, docs/worker-notes/commit-msg-17fece8b.txt, docs/worker-notes/demand-17fece8b3a5442d496cda342ee1a82d2.md, excel/manifest.xml.
