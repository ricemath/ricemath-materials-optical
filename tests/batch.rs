//! Batch fixture replays and lane isolation (routes O, X and P).
mod common;
use ricemath_materials_optical::{
    BatchError, Error, Float, absorption_coefficient, absorption_coefficient_batch, batch_kernel,
    photon_energy_ev, photon_energy_ev_batch,
};

trait Bits: Float {
    fn bits(self) -> u64;
}
impl Bits for f64 {
    fn bits(self) -> u64 {
        self.to_bits()
    }
}
impl Bits for f32 {
    fn bits(self) -> u64 {
        u64::from(self.to_bits())
    }
}
fn same<T: Bits>(actual: Result<T, Error>, expected: Result<T, Error>) {
    match (actual, expected) {
        (Ok(a), Ok(b)) => assert_eq!(a.bits(), b.bits()),
        (Err(a), Err(b)) => assert_eq!(a, b),
        other => panic!("different lane results: {other:?}"),
    }
}
fn fixtures<T: Bits>() {
    for name in ["absorption_coefficient", "photon_energy_ev"] {
        let counts = common::replay::<T, _>(name, |a, _| {
            let mut result = Ok(T::ZERO);
            for count in [0, 1, 63, 64, 65, 200] {
                let input = vec![a[0]; count];
                let mut out = vec![Ok(T::ZERO); count];
                let expected = if name == "absorption_coefficient" {
                    absorption_coefficient_batch(&input, &vec![a[1]; count], &mut out).unwrap();
                    absorption_coefficient(a[0], a[1])
                } else {
                    photon_energy_ev_batch(&input, &mut out).unwrap();
                    photon_energy_ev(a[0])
                };
                for lane in out {
                    same(lane, expected);
                    result = lane;
                }
            }
            result.map(common::one)
        })
        .counts();
        assert!(counts.0 > 0 && counts.1 > 0 && counts.2 > 0);
    }
}
// Given fixture rows, when either float type runs, then scalar bits/errors and O/X agree.
#[test]
fn fixture_lanes_match_scalar_bits_and_oracles() {
    fixtures::<f64>();
    fixtures::<f32>();
}
fn isolated<T: Bits>() {
    for bad in [f64::NAN, f64::INFINITY, -1.0, 0.0] {
        for lane in [0, 63, 64, 65, 199] {
            let mut input = [T::ONE; 200];
            input[lane] = T::from_f64(bad);
            let mut out = [Ok(T::ZERO); 200];
            photon_energy_ev_batch(&input, &mut out).unwrap();
            for (&x, &result) in input.iter().zip(&out) {
                same(result, photon_energy_ev(x));
            }
            for (first, second) in [(&input, &[T::ONE; 200]), (&[T::ONE; 200], &input)] {
                absorption_coefficient_batch(first, second, &mut out).unwrap();
                for ((&a, &b), &result) in first.iter().zip(second).zip(&out) {
                    same(result, absorption_coefficient(a, b));
                }
            }
        }
    }
}
// Given one bad lane, when run, then its scalar error does not affect its neighbors.
#[test]
fn exceptional_lane_is_isolated() {
    isolated::<f64>();
    isolated::<f32>();
}
fn lengths<T: Float>() {
    for count in [0, 1, 63, 64, 65, 200] {
        let input = vec![T::ONE; count];
        for actual in [count + 1, count.saturating_sub(1)] {
            if actual == count {
                continue;
            }
            let expected = |name| {
                Err(BatchError::LengthMismatch {
                    name,
                    expected: count,
                    actual,
                })
            };
            let mut out = vec![Ok(-T::ONE); count];
            let saved = out.clone();
            assert_eq!(
                absorption_coefficient_batch(&input, &vec![T::ONE; actual], &mut out),
                expected("lambda")
            );
            assert_eq!(out, saved);
            let mut out = vec![Ok(-T::ONE); actual];
            let saved = out.clone();
            assert_eq!(
                absorption_coefficient_batch(&input, &input, &mut out),
                expected("out")
            );
            assert_eq!(out, saved);
            assert_eq!(photon_energy_ev_batch(&input, &mut out), expected("out"));
            assert_eq!(out, saved);
        }
    }
    assert_eq!(batch_kernel(), "scalar");
}
// Given each mismatched slice, when run, then the typed error leaves the output untouched.
#[test]
fn length_errors_write_nothing() {
    lengths::<f64>();
    lengths::<f32>();
}
