Added src/simd/aarch64.rs (NEON, vmulq/vdivq, no FMA), wired in mod.rs and batch_kernel ("neon").
Gate: qemu-aarch64, aarch64-linux-gnu-gcc, target in require loops; new clippy+qemu step; mjs and setup.sh updated.
Done: aarch64 clippy green, host batch test green, node prerequisites tests green. Not run here: qemu test (env-var command needs approval).
