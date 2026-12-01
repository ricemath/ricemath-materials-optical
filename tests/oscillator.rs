//! Oscillator replay tests (routes O, X and P) and permittivity properties.

mod common;

use common::Out;
use ricemath_materials_optical::oscillator::{drude, drude_lorentz, lorentz};
use ricemath_materials_optical::{Error, Float};

fn d<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    drude(a[0], a[1], a[2], a[3]).map(common::pair)
}

fn l<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    lorentz(a[0], a[1], &common::rows_of::<T, 3>(&a[2..])).map(common::pair)
}

fn dl<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    // The invalid-slice fixture has a trailing partial row after a NaN resonance.
    // Pad only the adapter's row layout so the API can validate that NaN itself.
    let mut flat = a[4..].to_vec();
    flat.resize(flat.len().next_multiple_of(3), T::ZERO);
    drude_lorentz(a[0], a[1], a[2], a[3], &common::rows_of::<T, 3>(&flat)).map(common::pair)
}

#[test]
fn drude_replays() {
    assert_eq!(common::replay::<f64, _>("drude", d).counts(), (24, 12, 12));
    assert_eq!(common::replay::<f32, _>("drude", d).counts(), (24, 12, 12));
}

#[test]
fn lorentz_replays() {
    assert_eq!(
        common::replay::<f64, _>("lorentz", l).counts(),
        (22, 10, 12)
    );
    assert_eq!(
        common::replay::<f32, _>("lorentz", l).counts(),
        (22, 11, 11)
    );
}

#[test]
fn drude_lorentz_replays() {
    assert_eq!(
        common::replay::<f64, _>("drude_lorentz", dl).counts(),
        (25, 15, 10)
    );
    assert_eq!(
        common::replay::<f32, _>("drude_lorentz", dl).counts(),
        (25, 15, 10)
    );
}

fn absorbing_rows<T: Float>() {
    for row in common::rows::<T>()
        .into_iter()
        .filter(|r| r.error.is_none())
    {
        let call = match row.function.as_str() {
            "drude" => d::<T>,
            "lorentz" => l::<T>,
            "drude_lorentz" => dl::<T>,
            _ => continue,
        };
        let offset = match row.function.as_str() {
            "lorentz" => 2,
            "drude_lorentz" => 4,
            _ => row.args.len(),
        };
        if row.args[offset..].chunks_exact(3).any(|r| r[0] < 0.0) {
            continue;
        }
        let args: Vec<T> = row.args.iter().map(|&v| T::from_f64(v)).collect();
        let Out::Values(parts) = call(&args, "").unwrap() else {
            panic!("expected complex value");
        };
        assert!(parts[1] >= T::ZERO, "{}: {}", row.function, row.text);
    }
}

/// Given value rows with nonnegative strengths, when evaluated, then absorption is nonnegative.
#[test]
fn fixture_values_are_absorbing() {
    absorbing_rows::<f64>();
    absorbing_rows::<f32>();
}

fn model_properties<T: Float>() {
    let n = T::from_f64;
    for omega in [0.125, 0.5, 1.0, 2.0, 8.0].map(n) {
        let real = drude(omega, n(2.0), n(3.0), T::ZERO).unwrap();
        assert!(real.im.abs() <= T::ZERO);
        for f0 in [0.0, 0.25, 0.7, 1.0, 2.0].map(n) {
            for gamma in [0.0, 0.125, 2.0].map(n) {
                let a = drude_lorentz(omega, n(3.0), f0, gamma, &[]).unwrap();
                let b = drude(omega, T::ONE, n(3.0) * f0.sqrt(), gamma).unwrap();
                let scale = T::ONE + a.abs() + b.abs();
                let bound = n(8.0) * T::EPSILON * scale;
                assert!((a.re - b.re).abs() <= bound);
                assert!((a.im - b.im).abs() <= bound);
            }
        }
    }
    for strength in [0.0, 1.0, -1.0].map(n) {
        assert!(matches!(
            lorentz(T::ONE, T::ONE, &[[strength, T::ONE, T::ZERO]]),
            Err(Error::NoValue { .. })
        ));
    }
}

/// Given test numbers, when damping vanishes or oscillators are absent, then the
/// real Drude and reduced Drude-Lorentz identities hold; an undamped pole has no value.
#[test]
fn limiting_models_and_poles() {
    model_properties::<f64>();
    model_properties::<f32>();
}
