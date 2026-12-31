# Lint script for each language

- New `tools/lint.sh`: one script lints the languages other than Rust and Python (C library, WebAssembly, Go, Ada, R, Java, C#, Fortran, COBOL, Perl, MATLAB, Excel). With no argument it takes only the languages that the branch changed; the gate runs `sh tools/lint.sh --all`. A missing tool is an error. Test: `tests/lint_script.rs`.

- Recognize the unpacked crate by the absence of `tools/lint/`, even when its packaged oracle helper creates `tools/`; keep a missing lint script in a checkout as an error. Add regression tests for both layouts.
- Limit the missing-Excel-tools regression to the Excel section and the gate completion marker, so later language builds cannot cause its timeout.
- Register the lint-script regression tests in the independent-test inventory so release verification covers every test file.
- Make the standalone lint script executable and set its Perl module path to match the gate, so the installed perlcritic can load its modules.
- Bound the Excel dispatch test to the Excel gate section as well, retaining missing-tool and completion assertions without executing subsequent language builds or gate parts.
