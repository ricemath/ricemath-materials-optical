//! Scalar kernels. Each stack chunk holds at most 64 lane results.
use crate::{Error, Float};
const LANES: usize = 64;

pub(super) fn run<T: Float>(
    mut input: impl Iterator<Item = Result<T, Error>>,
    out: &mut [Result<T, Error>],
) {
    for out in out.chunks_mut(LANES) {
        let lanes: [_; LANES] = core::array::from_fn(|_| input.next().unwrap_or(Ok(T::ZERO)));
        out.iter_mut()
            .zip(lanes)
            .for_each(|(dest, result)| *dest = result);
    }
}

/// SIMD path of `absorption_coefficient_batch`; `false` when no SIMD kernel runs.
#[cfg(feature = "simd")]
pub(super) fn absorption_simd<T: Float>(
    k: &[T],
    lambda: &[T],
    out: &mut [Result<T, Error>],
) -> bool {
    let c = T::from_f64(4.0) * T::PI;
    let chunks = k.chunks(LANES).zip(lambda.chunks(LANES));
    for ((k, lambda), out) in chunks.zip(out.chunks_mut(LANES)) {
        let mut values = [T::ZERO; LANES];
        let Some(values) = values.get_mut(..out.len()) else {
            return false;
        };
        if !crate::simd::mul_div(c, k, lambda, values) {
            return false;
        }
        for (((dest, &k), &l), &v) in out.iter_mut().zip(k).zip(lambda).zip(values.iter()) {
            let fast = k.is_finite() && k >= T::ZERO && l.is_finite() && l > T::ZERO;
            *dest = if fast && v.is_finite() {
                Ok(v)
            } else {
                crate::absorption_coefficient(k, l)
            };
        }
    }
    true
}

/// SIMD path of `photon_energy_ev_batch`; `false` when no SIMD kernel runs.
#[cfg(feature = "simd")]
pub(super) fn energy_simd<T: Float>(lambda: &[T], out: &mut [Result<T, Error>]) -> bool {
    let Ok(hc) = crate::photon_energy_ev(T::ONE) else {
        return false;
    };
    for (lambda, out) in lambda.chunks(LANES).zip(out.chunks_mut(LANES)) {
        let mut values = [T::ZERO; LANES];
        let Some(values) = values.get_mut(..out.len()) else {
            return false;
        };
        if !crate::simd::div(hc, lambda, values) {
            return false;
        }
        for ((dest, &l), &v) in out.iter_mut().zip(lambda).zip(values.iter()) {
            *dest = if l.is_finite() && l > T::ZERO && v.is_finite() {
                Ok(v)
            } else {
                crate::photon_energy_ev(l)
            };
        }
    }
    true
}

/// Without the feature `simd` there is no SIMD path.
#[cfg(not(feature = "simd"))]
pub(super) const fn absorption_simd<T: Float>(
    _k: &[T],
    _lambda: &[T],
    _out: &mut [Result<T, Error>],
) -> bool {
    false
}

/// Without the feature `simd` there is no SIMD path.
#[cfg(not(feature = "simd"))]
pub(super) const fn energy_simd<T: Float>(_lambda: &[T], _out: &mut [Result<T, Error>]) -> bool {
    false
}
