I will reproduce the retained independent-verification failures and repair their causes.
I will read the project plan, verification report, and followups before changing implementation.
I will preserve the verification checks and run focused Rust tests and relevant generators.
The whole gate is reserved for the factory by the session instructions.
The three reviewed functions already have type-rule comments; correcting the contradictory older material-evaluation description and reproducing via mw-test --full, since automatic selection passed pytest-only flags to Cargo.
The existing 34 sverif tests pass. The D6.3 audit accepted any mention of f32 as a rule, so I strengthened it to require both types and caller choice, and am checking the resulting failure before completing the missing descriptions.
