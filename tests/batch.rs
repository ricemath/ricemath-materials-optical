//! Scalar bit parity, independent fixture replay and batch length faults.
mod common;

use ricemath_materials_optical::{
    BatchError, Error, Float, absorption_coefficient, absorption_coefficient_batch, batch_kernel,
    photon_energy_ev, photon_energy_ev_batch, wavelength_um, wavelength_um_batch,
};

type Unary<T> = fn(&[T], &mut [Result<T, Error>]) -> Result<(), BatchError>;
type Binary<T> = fn(&[T], &[T], &mut [Result<T, Error>]) -> Result<(), BatchError>;

fn bits<T: Float>(actual: Result<T, Error>, expected: Result<T, Error>) {
    match (actual, expected) {
        (Ok(a), Ok(b)) => assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits()),
        (a, b) => assert_eq!(a, b),
    }
}

fn unary<T: Float>(name: &str, batch: Unary<T>, scalar: fn(T) -> Result<T, Error>) {
    let report = common::replay::<T, _>(name, |a, _| {
        for len in [0, 1, 63, 64, 65, 200] {
            let mut out = vec![Ok(T::ZERO); len];
            let input: Vec<T> = (0..len)
                .map(|i| if i % 2 == 0 { a[0] } else { T::ONE })
                .collect();
            batch(&input, &mut out).unwrap();
            for (lane, input) in out.into_iter().zip(input) {
                bits(lane, scalar(input));
            }
        }
        let mut out = [Ok(T::ZERO)];
        batch(&a[..1], &mut out).unwrap();
        out[0].map(common::one)
    });
    let (rows, _, x_rows) = report.counts();
    assert!(rows > 0 && x_rows > 0);
    for len in [0, 1, 63, 64, 65, 200] {
        let mut input = vec![T::ONE; len];
        for bad in [f64::NAN, f64::INFINITY, -1.0] {
            if len > 0 {
                input[len / 2] = T::from_f64(bad);
            }
            let mut out = vec![Ok(T::ZERO); len];
            batch(&input, &mut out).unwrap();
            for (&x, y) in input.iter().zip(out) {
                bits(y, scalar(x));
            }
        }
        for wrong in [len + 1, len.saturating_sub(1)] {
            if wrong == len {
                continue;
            }
            let mut out = vec![Ok(T::ZERO); wrong];
            assert_eq!(
                batch(&input, &mut out),
                Err(BatchError {
                    name: "out",
                    expected: len,
                    actual: wrong
                })
            );
            assert!(out.iter().all(|v| v == &Ok(T::ZERO)));
        }
    }
}

fn binary<T: Float>(batch: Binary<T>) {
    let report = common::replay::<T, _>("absorption_coefficient", |a, _| {
        for len in [0, 1, 63, 64, 65, 200] {
            let mut out = vec![Ok(T::ZERO); len];
            batch(&vec![a[0]; len], &vec![a[1]; len], &mut out).unwrap();
            for lane in out {
                bits(lane, absorption_coefficient(a[0], a[1]));
            }
        }
        let mut out = [Ok(T::ZERO)];
        batch(&a[..1], &a[1..2], &mut out).unwrap();
        out[0].map(common::one)
    });
    let (rows, _, x_rows) = report.counts();
    assert!(rows > 0 && x_rows > 0);
    for len in [0, 1, 63, 64, 65, 200] {
        for arg in 0..2 {
            for bad in [f64::NAN, f64::INFINITY, -1.0] {
                let mut inputs = [vec![T::ONE; len], vec![T::ONE; len]];
                if len > 0 {
                    inputs[arg][len / 2] = T::from_f64(bad);
                }
                let mut out = vec![Ok(T::ZERO); len];
                batch(&inputs[0], &inputs[1], &mut out).unwrap();
                for i in 0..len {
                    bits(out[i], absorption_coefficient(inputs[0][i], inputs[1][i]));
                }
            }
        }
        for wrong in [len + 1, len.saturating_sub(1)] {
            if wrong == len {
                continue;
            }
            let input = vec![T::ONE; len];
            let other = vec![T::ONE; wrong];
            let mut out = vec![Ok(T::ZERO); len];
            assert_eq!(
                batch(&input, &other, &mut out),
                Err(BatchError {
                    name: "lambda",
                    expected: len,
                    actual: wrong
                })
            );
            assert!(out.iter().all(|v| v == &Ok(T::ZERO)));
            let mut out = vec![Ok(T::ZERO); wrong];
            assert_eq!(
                batch(&input, &input, &mut out),
                Err(BatchError {
                    name: "out",
                    expected: len,
                    actual: wrong
                })
            );
            assert!(out.iter().all(|v| v == &Ok(T::ZERO)));
        }
    }
}

#[test]
fn fixture_bits_lengths_and_isolated_errors() {
    assert_eq!(batch_kernel(), "scalar");
    unary::<f64>("photon_energy_ev", photon_energy_ev_batch, photon_energy_ev);
    unary::<f32>("photon_energy_ev", photon_energy_ev_batch, photon_energy_ev);
    unary::<f64>("wavelength_um", wavelength_um_batch, wavelength_um);
    unary::<f32>("wavelength_um", wavelength_um_batch, wavelength_um);
    binary::<f64>(absorption_coefficient_batch);
    binary::<f32>(absorption_coefficient_batch);
}
