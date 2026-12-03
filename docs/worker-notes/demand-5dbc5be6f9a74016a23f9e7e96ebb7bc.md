I will compare the current lint standard with the work packet and preserve existing numerical behavior.
I will fix missing checks and gate steps within the authorized lint task scope.
I will verify the checker self-tests and run tools/gate.sh, keeping Cargo.lock and fixtures unchanged.
The prescribed configuration and gate steps already exist; the attribute scanner treats reason strings as syntax. Added Rust regression tests before fixing that parser.
