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
