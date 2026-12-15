I will inspect the repository plan and the merged SIMD implementation before changing code.
I will check AVX2 dispatch, scalar equivalence, and the restricted unsafe lint policy.
I will fix issues within the task scope and run focused Rust tests followed by the declared gate.
Focused SIMD batch and lint regressions pass; found no_std dispatch uses target flags and its test assumes std. Next: prove and fix scalar-only no_std dispatch, then rerun the gate.
Reproduced no_std dispatch failure with AVX2 build flags and Rust 1.85 SIMD compilation failure. Added fixes and gate coverage; requested scope clarification for the spec checker, which rejects the new control APIs.
