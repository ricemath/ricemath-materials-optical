//! Scalar kernels. Each chunk has at most 64 lanes and needs no scratch storage.

use crate::{Error, Float};

pub(super) fn unary<T: Float>(
    input: &[T],
    out: &mut [Result<T, Error>],
    scalar: impl Fn(T) -> Result<T, Error>,
) {
    for (input, out) in input.chunks(64).zip(out.chunks_mut(64)) {
        for (&value, slot) in input.iter().zip(out) {
            *slot = scalar(value);
        }
    }
}

pub(super) fn binary<T: Float>(
    first: &[T],
    second: &[T],
    out: &mut [Result<T, Error>],
    scalar: impl Fn(T, T) -> Result<T, Error>,
) {
    for ((first, second), out) in first
        .chunks(64)
        .zip(second.chunks(64))
        .zip(out.chunks_mut(64))
    {
        for ((&a, &b), slot) in first.iter().zip(second).zip(out) {
            *slot = scalar(a, b);
        }
    }
}
