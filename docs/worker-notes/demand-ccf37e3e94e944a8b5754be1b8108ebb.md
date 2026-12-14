Reduce the existing CPAN loader change to the 400-line review budget.
Read repository rules and existing Perl tests before making targeted reductions.
Preserve cross-platform discovery, metadata, and standalone tarball coverage.
Run focused Perl checks and the declared project gate before handing back.
Inspected the prior implementation; reflowing complete license paragraphs and removing repeated smoke setup to reduce added lines.
Focused tests passed after removing a perltidy backup; reused t/21-dist.t for standalone extraction and testing instead of a second Python harness. Total additions are below 400; full gate is next.
The full gate passed prerequisite, fixture, metadata, and Rust lint checks; it is running remaining language checks. Standalone packaging completes in five seconds.
