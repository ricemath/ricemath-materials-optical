# MATOPT-MATLAB-2 slice and buffer wrappers

Bind the 24 C functions that take slices or caller buffers through the existing MEX generator.
A slice is a real column vector (pointer plus length). A buffer is sized from docs/c-api.md, or grown once from the written count, and returned as a column.
Prove each wrapper with one valid Rust-bit result and one bad-length identifier in matlab/tests/test_shapes.m.
Keep --list-skipped empty, --check green, and tools/gate.sh ending GATE GREEN. Edit only the named MATLAB files and the generator.
