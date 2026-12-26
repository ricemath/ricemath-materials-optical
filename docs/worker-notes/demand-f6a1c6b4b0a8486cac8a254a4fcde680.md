Plan: replace the on: line in .github/workflows/ci.yml with the given trigger/concurrency block, update any test/tool reading old line, add one CHANGELOG line under Unreleased. Why: stop per-branch gate runs on GitHub.
Edited ci.yml, the node test regex that read old line, CHANGELOG. Next: run focused node test by name.
Done: focused node test passes. Committing.
