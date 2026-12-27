I will inspect the existing workflow audit and C integration tests, then identify every Rust test target under capi/tests.
I will make each platform workflow run the package's full test suite while preserving its existing patch/options.
I will add or update a regression check so an unaccounted test file fails.
I will run focused workflow checks and the native package command with a fresh target directory if feasible.
Focused release workflow audit passes; native full C package run found the existing replay pointer-address mismatch (13 cases). The workflow itself cannot be started offline.
Final checks: workflow coverage regression passes; native package command completed with the existing replay pointer mismatch. Changes are limited to the platform workflow, its Rust audit, and this required notes file.
