//! Replay tests (routes O and X) and model properties (route P) for formulas 3 and 4.

mod common;

use common::Out;
use ricemath_materials_optical::polynomial::{formula4, polynomial};
use ricemath_materials_optical::{Error, Float};

fn poly<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    polynomial(a[0], a[1], &common::rows_of::<T, 2>(&a[2..])).map(common::one)
}

fn general<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    let c: [T; 17] = core::array::from_fn(|i| a[1 + i]);
    formula4(a[0], &c).map(common::one)
}

#[test]
fn polynomial_replays() {
    assert_eq!(
        common::replay::<f64, _>("polynomial", poly).counts(),
        (19, 9, 10)
    );
    assert_eq!(
        common::replay::<f32, _>("polynomial", poly).counts(),
        (19, 9, 10)
    );
}

#[test]
fn formula4_replays() {
    assert_eq!(
        common::replay::<f64, _>("formula4", general).counts(),
        (20, 8, 12)
    );
    assert_eq!(
        common::replay::<f32, _>("formula4", general).counts(),
        (20, 9, 11)
    );
}

fn constant_and_power_properties<T: Float>() {
    let mut c = [T::ZERO; 17];
    c[0] = T::from_f64(2.25);
    let pairs =
        [[0.3, -2.0], [-0.05, 0.5], [0.02, 2.0], [0.001, 4.0]].map(|row| row.map(T::from_f64));
    for wavelength in [0.5, 1.0, 2.0, 4.0] {
        let lambda = T::from_f64(wavelength);
        let n = formula4(lambda, &c).unwrap();
        assert_eq!(n.to_f64().to_bits(), 1.5_f64.to_bits());
    }
    for (out, &value) in c[9..].iter_mut().zip(pairs.iter().flatten()) {
        *out = value;
    }
    for wavelength in [0.5, 1.0, 2.0, 4.0] {
        let lambda = T::from_f64(wavelength);
        let n = formula4(lambda, &c).unwrap();
        let p = polynomial(lambda, c[0], &pairs).unwrap();
        assert!((n - p).abs() <= T::from_f64(8.0) * T::EPSILON * p);
    }
}

#[test]
fn constant_and_power_terms_reduce_in_both_types() {
    constant_and_power_properties::<f64>();
    constant_and_power_properties::<f32>();
}

fn zero_term_properties<T: Float>() {
    let mut c = [T::ZERO; 17];
    c[0] = T::from_f64(2.25);
    c[3] = T::TWO;
    c[4] = T::TWO;
    c[7] = T::TWO;
    c[8] = T::TWO;
    // Both rational terms are at a pole, but both coefficients are zero.
    assert_eq!(
        formula4(T::TWO, &c).unwrap().to_f64().to_bits(),
        1.5_f64.to_bits()
    );
    c[1] = T::ONE;
    assert!(matches!(formula4(T::TWO, &c), Err(Error::NoValue { .. })));
    c[1] = T::ZERO;
    c[5] = T::ONE;
    assert!(matches!(formula4(T::TWO, &c), Err(Error::NoValue { .. })));
    c[5] = T::ZERO;
    for i in [2, 6, 10, 12, 14, 16] {
        c[i] = T::MAX;
    }
    assert!(formula4(T::TWO, &c).is_ok());
    assert!(polynomial(T::TWO, c[0], &[[T::ZERO, T::MAX]]).is_ok());
}

#[test]
fn zero_coefficients_skip_poles_and_overflowing_powers() {
    zero_term_properties::<f64>();
    zero_term_properties::<f32>();
}

fn invalid_squares<T: Float>() {
    for a in [T::ZERO, -T::ONE] {
        assert!(matches!(
            polynomial(T::ONE, a, &[]),
            Err(Error::NoValue { .. })
        ));
        let mut c = [T::ZERO; 17];
        c[0] = a;
        assert!(matches!(formula4(T::ONE, &c), Err(Error::NoValue { .. })));
    }
    assert!(matches!(
        polynomial(T::TWO, T::ONE, &[[T::ONE, T::MAX]]),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn nonpositive_and_overflowing_squares_have_no_value() {
    invalid_squares::<f64>();
    invalid_squares::<f32>();
}

#[test]
fn validation_precedes_calculation_in_signature_order() {
    assert!(matches!(
        polynomial(f64::NAN, f64::NAN, &[[f64::NAN, 0.0]]),
        Err(Error::InvalidInput { name: "lambda", .. })
    ));
    assert!(matches!(
        polynomial(1.0, f64::NAN, &[[f64::NAN, 0.0]]),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert!(matches!(
        polynomial(2.0, 1.0, &[[1.0, f64::MAX], [0.0, f64::NAN]]),
        Err(Error::InvalidInput { name: "terms", .. })
    ));
    let mut c = [0.0; 17];
    c[1] = 1.0;
    c[3] = 1.0;
    c[4] = 2.0;
    c[16] = f64::NAN;
    assert!(matches!(
        formula4(f64::NAN, &c),
        Err(Error::InvalidInput { name: "lambda", .. })
    ));
    // The pole must not hide an invalid coefficient, even in a skipped term.
    assert!(matches!(
        formula4(1.0, &c),
        Err(Error::InvalidInput { name: "c", .. })
    ));
    c[16] = 0.0;
    c[7] = -1.0;
    assert!(matches!(
        formula4(1.0, &c),
        Err(Error::InvalidInput { name: "c", .. })
    ));
}
