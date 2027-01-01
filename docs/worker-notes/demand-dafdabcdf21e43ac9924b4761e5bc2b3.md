Continue the existing C number-form implementation and resolve retained language coverage findings.
Read repository rules and inspect the C# and Java coverage contracts before making changes.
Use existing generated C forms and test cases as evidence for the unchanged acceptance criteria.
Run focused language, generator and lint checks; the factory runs the full gate.
C# still has an empty exception dictionary, while docs/language-coverage.md already defers ratio and integer forms. Java has a guarded exception check; use the same contract in C# and test missing-base and missing-reason cases.
Reproduced conrady_ratio coverage failure on the original C# tests. All 10 C number-form tests and 4 C-boundary fixture/thread tests pass; C# now requires both a plain export and its own documented shared-table reason before deferring a form.
Java binding coverage and all Java fixture replays pass (95 existing exports, 24 documented deferred forms). C# generation now skips only documented forms with a plain export; shared language coverage, fixture manifest and Rust formatting checks pass.
C# now builds with zero warnings and passes all coverage, fixture, uncertainty, error and thread tests. Workspace clippy passes; fixed one line-length finding in the C# generator and reran ruff successfully.
Fortran generator failed on rm_ratio; added guarded omission tied to the shared table and regenerated its page. The mw-test wrapper collected zero Rust tests, so use explicit cargo --test targets for meaningful Rust evidence. Found Swift's missing-name list and the XLL header coverage loop also need the declared deferred forms.
PHP and Kotlin header coverage pass. Added Fortran regression checks for absent plain exports and absent/wrong-language reasons; Swift now generates its explicit deferred-name list, and the XLL harness checks the shared reason plus plain export before skipping a form.
All four Fortran tests and both API-name tests pass. The new Fortran exception regression runs in milliseconds, and Swift/XLL focused coverage and lint checks are in progress; generator checks continue to pass.
Swift coverage passes; both verification-report tests pass. Fixed the new Rust test's unnecessary raw-string delimiters and parenthesized XLL pointer offsets after lint findings, then reran the focused lint checks.
