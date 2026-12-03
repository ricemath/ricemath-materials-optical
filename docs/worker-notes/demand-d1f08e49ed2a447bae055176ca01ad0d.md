Implement the Perl user document, checked example, documentation tests, and isolated dist checks.
Read the plan and existing binding first; preserve the public API and fixture rules.
Validate with focused Perl tests, lint, and the declared project gate; leave changes for the launcher.
Added the two tests first; focused run confirms the documentation test cannot load because FFI::Platypus is absent. The isolated dist commands pass in under a second; next add the example, document, and tarball-content assertions.
Wrote the complete API table, example, README line, and MANIFEST entries. The enhanced isolated dist test passes (21 checks, under one second); the full gate is running. FFI::Platypus, perlcritic, and perltidy are unavailable in the current Perl environment.
The gate passed Rust/C checks but stopped at Go staticcheck because its default cache is read-only. I will rerun with caches redirected to a temporary directory; the missing FFI::Platypus still blocks Perl runtime checks. The make-missing skip path also passes.
Confirmed the README diff is exactly one added Perl line, all changes stay within the named files plus required notes, and git diff --check is clean. Redirecting XDG_CACHE_HOME fixed Go lint; the gate has reached Go tests.
Re-ran both focused tests: 21-dist.t passes all 21 checks; 20-docs.t stops at the existing binding import because FFI::Platypus::Buffer is missing. A standalone Perl check confirms the document script block and output marker match. Runtime example output and lint-tool checks remain unverified on this machine.
