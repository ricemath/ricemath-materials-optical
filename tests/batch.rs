//! Fixture replay, scalar bit parity, isolated lane errors and atomic length faults.
mod common;
use ricemath_materials_optical::{
    BatchError, Error, Float, absorption_coefficient, absorption_coefficient_batch, batch_kernel,
    photon_energy_ev, photon_energy_ev_batch, wavelength_um, wavelength_um_batch,
};
type Lane<T> = Result<T, Error>;

fn bits<T: Float>(actual: Lane<T>, expected: Lane<T>) {
    match (actual, expected) {
        (Ok(a), Ok(b)) => assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits()),
        (a, b) => assert_eq!(a, b),
    }
}

fn check<T: Float>(
    name: &str,
    arity: usize,
    batch: impl Fn(&[T], &[T], &mut [Lane<T>]) -> Result<(), BatchError>,
    scalar: impl Fn(T, T) -> Lane<T>,
) {
    let report = common::replay::<T, _>(name, |a, _| {
        for len in [0, 1, 63, 64, 65, 200] {
            let mut out = vec![Ok(T::ZERO); len];
            batch(&vec![a[0]; len], &vec![a[arity - 1]; len], &mut out).unwrap();
            for lane in out {
                bits(lane, scalar(a[0], a[arity - 1]));
            }
        }
        let mut out = [Ok(T::ZERO)];
        batch(&a[..1], &a[arity - 1..arity], &mut out).unwrap();
        out[0].map(common::one)
    });
    let (rows, _, x_rows) = report.counts();
    assert!(rows > 0 && x_rows > 0);
    for len in [0, 1, 63, 64, 65, 200] {
        for arg in 0..arity {
            for bad in [f64::NAN, f64::INFINITY, -1.0] {
                let mut inputs = [vec![T::ONE; len], vec![T::ONE; len]];
                if len > 0 {
                    inputs[arg][len / 2] = T::from_f64(bad);
                }
                let mut out = vec![Ok(T::ZERO); len];
                batch(&inputs[0], &inputs[1], &mut out).unwrap();
                for i in 0..len {
                    bits(out[i], scalar(inputs[0][i], inputs[1][i]));
                }
            }
        }
        for wrong in [len + 1, len.saturating_sub(1)] {
            if wrong == len {
                continue;
            }
            for arg in 1..=arity {
                let input = vec![T::ONE; len];
                let other = vec![T::ONE; if arg < arity { wrong } else { len }];
                let mut out = vec![Ok(T::ZERO); if arg == arity { wrong } else { len }];
                assert_eq!(
                    batch(&input, &other, &mut out),
                    Err(BatchError {
                        name: if arg < arity { "lambda" } else { "out" },
                        expected: len,
                        actual: wrong,
                    })
                );
                assert!(out.iter().all(|v| v == &Ok(T::ZERO)));
            }
        }
    }
}

fn all<T: Float>() {
    check::<T>(
        "photon_energy_ev",
        1,
        |a, _, out| photon_energy_ev_batch(a, out),
        |a, _| photon_energy_ev(a),
    );
    check::<T>(
        "wavelength_um",
        1,
        |a, _, out| wavelength_um_batch(a, out),
        |a, _| wavelength_um(a),
    );
    check::<T>(
        "absorption_coefficient",
        2,
        absorption_coefficient_batch,
        absorption_coefficient,
    );
}

#[test]
fn fixture_bits_lengths_and_isolated_errors() {
    assert_eq!(batch_kernel(), "scalar");
    all::<f64>();
    all::<f32>();
}
