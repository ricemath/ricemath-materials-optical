I will inspect existing page checks and retained findings, then make scoped documentation/check fixes.
The gate is prohibited in this run, so I will run focused checks only.
I will preserve page-specific install commands and verify package metadata where needed.
The checker included historical CHANGELOG.md, contrary to task rule; excluded it and added self-test.
Added Rust integration coverage that runs checker self-test in checkout and skips when tools are absent.
