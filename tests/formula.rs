//! Formula dispatch replay (routes O and X) and bitwise properties (route P).

mod common;

use common::Out;
use ricemath_materials_optical::formula::evaluate;
use ricemath_materials_optical::sellmeier::sellmeier;
use ricemath_materials_optical::{Error, Float};

fn dispatch<T: Float>(a: &[T], s: &str) -> Result<Out<T>, Error> {
    let formula = u8::try_from(common::index(s)).unwrap();
    evaluate(formula, &a[2..], a[1]).map(common::one)
}

#[test]
fn evaluate_replays() {
    assert_eq!(
        common::replay::<f64, _>("evaluate", dispatch).counts(),
        (18, 6, 12)
    );
    assert_eq!(
        common::replay::<f32, _>("evaluate", dispatch).counts(),
        (18, 6, 12)
    );
}

fn properties<T: Float>() {
    // Test numbers: exercise every formula with finite values away from poles.
    for formula in 1..=9 {
        let short = [T::from_f64(0.25), T::from_f64(0.125)];
        let mut padded = [T::ZERO; 17];
        padded[..short.len()].copy_from_slice(&short);
        for lambda in [0.75, 1.5, 3.0].map(T::from_f64) {
            let a = evaluate(formula, &short, lambda).unwrap();
            let b = evaluate(formula, &padded, lambda).unwrap();
            assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
        }
    }
    let a = T::from_f64(0.25);
    let terms = [
        [T::from_f64(0.5), T::from_f64(0.125)],
        [T::from_f64(0.25), T::from_f64(0.25)],
    ];
    for lambda in [0.75, 1.5, 3.0].map(T::from_f64) {
        let coefficients = [a, terms[0][0], terms[0][1], terms[1][0], terms[1][1]];
        let with_zero = [
            a,
            T::ZERO,
            lambda,
            terms[0][0],
            terms[0][1],
            terms[1][0],
            terms[1][1],
        ];
        let n = evaluate(1, &coefficients, lambda).unwrap();
        assert_eq!(
            n.to_f64().to_bits(),
            evaluate(1, &with_zero, lambda).unwrap().to_f64().to_bits()
        );
        assert_eq!(
            n.to_f64().to_bits(),
            sellmeier(lambda, a, &terms).unwrap().to_f64().to_bits()
        );
    }
}

#[test]
fn dispatch_properties_both_precisions() {
    properties::<f64>();
    properties::<f32>();
}

#[test]
fn validation_order_and_model_errors() {
    for formula in [0, 10, u8::MAX] {
        assert!(matches!(
            evaluate(formula, &[f64::NAN; 18], f64::NAN),
            Err(Error::InvalidInput {
                name: "formula",
                ..
            })
        ));
    }
    assert!(matches!(
        evaluate(1, &[0.0; 18], f64::NAN),
        Err(Error::InvalidInput {
            name: "coefficients",
            ..
        })
    ));
    assert_eq!(
        evaluate(1, &[f64::NAN], f64::NAN),
        sellmeier(f64::NAN, f64::NAN, &[])
    );
    assert_eq!(evaluate(1, &[f64::NAN], 1.0), sellmeier(1.0, f64::NAN, &[]));
    assert_eq!(
        evaluate(1, &[0.0, 1.0, -1.0], 1.0),
        sellmeier(1.0, 0.0, &[[1.0, -1.0]])
    );
    assert_eq!(
        evaluate(1, &[0.0, 1.0, 1.0], 1.0),
        sellmeier(1.0, 0.0, &[[1.0, 1.0]])
    );
}
