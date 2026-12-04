# MATOPT-MATLAB-2 slice and buffer wrappers

Bind the 24 C functions that take slices or caller buffers through the existing MEX generator.
A slice is a real column vector (pointer plus length). A buffer is sized from docs/c-api.md, or grown once from the written count, and returned as a column.
Prove each wrapper with one valid Rust-bit result and one bad-length identifier in matlab/tests/test_shapes.m.
Keep --list-skipped empty, --check green, and tools/gate.sh ending GATE GREEN. Edit only the named MATLAB files and the generator.
Read part 1 generator and gateway. Skipped set is the 16 slice or buffer exports plus parse_formula, material, find, refractive_index, and the error_kind helper.
Next: extend kinds (slice, text, buffer, record), regenerate, and prove bits in test_shapes.m. error_kind stays a helper so the skip list is empty.
- 2026-12-04T19:17:30Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-00cffcaa0fac4860a941b26c688129dc.md.
- 2026-12-04T19:18:31Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-00cffcaa0fac4860a941b26c688129dc.md.
- 2026-12-04T19:19:33Z launcher: no commit for 60 s; 213 s elapsed. Files changed so far: docs/worker-notes/demand-00cffcaa0fac4860a941b26c688129dc.md.
- 2026-12-04T19:20:34Z launcher: no commit for 60 s; 274 s elapsed. Files changed so far: docs/worker-notes/demand-00cffcaa0fac4860a941b26c688129dc.md.
- 2026-12-04T19:21:37Z launcher: no commit for 60 s; 337 s elapsed. Files changed so far: docs/worker-notes/demand-00cffcaa0fac4860a941b26c688129dc.md.
- 2026-12-04T19:22:39Z launcher: no commit for 60 s; 399 s elapsed. Files changed so far: docs/worker-notes/demand-00cffcaa0fac4860a941b26c688129dc.md.
- 2026-12-04T19:23:40Z launcher: no commit for 60 s; 460 s elapsed. Files changed so far: docs/worker-notes/demand-00cffcaa0fac4860a941b26c688129dc.md.
- 2026-12-04T19:24:40Z launcher: no commit for 60 s; 520 s elapsed. Files changed so far: docs/worker-notes/demand-00cffcaa0fac4860a941b26c688129dc.md.
- 2026-12-04T19:25:41Z launcher: no commit for 60 s; 581 s elapsed. Files changed so far: docs/worker-notes/demand-00cffcaa0fac4860a941b26c688129dc.md.
- 2026-12-04T19:26:42Z launcher: no commit for 60 s; 642 s elapsed. Files changed so far: docs/worker-notes/demand-00cffcaa0fac4860a941b26c688129dc.md.
- 2026-12-04T19:27:43Z launcher: no commit for 60 s; 703 s elapsed. Files changed so far: docs/worker-notes/demand-00cffcaa0fac4860a941b26c688129dc.md.
- 2026-12-04T19:28:44Z launcher: no commit for 60 s; 765 s elapsed. Files changed so far: docs/worker-notes/demand-00cffcaa0fac4860a941b26c688129dc.md.
- 2026-12-04T19:30:46Z launcher: no commit for 60 s; 886 s elapsed. Files changed so far: docs/worker-notes/demand-00cffcaa0fac4860a941b26c688129dc.md.
