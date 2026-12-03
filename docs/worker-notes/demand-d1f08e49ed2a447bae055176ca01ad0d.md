Implement the Perl user document, checked example, documentation tests, and isolated dist checks.
Read the plan and existing binding first; preserve the public API and fixture rules.
Validate with focused Perl tests, lint, and the declared project gate; leave changes for the launcher.
Added the two tests first; focused run confirms the documentation test cannot load because FFI::Platypus is absent. The isolated dist commands pass in under a second; next add the example, document, and tarball-content assertions.
Wrote the complete API table, example, README line, and MANIFEST entries. The enhanced isolated dist test passes (21 checks, under one second); the full gate is running. FFI::Platypus, perlcritic, and perltidy are unavailable in the current Perl environment.
