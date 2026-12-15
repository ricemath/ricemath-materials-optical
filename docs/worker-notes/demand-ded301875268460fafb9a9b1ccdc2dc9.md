I will inspect the merged batch API and its tests against the work packet.
I will preserve fixtures and scalar arithmetic, and fix only the batch API and gate inventories it requires.
I will run focused Rust tests first, then the declared project gate.
I will record failures and the remaining work here as I proceed.
The inherited batch contract passes in 0.04 s; the gate has passed fixture/spec/page checks. Added mixed-lane ordering and checker mapping regressions before refining the mapping.
