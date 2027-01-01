Continue the existing C number-form implementation and resolve retained language coverage findings.
Read repository rules and inspect the C# and Java coverage contracts before making changes.
Use existing generated C forms and test cases as evidence for the unchanged acceptance criteria.
Run focused language, generator and lint checks; the factory runs the full gate.
C# still has an empty exception dictionary, while docs/language-coverage.md already defers ratio and integer forms. Java has a guarded exception check; use the same contract in C# and test missing-base and missing-reason cases.
