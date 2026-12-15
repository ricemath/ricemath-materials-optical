//! Scalar kernels. Each stack chunk holds at most 64 lane results.
use crate::{Error, Float};
const LANES: usize = 64;

pub(super) fn run<T: Float>(
    mut input: impl Iterator<Item = Result<T, Error>>,
    out: &mut [Result<T, Error>],
) {
    for out in out.chunks_mut(LANES) {
        let mut lanes = [Ok(T::ZERO); LANES];
        for (lane, result) in lanes.iter_mut().zip(input.by_ref().take(LANES)) {
            *lane = result;
        }
        out.iter_mut()
            .zip(lanes)
            .for_each(|(dest, result)| *dest = result);
    }
}
