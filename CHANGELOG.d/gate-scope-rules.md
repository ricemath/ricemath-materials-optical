# Gate scope rules

- A review now also shortens the gate for a change only in tests/ (Rust steps and repository checks), in pages (AGENTS.md, README.md, docs/), or in files of tools/gate.d/, tools/language_gaps/ and tools/lint/ that name one language. A gate part with no language name, src/ and capi/ still run the whole gate. The merge gate is unchanged.
