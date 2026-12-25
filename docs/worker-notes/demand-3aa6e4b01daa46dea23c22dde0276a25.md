Plan: change aunit = "*" to ^26.0.0 with comment in each alire.toml; add CHANGELOG line; run Ada test step of gate.
- gprls fails only because target/ada/lib is absent here (not from this change); gprbuild + run_tests pass 33/33
- last: changes committed; about 5 minutes left at this point
