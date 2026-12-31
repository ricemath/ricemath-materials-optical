I will inspect existing page checks and retained findings, then make scoped documentation/check fixes.
The gate is prohibited in this run, so I will run focused checks only.
I will preserve page-specific install commands and verify package metadata where needed.
The checker included historical CHANGELOG.md, contrary to task rule; excluded it and added self-test.
Added Rust integration coverage that runs checker self-test in checkout and skips when tools are absent.
Focused checker commands and Rust regression pass; packaged test reports expected absence because doc_examples is excluded.
Rustfmt check exposed pre-existing formatting drift in doc_examples.rs; no broad formatting rewrite applied.
PHP page test had a false positive on its valid install command; test now requires command before source fallback and passes.
Final focused evidence: PHP page, checker self-test, checker all-pages run, and targeted Rust test pass; full gate remains deferred by instruction.
