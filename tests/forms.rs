//! Replay tests (routes O, X and P) and properties of the gas, retro and exotic models.

mod common;

use common::Out;
use ricemath_materials_optical::forms::{exotic, gas, retro};
use ricemath_materials_optical::{Error, Float};

fn gas_row<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    gas(a[0], a[1], &common::rows_of::<T, 2>(&a[2..])).map(common::one)
}

fn retro_row<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    let c: [T; 4] = core::array::from_fn(|i| a[1 + i]);
    retro(a[0], &c).map(common::one)
}

fn exotic_row<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    let c: [T; 6] = core::array::from_fn(|i| a[1 + i]);
    exotic(a[0], &c).map(common::one)
}

#[test]
fn gas_replays() {
    assert_eq!(
        common::replay::<f64, _>("gas", gas_row).counts(),
        (20, 9, 11)
    );
    assert_eq!(
        common::replay::<f32, _>("gas", gas_row).counts(),
        (20, 9, 11)
    );
}

#[test]
fn retro_replays() {
    assert_eq!(
        common::replay::<f64, _>("retro", retro_row).counts(),
        (18, 8, 10)
    );
    assert_eq!(
        common::replay::<f32, _>("retro", retro_row).counts(),
        (18, 8, 10)
    );
}

#[test]
fn exotic_replays() {
    assert_eq!(
        common::replay::<f64, _>("exotic", exotic_row).counts(),
        (18, 8, 10)
    );
    assert_eq!(
        common::replay::<f32, _>("exotic", exotic_row).counts(),
        (18, 7, 11)
    );
}

fn constant_models<T: Float>() {
    for lambda in [0.25, 0.5, 2.0, 8.0].map(T::from_f64) {
        for a in [-0.5, 0.0, 0.25, 2.0].map(T::from_f64) {
            let n = gas(lambda, a, &[]).unwrap();
            assert_eq!(n.to_f64().to_bits(), (T::ONE + a).to_f64().to_bits());
        }
        let n = retro(lambda, &[T::ZERO; 4]).unwrap();
        assert_eq!(n.to_f64().to_bits(), T::ONE.to_f64().to_bits());
        for r in [-0.25, 0.0, 0.25, 0.75].map(T::from_f64) {
            let n = retro(lambda, &[r, T::ZERO, T::ZERO, T::ZERO]).unwrap();
            let r = r.to_f64();
            let expected = ((1.0 + 2.0 * r) / (1.0 - r)).sqrt();
            assert!((n.to_f64() - expected).abs() <= 4.0 * T::EPSILON.to_f64() * expected);
        }
        for c1 in [0.25, 1.0, 2.0, 9.0].map(T::from_f64) {
            let c = [c1, T::ZERO, T::ZERO, T::ZERO, T::ZERO, T::ONE];
            let n = exotic(lambda, &c).unwrap();
            let expected = c1.to_f64().sqrt();
            assert!((n.to_f64() - expected).abs() <= 4.0 * T::EPSILON.to_f64() * expected);
        }
        assert!(matches!(
            retro(lambda, &[T::ONE, T::ZERO, T::ZERO, T::ZERO]),
            Err(Error::NoValue { .. })
        ));
    }
}

/// Route P: constant models reduce to their defining identities in both float types.
#[test]
fn constant_model_properties() {
    constant_models::<f64>();
    constant_models::<f32>();
}

/// Validation precedes arithmetic, and the first invalid argument names its parameter.
#[test]
fn input_checks_precede_poles() {
    assert!(matches!(
        gas(f64::NAN, f64::NAN, &[[f64::NAN, 1.0]]),
        Err(Error::InvalidInput { name: "lambda", .. })
    ));
    assert!(matches!(
        gas(1.0, f64::NAN, &[[f64::NAN, 1.0]]),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert!(matches!(
        gas(1.0, 0.0, &[[1.0, 1.0], [f64::NAN, 0.0]]),
        Err(Error::InvalidInput { name: "terms", .. })
    ));
    assert!(matches!(
        retro(f64::NAN, &[f64::NAN; 4]),
        Err(Error::InvalidInput { name: "lambda", .. })
    ));
    assert!(matches!(
        retro(1.0, &[0.0, 1.0, 1.0, f64::NAN]),
        Err(Error::InvalidInput { name: "c", .. })
    ));
    assert!(matches!(
        exotic(f64::NAN, &[f64::NAN; 6]),
        Err(Error::InvalidInput { name: "lambda", .. })
    ));
    assert!(matches!(
        exotic(1.0, &[1.0, 1.0, 1.0, 0.0, 0.0, f64::NAN]),
        Err(Error::InvalidInput { name: "c", .. })
    ));
}

/// Zero coefficients do not remove the poles specified by these three model contracts.
#[test]
fn zero_coefficients_at_poles_have_no_value() {
    assert!(matches!(
        gas(1.0_f64, 0.0, &[[0.0, 1.0]]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        retro(1.0_f64, &[0.0, 0.0, 1.0, 0.0]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        exotic(1.0_f64, &[1.0, 0.0, 1.0, 0.0, 0.0, 1.0]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        exotic(1.0_f64, &[1.0, 0.0, 0.0, 0.0, 1.0, 0.0]),
        Err(Error::NoValue { .. })
    ));
}
