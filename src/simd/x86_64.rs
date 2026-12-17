//! AVX2 kernels (x86-64-v3): 4 lanes of `f64`, 8 of `f32`; the rest of a slice is scalar code
//! with the same operations. Only multiply and divide are used, so no fused operation occurs.
use crate::Float;
use core::arch::x86_64::{
    _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps, _mm256_mul_pd, _mm256_mul_ps,
    _mm256_set1_pd, _mm256_set1_ps, _mm256_storeu_pd, _mm256_storeu_ps,
};

/// Whether the processor runs AVX2 (run-time check with std, scalar without).
pub(super) fn detected() -> bool {
    #[cfg(feature = "std")]
    {
        std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(feature = "std"))]
    {
        false
    }
}

macro_rules! kernels {
    ($mul_div:ident, $div:ident, $t:ty, $n:literal, $load:ident, $store:ident, $set:ident,
     $mul:ident, $quot:ident) => {
        #[target_feature(enable = "avx2")]
        unsafe fn $mul_div(c: $t, a: &[$t], b: &[$t], out: &mut [$t]) {
            // Unsafe function pointers keep the intrinsic calls explicit on Rust 1.85 too.
            let set: unsafe fn($t) -> _ = $set;
            let mul: unsafe fn(_, _) -> _ = $mul;
            let quot: unsafe fn(_, _) -> _ = $quot;
            // SAFETY: the caller guarantees AVX2 support.
            let cv = unsafe { set(c) };
            let mut outs = out.chunks_exact_mut($n);
            let mut xs = a.chunks_exact($n);
            let mut ys = b.chunks_exact($n);
            for ((o, x), y) in (&mut outs).zip(&mut xs).zip(&mut ys) {
                // SAFETY: `x` holds exactly the lanes of one vector (chunks_exact).
                let xv = unsafe { $load(x.as_ptr()) };
                // SAFETY: `y` holds exactly the lanes of one vector (chunks_exact).
                let yv = unsafe { $load(y.as_ptr()) };
                // SAFETY: the caller guarantees AVX2 support.
                let product = unsafe { mul(cv, xv) };
                // SAFETY: the caller guarantees AVX2 support.
                let r = unsafe { quot(product, yv) };
                // SAFETY: `o` holds exactly the lanes of one vector (chunks_exact_mut).
                unsafe { $store(o.as_mut_ptr(), r) };
            }
            let tail = outs.into_remainder().iter_mut();
            for ((o, &x), &y) in tail.zip(xs.remainder()).zip(ys.remainder()) {
                *o = c * x / y;
            }
        }
        #[target_feature(enable = "avx2")]
        unsafe fn $div(c: $t, b: &[$t], out: &mut [$t]) {
            let set: unsafe fn($t) -> _ = $set;
            let quot: unsafe fn(_, _) -> _ = $quot;
            // SAFETY: the caller guarantees AVX2 support.
            let cv = unsafe { set(c) };
            let mut outs = out.chunks_exact_mut($n);
            let mut ys = b.chunks_exact($n);
            for (o, y) in (&mut outs).zip(&mut ys) {
                // SAFETY: `y` holds exactly the lanes of one vector (chunks_exact).
                let yv = unsafe { $load(y.as_ptr()) };
                // SAFETY: the caller guarantees AVX2 support.
                let r = unsafe { quot(cv, yv) };
                // SAFETY: `o` holds exactly the lanes of one vector (chunks_exact_mut).
                unsafe { $store(o.as_mut_ptr(), r) };
            }
            for (o, &y) in outs.into_remainder().iter_mut().zip(ys.remainder()) {
                *o = c / y;
            }
        }
    };
}
kernels!(
    mul_div_f64,
    div_f64,
    f64,
    4,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_set1_pd,
    _mm256_mul_pd,
    _mm256_div_pd
);
kernels!(
    mul_div_f32,
    div_f32,
    f32,
    8,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_set1_ps,
    _mm256_mul_ps,
    _mm256_div_ps
);

/// View a slice of `T` as a slice of `U`.
///
/// # Safety
/// `T` and `U` must be the same float type (same size, alignment and valid bit patterns).
unsafe fn view<T, U>(s: &[T]) -> &[U] {
    // SAFETY: the caller guarantees `T` and `U` are the same type in layout; the length is kept.
    unsafe { core::slice::from_raw_parts(s.as_ptr().cast::<U>(), s.len()) }
}
/// View a mutable slice of `T` as a mutable slice of `U`.
///
/// # Safety
/// Same as [`view`].
unsafe fn view_mut<T, U>(s: &mut [T]) -> &mut [U] {
    // SAFETY: the caller guarantees `T` and `U` are the same type in layout; the length is kept.
    unsafe { core::slice::from_raw_parts_mut(s.as_mut_ptr().cast::<U>(), s.len()) }
}

/// The float width of `T`: `Some(64)` for `f64`, `Some(32)` for `f32`. `Float` is sealed to these.
fn width<T: Float>() -> Option<u32> {
    match (size_of::<T>(), T::MANTISSA_DIGITS) {
        (8, 53) => Some(64),
        (4, 24) => Some(32),
        _ => None,
    }
}

macro_rules! entry {
    ($name:ident, ($($arg:ident),*), $c:ident, $f64:ident, $f32:ident) => {
        pub(super) fn $name<T: Float>($c: T, $($arg: &[T],)* out: &mut [T]) -> bool {
            if !detected() $(|| $arg.len() != out.len())* {
                return false;
            }
            match width::<T>() {
                Some(64) => {
                    // SAFETY: width 64 means `T` is `f64`.
                    let ($($arg,)*) = ($(unsafe { view::<T, f64>($arg) },)*);
                    // SAFETY: width 64 means `T` is `f64`.
                    let out = unsafe { view_mut::<T, f64>(out) };
                    // SAFETY: width 64 means `T` is `f64`.
                    let Some(&c) = (unsafe { view::<T, f64>(core::slice::from_ref(&$c)) }).first()
                    else {
                        return false;
                    };
                    // SAFETY: `detected()` returned true, so the processor runs AVX2.
                    unsafe { $f64(c, $($arg,)* out) };
                    true
                }
                Some(32) => {
                    // SAFETY: width 32 means `T` is `f32`.
                    let ($($arg,)*) = ($(unsafe { view::<T, f32>($arg) },)*);
                    // SAFETY: width 32 means `T` is `f32`.
                    let out = unsafe { view_mut::<T, f32>(out) };
                    // SAFETY: width 32 means `T` is `f32`.
                    let Some(&c) = (unsafe { view::<T, f32>(core::slice::from_ref(&$c)) }).first()
                    else {
                        return false;
                    };
                    // SAFETY: `detected()` returned true, so the processor runs AVX2.
                    unsafe { $f32(c, $($arg,)* out) };
                    true
                }
                _ => false,
            }
        }
    };
}
entry!(mul_div, (a, b), c, mul_div_f64, mul_div_f32);
entry!(div, (b), c, div_f64, div_f32);
