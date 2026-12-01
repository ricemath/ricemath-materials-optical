Implement the Brendel-Bormann row within its module, Rust tests, and spec.
Read the plan, provenance, and shared API before writing the numerical method.
Start with failing replay/property tests, then implement and validate both float types.
Run the project gate and record any unresolved fixture or environment failures.
Replay/property tests failed on the missing public item; implemented a shifted Gaussian integral and large-argument continued fraction, now checking fixtures and private identities.
All property and private-helper tests pass. Replay is blocked by three protected fixture rows containing five oscillator fields instead of four; investigating without changing fixture or shared decoder.
Gate passes fixture hashes, specs, formatting, clippy, and lint checks, then fails on the malformed fixture error rows. Added separate direct O/X value-row checks and signature-order/overflow tests to validate implementation despite that blocker.
