I will inspect the cited Rust 1.85 compiler failures and the gate setup, then make only the MSRV compatibility changes.
I will preserve public signatures and behavior, add the gated Rust 1.85 check, and run focused checks rather than the full gate because its median runtime exceeds the session budget.
I will verify the diff against the supplied base and keep this note updated as work proceeds.
