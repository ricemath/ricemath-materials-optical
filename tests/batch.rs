//! Batch fixture replays and lane isolation (routes O, X and P).
mod common;
use ricemath_materials_optical::{
    BatchError, Error, Float, absorption_coefficient, absorption_coefficient_batch, batch_kernel,
    photon_energy_ev, photon_energy_ev_batch,
};
fn same<T: Float>(actual: Result<T, Error>, expected: Result<T, Error>) {
    // Widening f32 is exact and preserves signed zero; successful scalar values are finite.
    let bits = |x: T| x.to_f64().to_bits();
    assert_eq!(actual.map(bits), expected.map(bits));
}
fn lanes<T: Float>(name: &str, input: &[T], second: &[T]) -> Result<T, Error> {
    let mut out = vec![Ok(T::ZERO); input.len()];
    if name == "absorption_coefficient" {
        absorption_coefficient_batch(input, second, &mut out).unwrap();
    } else {
        photon_energy_ev_batch(input, &mut out).unwrap();
    }
    for (i, &lane) in out.iter().enumerate() {
        same(
            lane,
            if name == "absorption_coefficient" {
                absorption_coefficient(input[i], second[i])
            } else {
                photon_energy_ev(input[i])
            },
        );
    }
    out.last().copied().unwrap_or(Ok(T::ZERO))
}
fn suite<T: Float>() {
    for name in ["absorption_coefficient", "photon_energy_ev"] {
        let counts = common::replay::<T, _>(name, |a, _| {
            let mut result = Ok(T::ZERO);
            for count in [0, 1, 63, 64, 65, 200] {
                let input = vec![a[0]; count];
                let second = vec![a.get(1).copied().unwrap_or(T::ONE); count];
                result = lanes(name, &input, &second);
            }
            result.map(common::one)
        })
        .counts();
        assert!(counts.0 > 0 && counts.1 > 0 && counts.2 > 0);
    }
    for bad in [f64::NAN, f64::INFINITY, -1.0, 0.0] {
        for lane in [0, 63, 64, 65, 199] {
            let mut input = [T::ONE; 200];
            input[lane] = T::from_f64(bad);
            lanes("photon_energy_ev", &input, &[]).ok();
            for (first, second) in [(&input, &[T::ONE; 200]), (&[T::ONE; 200], &input)] {
                lanes("absorption_coefficient", first, second).ok();
            }
        }
    }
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
            assert_eq!(
                absorption_coefficient_batch(&input, &vec![T::ONE; actual], &mut out),
                expected("lambda")
            );
            assert!(out.iter().all(|x| *x == Ok(-T::ONE)));
            let mut out = vec![Ok(-T::ONE); actual];
            assert_eq!(
                absorption_coefficient_batch(&input, &input, &mut out),
                expected("out")
            );
            assert!(out.iter().all(|x| *x == Ok(-T::ONE)));
            assert_eq!(photon_energy_ev_batch(&input, &mut out), expected("out"));
            assert!(out.iter().all(|x| *x == Ok(-T::ONE)));
        }
    }
    for count in [0, 1, 63, 64, 65, 200] {
        let input: Vec<_> = (0..count)
            .map(|i| T::from_f64(f64::from(i) + 0.5))
            .collect();
        lanes("photon_energy_ev", &input, &[]).unwrap();
        lanes("absorption_coefficient", &input, &vec![T::ONE; input.len()]).unwrap();
    }
    assert_eq!(batch_kernel(), "scalar");
}
// Given fixtures, bad lanes, and mismatched lengths, when batched, then scalar bits/errors
// agree for both types, exceptional lanes stay isolated, and shape errors write nothing.
#[test]
fn batch_contract() {
    suite::<f64>();
    suite::<f32>();
}
