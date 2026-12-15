Port the optical and oscillator modules to the existing generic Ada API.
Read the repository plan and existing replay helpers before changing code.
Write replay tests first, preserve Rust input checks, and use Ada elementary functions.
Run focused Ada checks and the full project gate; record any remaining scope here.
Tests first: the Ada build failed because the optical package did not exist. Added the optical API and reusable scalar validation and complex-result checks; next format and run AUnit.
