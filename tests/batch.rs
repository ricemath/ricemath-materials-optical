//! Batch fixture replays and lane isolation (routes O, X and P).
mod common;
use ricemath_materials_optical::{
    BatchError, Error, Float, absorption_coefficient, absorption_coefficient_batch as alpha,
    batch_kernel, photon_energy_ev, photon_energy_ev_batch as energy,
};
fn lanes<T: Float>(name: &str, input: &[T], second: &[T]) -> Result<T, Error> {
    let mut out = vec![Ok(T::ZERO); input.len()];
    if name == "absorption_coefficient" {
        alpha(input, second, &mut out).unwrap();
    } else {
        energy(input, &mut out).unwrap();
    }
    for (i, &lane) in out.iter().enumerate() {
        let scalar_lane = if name == "absorption_coefficient" {
            absorption_coefficient(input[i], second[i])
        } else {
            photon_energy_ev(input[i])
        };
        // Exact widening preserves f32 bits, including signed zero; successes are finite.
        let bits = |x: T| x.to_f64().to_bits();
        assert_eq!(lane.map(bits), scalar_lane.map(bits));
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
        for actual in (count.saturating_sub(1)..=count + 1).filter(|&n| n != count) {
            for (name, second_len, out_len) in [("lambda", actual, count), ("out", count, actual)] {
                let mismatch = Err(BatchError::LengthMismatch {
                    name,
                    expected: count,
                    actual,
                });
                let mut out = vec![Ok(-T::ONE); out_len];
                assert_eq!(alpha(&input, &vec![T::ONE; second_len], &mut out), mismatch);
                assert!(out.iter().all(|x| *x == Ok(-T::ONE)));
                if name == "out" {
                    assert_eq!(energy(&input, &mut out), mismatch);
                    assert!(out.iter().all(|x| *x == Ok(-T::ONE)));
                }
            }
        }
    }
    for count in [0, 1, 3, 4, 5, 7, 8, 9, 15, 16, 17, 63, 64, 65, 200] {
        let input: Vec<_> = (0..count)
            .map(|i| T::from_f64(f64::from(i) + 0.5))
            .collect();
        let second: Vec<_> = (0..count)
            .map(|i| T::from_f64(f64::from(i) + 1.25))
            .collect();
        lanes("photon_energy_ev", &input, &[]).unwrap();
        lanes("absorption_coefficient", &input, &second).unwrap();
    }
    for edge in [-0.0, 0.0, f64::MIN_POSITIVE, f64::MAX, 1e300, 1e-300] {
        let input = [T::from_f64(edge); 9];
        lanes("photon_energy_ev", &input, &[]).ok();
        lanes("absorption_coefficient", &input, &[T::from_f64(3.0); 9]).ok();
        lanes("absorption_coefficient", &[T::from_f64(3.0); 9], &input).ok();
    }
    // Native type limits exercise f32 subnormals as well as f64 subnormals.
    for edge in [T::MIN_POSITIVE * T::EPSILON, T::MIN_POSITIVE, T::MAX] {
        let input = [edge; 17];
        lanes("photon_energy_ev", &input, &[]).ok();
        lanes("absorption_coefficient", &input, &[T::ONE; 17]).ok();
        lanes("absorption_coefficient", &[T::ONE; 17], &input).ok();
    }
}
fn avx2() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        false
    }
}
// Given fixtures and bad lanes, when batched, then scalar bits/errors match and length errors write nothing.
#[test]
fn batch_contract() {
    // The run-time kernel: avx2 when the feature is on and the processor has AVX2.
    let expected = if cfg!(all(feature = "simd", target_arch = "aarch64")) {
        "neon"
    } else if cfg!(all(feature = "simd", feature = "std")) && avx2() {
        "avx2"
    } else {
        "scalar"
    };
    assert_eq!(batch_kernel(), expected);
    suite::<f64>();
    suite::<f32>();
    // Given the forced scalar kernel, when the suite runs with the feature, then it passes too.
    #[cfg(feature = "simd")]
    {
        ricemath_materials_optical::batch::batch_force_scalar(true);
        assert_eq!(batch_kernel(), "scalar");
        suite::<f64>();
        suite::<f32>();
        ricemath_materials_optical::batch::batch_force_scalar(false);
        assert_eq!(batch_kernel(), expected);
    }
}
