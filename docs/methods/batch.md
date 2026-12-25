# Methods: batch

## batch_kernel

Calculates: the name of the kernel that the batch functions use now: "scalar", "neon" or "avx2".

Steps the code does: with the `simd` feature, it asks `crate::simd::active()`. When that is false it returns "scalar". Otherwise it returns "neon" on target arch aarch64 and "avx2" on any other target. Without the `simd` feature the function is a `const fn` that returns "scalar".

Range and errors: no argument, no error.

Source: a definition of this library; it reads one state.

## batch_force_scalar

Calculates: nothing. It sets the switch `crate::simd::force_scalar(on)`: `true` makes the batch functions use the scalar kernel, `false` lets them use the processor kernel again.

Steps the code does: one call to `crate::simd::force_scalar(on)`.

Range and errors: any bool, no error.

Source: a definition of this library.
