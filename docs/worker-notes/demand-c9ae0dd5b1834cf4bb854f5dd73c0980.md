Review existing polynomial derivative work against the packet.
Run focused Rust tests, repair numerical or coverage gaps, then run the project gate.
Keep changes within the task file set plus this required worker note.
Existing derivative implementation and generator found; missing replay/spec/data. Added regression for constant and linear powers at tiny wavelengths before fixing code.
Confirmed tiny-wavelength regression failed; guarded zero derivative factors and it now passes. Generated 66 rows per type; replay and central differences added; tightening replay counts and Python lint next.
Focused tests pass: 132 generated rows across f64/f32, base-bit replay, tiny powers, and central differences. Generator now skips zero coefficients in route X and includes all dependency versions; running full gate.
Full gate ended GATE GREEN, including no_std and microcontroller target. Removing formatting-only generator churn to keep additions below 400 lines, then repeat the gate.
