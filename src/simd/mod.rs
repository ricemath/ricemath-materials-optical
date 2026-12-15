//! SIMD kernels behind the feature `simd`. The scalar functions are the definition: a lane gives
//! the bits of the scalar function (no fused multiply-add, same operation order).
use crate::Float;
use core::sync::atomic::{AtomicBool, Ordering};
#[cfg(target_arch = "aarch64")]
mod aarch64;
#[cfg(target_arch = "x86_64")]
mod x86_64;
#[cfg(target_arch = "aarch64")]
use aarch64 as arch;
#[cfg(target_arch = "x86_64")]
use x86_64 as arch;

static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

/// Test hook: `true` makes every batch call use the scalar kernel.
pub(crate) fn force_scalar(on: bool) {
    FORCE_SCALAR.store(on, Ordering::Relaxed);
}

/// Whether a SIMD kernel runs now (supported processor, not forced to scalar).
pub(crate) fn active() -> bool {
    !FORCE_SCALAR.load(Ordering::Relaxed) && detected()
}

#[cfg(target_arch = "x86_64")]
fn detected() -> bool {
    x86_64::detected()
}
#[cfg(target_arch = "aarch64")]
const fn detected() -> bool {
    true
}
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
const fn detected() -> bool {
    false
}

/// `out[i] = c * a[i] / b[i]` for equal lengths. Returns `false` and writes nothing useful when
/// no SIMD kernel is active.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn mul_div<T: Float>(c: T, a: &[T], b: &[T], out: &mut [T]) -> bool {
    active() && arch::mul_div(c, a, b, out)
}
/// `out[i] = c / b[i]` for equal lengths. Returns `false` when no SIMD kernel is active.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn div<T: Float>(c: T, b: &[T], out: &mut [T]) -> bool {
    active() && arch::div(c, b, out)
}
/// No kernel on this architecture yet.
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
pub(crate) const fn mul_div<T: Float>(_c: T, _a: &[T], _b: &[T], _out: &mut [T]) -> bool {
    false
}
/// No kernel on this architecture yet.
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
pub(crate) const fn div<T: Float>(_c: T, _b: &[T], _out: &mut [T]) -> bool {
    false
}
