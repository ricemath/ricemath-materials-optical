Task MATOPT-NPM-PACKAGE-METADATA: set repository/homepage/bugs/keywords/author in Cargo.toml and wasm/js/package.json to ricemath-materials-optical.
Add checks to wasm/tests/package.mjs for repository.url, homepage, bugs.url, version, and no old name in tarball.
Run node --test and tools/gate.sh.
Last: root Cargo.toml and package.json fields set; metadata check passes; tarball check fails only on wasm/js/README.md line 23 (out of scope, owned by MATOPT-NPM-README-AND-DOCS). Stopping for owner decision.
