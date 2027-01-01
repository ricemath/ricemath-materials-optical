I will reproduce the retained independent-verification failures and repair their causes.
I will read the project plan, verification report, and followups before changing implementation.
I will preserve the verification checks and run focused Rust tests and relevant generators.
The whole gate is reserved for the factory by the session instructions.
The three reviewed functions already have type-rule comments; correcting the contradictory older material-evaluation description and reproducing via mw-test --full, since automatic selection passed pytest-only flags to Cargo.
The existing 34 sverif tests pass. The D6.3 audit accepted any mention of f32 as a rule, so I strengthened it to require both types and caller choice, and am checking the resulting failure before completing the missing descriptions.
The strengthened audit failed on missing Sellmeier and Complex rules, then all 34 tests passed after the descriptions were added. C and wasm release artifacts built successfully; next I run binding-enabled replay and no_std checks.
Function-document and exact-number checks pass, as do generated header checks. Number-form regeneration produced an unnecessary empty Complex list; I will remove that artifact and retain the existing 14-module index.
Binding-enabled verification passes all 34 tests in 12.47 s, including corrupted expectations and malformed rows. The no-default-feature verification also passes all 34 tests; affected module tests and clippy are running.
Affected materials, optical, tabulated, Sellmeier, Brendel-Bormann and Tauc-Lorentz tests all passed. Clippy with warnings denied, rustfmt, bibliography, exact-number, function-doc and all five generator checks passed; recording the evidence in the verification report.
Final: the retained documentation audit is repaired with a demonstrated failing-before/passing-after regression. All focused verification, binding, no_std and affected module tests pass, as do the relevant lint and generator checks. Remaining findings retain explicit reasons in followups.md; the full gate must run in the factory and is not claimed here.
