//! Replay routes O and X, and route P properties of Gaussian-broadened oscillators.
mod common;

use common::Out;
use ricemath_materials_optical::brendel_bormann::brendel_bormann;
use ricemath_materials_optical::{Complex, Error, Float};

fn model<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    brendel_bormann(a[0], a[1], a[2], a[3], &common::rows_of::<T, 4>(&a[4..])).map(common::pair)
}

#[test]
fn replay_f64() {
    assert_eq!(
        common::replay::<f64, _>("brendel_bormann", model).counts(),
        (28, 16, 12)
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        common::replay::<f32, _>("brendel_bormann", model).counts(),
        (28, 16, 12)
    );
}

fn passive<T: Float>() {
    for row in common::rows::<T>()
        .into_iter()
        .filter(|r| r.function == "brendel_bormann" && r.error.is_none())
    {
        let a: Vec<T> = row.args.iter().map(|&v| T::from_f64(v)).collect();
        let eps =
            brendel_bormann(a[0], a[1], a[2], a[3], &common::rows_of::<T, 4>(&a[4..])).unwrap();
        assert!(eps.im >= T::ZERO, "{}", row.text);
        // Check all representable value rows even if a malformed error row
        // prevents the shared replay helper from reaching its final report.
        for (i, part) in [eps.re, eps.im].into_iter().enumerate() {
            let bound = row.k * (T::EPSILON.to_f64() * row.scale[i] + T::MIN_POSITIVE.to_f64());
            let got = part.to_f64();
            assert!((got - row.o[i]).abs() <= bound, "{} output {i}", row.text);
            if let Some(x) = &row.x {
                assert!((got - x[i]).abs() <= bound + (x[i] - row.o[i]).abs());
            }
        }
    }
}

#[test]
fn value_rows_are_passive_and_match_oracles() {
    passive::<f64>();
    passive::<f32>();
}

fn drude_limit<T: Float>() {
    for omega in [0.3, 1.0, 3.0, 8.0].map(T::from_f64) {
        for gamma in [0.0, 0.1, 2.0].map(T::from_f64) {
            let wp = T::from_f64(2.5);
            let f = T::from_f64(0.7);
            let term = Complex::real(f * wp * wp) / Complex::new(omega * omega, omega * gamma);
            let want = Complex::real(T::ONE) - term;
            let got = brendel_bormann(omega, wp, f, gamma, &[]).unwrap();
            assert!((got - want).abs() <= T::from_f64(8.0) * T::EPSILON * (T::ONE + term.abs()));
        }
    }
}

#[test]
fn no_oscillators_equals_drude() {
    drude_limit::<f64>();
    drude_limit::<f32>();
}

#[test]
fn narrow_gaussian_equals_lorentz() {
    for omega in [0.3_f64, 1.0, 2.0, 3.0, 8.0] {
        let term = Complex::real(0.7 * 2.5 * 2.5)
            / Complex::new((2.0 - omega) * (2.0 + omega), -omega * 0.1);
        let got = brendel_bormann(omega, 2.5, 0.0, 0.0, &[[0.7, 2.0, 0.1, 1e-6]]).unwrap();
        assert!((got - Complex::real(1.0) - term).abs() <= 1e-6 * term.abs());
    }
}

#[test]
fn validation_precedes_computation() {
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        assert!(matches!(
            brendel_bormann(0.0, bad, bad, bad, &[[bad; 4]]),
            Err(Error::InvalidInput { name: "omega", .. })
        ));
    }
    for bad in [
        [0.0, 1.0, 0.1, 0.0],
        [0.0, -1.0, 0.1, 0.2],
        [f64::NAN, 1.0, 0.1, 0.2],
        [0.0, 1.0, -0.1, 0.2],
    ] {
        assert!(matches!(
            brendel_bormann(1.0, 0.0, 0.0, 0.0, &[bad]),
            Err(Error::InvalidInput {
                name: "oscillators",
                ..
            })
        ));
    }
    assert!(matches!(
        brendel_bormann(1.0, f64::MAX, 1.0, 0.0, &[]),
        Err(Error::NoValue { .. })
    ));
    let eps = brendel_bormann(1.0_f64, 1.0, 0.0, 0.0, &[[0.0, 1.0, 0.0, 0.1]]).unwrap();
    assert_eq!(eps.re.to_bits(), 1.0_f64.to_bits());
    assert_eq!(eps.im.to_bits(), 0);
}
