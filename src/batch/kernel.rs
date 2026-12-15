//! Scalar kernels. Each stack chunk holds at most 64 lane results.
use crate::{Error, Float};
const LANES: usize = 64;

pub(super) fn unary<T: Float>(
    input: &[T],
    out: &mut [Result<T, Error>],
    scalar: fn(T) -> Result<T, Error>,
) {
    for (input, out) in input.chunks(LANES).zip(out.chunks_mut(LANES)) {
        let mut lanes = [Ok(T::ZERO); LANES];
        for (&x, lane) in input.iter().zip(&mut lanes) {
            *lane = scalar(x);
        }
        for (dest, result) in out.iter_mut().zip(lanes) {
            *dest = result;
        }
    }
}

pub(super) fn binary<T: Float>(
    first: &[T],
    second: &[T],
    out: &mut [Result<T, Error>],
    scalar: fn(T, T) -> Result<T, Error>,
) {
    for ((first, second), out) in first
        .chunks(LANES)
        .zip(second.chunks(LANES))
        .zip(out.chunks_mut(LANES))
    {
        let mut lanes = [Ok(T::ZERO); LANES];
        for ((&a, &b), lane) in first.iter().zip(second).zip(&mut lanes) {
            *lane = scalar(a, b);
        }
        for (dest, result) in out.iter_mut().zip(lanes) {
            *dest = result;
        }
    }
}
