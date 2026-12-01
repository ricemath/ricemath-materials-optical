//! Tests of the Cauchy, Conrady and Herzberger models: the replay of every fixture row
//! (routes O, X and P), the properties of route P and the input rules.

mod common;

use common::Out;
use ricemath_materials_optical::cauchy::{cauchy, conrady, herzberger};
use ricemath_materials_optical::{Error, Float};

fn fc<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    cauchy(a[0], a[1], &common::rows_of::<T, 2>(&a[2..])).map(common::one)
}

fn fk<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    conrady(a[0], a[1], a[2], a[3]).map(common::one)
}

fn fh<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    let c: [T; 6] = core::array::from_fn(|i| a[1 + i]);
    herzberger(a[0], &c).map(common::one)
}

#[test]
fn cauchy_replays() {
    let r = common::replay::<f64, _>("cauchy", fc);
    assert_eq!(r.counts(), (20, 10, 10));
    let r = common::replay::<f32, _>("cauchy", fc);
    assert_eq!(r.counts(), (20, 10, 10));
}

#[test]
fn conrady_replays() {
    let r = common::replay::<f64, _>("conrady", fk);
    assert_eq!(r.counts(), (20, 10, 10));
    let r = common::replay::<f32, _>("conrady", fk);
    assert_eq!(r.counts(), (20, 10, 10));
}

#[test]
fn herzberger_replays() {
    let r = common::replay::<f64, _>("herzberger", fh);
    assert_eq!(r.counts(), (21, 11, 10));
    let r = common::replay::<f32, _>("herzberger", fh);
    assert_eq!(r.counts(), (21, 11, 10));
}

/// Route P: a term with power 0 adds its coefficient exactly.
#[test]
fn cauchy_power_zero_adds_the_coefficient() {
    for lam in [1e-3_f64, 0.5, 1.0, 7.0] {
        let with = cauchy(lam, 1.5, &[[0.25, 0.0]]).unwrap();
        let sum = cauchy(lam, 1.5 + 0.25, &[]).unwrap();
        assert_eq!(with.to_bits(), sum.to_bits(), "{lam}");
    }
    let with = cauchy(0.5_f32, 1.5, &[[0.25, 0.0]]).unwrap();
    assert_eq!(with.to_bits(), 1.75_f32.to_bits());
}

/// Route P: the constant term alone is returned exactly.
#[test]
fn constants_are_exact() {
    for lam in [1e-3_f64, 0.5, 1.0, 7.0] {
        let k = conrady(lam, 1.5, 0.0, 0.0).unwrap();
        assert_eq!(k.to_bits(), 1.5_f64.to_bits(), "{lam}");
        let h = herzberger(lam, &[1.5, 0.0, 0.0, 0.0, 0.0, 0.0]).unwrap();
        assert_eq!(h.to_bits(), 1.5_f64.to_bits(), "{lam}");
    }
    let k = conrady(0.5_f32, 1.5, 0.0, 0.0).unwrap();
    assert_eq!(k.to_bits(), 1.5_f32.to_bits());
}

/// The wavelength of the `NoValue` fixture row: `lambda^2 = 0.028` in the type.
#[test]
fn herzberger_pole_has_no_value() {
    let c = [1.38_f64, 0.0072, -0.0001, -0.0002, 1e-6, -1e-8];
    let r = herzberger(0.167_332_164_887_050_88_f64, &c);
    assert!(matches!(r, Err(Error::NoValue { .. })), "{r:?}");
    let c = c.map(<f32 as Float>::from_f64);
    let lam = <f32 as Float>::from_f64(0.167_332_157_492_637_63);
    let r = herzberger(lam, &c);
    assert!(matches!(r, Err(Error::NoValue { .. })), "{r:?}");
}

/// Route P: n falls with lambda over 5 wavelengths.
#[test]
fn index_falls_with_the_wavelength() {
    let c = [1.4, 0.01, 0.0001, -0.001, 0.0, 0.0];
    let n = [0.4_f64, 0.5, 0.6, 0.8, 1.0].map(|l| {
        [
            cauchy(l, 1.5, &[[0.004, -2.0], [0.0001, -4.0]]).unwrap(),
            conrady(l, 1.5, 0.01, 0.001).unwrap(),
            herzberger(l, &c).unwrap(),
        ]
    });
    for pair in n.windows(2) {
        for (short, long) in pair[0].iter().zip(&pair[1]) {
            assert!(long < short, "{n:?}");
        }
    }
}

fn name(r: Result<f64, Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        Err(Error::NoValue { .. }) => "NoValue",
        Err(_) => "other",
        Ok(_) => "none",
    }
}

#[test]
fn input_rules_in_signature_order() {
    let nan = f64::NAN;
    assert_eq!(name(cauchy(0.0, nan, &[[nan, 0.0]])), "lambda");
    assert_eq!(name(cauchy(1.0, nan, &[[nan, 0.0]])), "a");
    assert_eq!(name(cauchy(1.0, 1.5, &[[0.0, nan]])), "terms");
    assert_eq!(name(conrady(-1.0, nan, nan, nan)), "lambda");
    assert_eq!(name(conrady(1.0, nan, nan, nan)), "a");
    assert_eq!(name(conrady(1.0, 1.5, nan, nan)), "b");
    assert_eq!(name(conrady(1.0, 1.5, 0.0, nan)), "c");
    assert_eq!(name(herzberger(nan, &[nan; 6])), "lambda");
    assert_eq!(name(herzberger(1.0, &[1.5, 0.0, 0.0, 0.0, 0.0, nan])), "c");
}

/// A result that is 0, negative or not finite is `NoValue`.
#[test]
fn results_without_an_index() {
    assert_eq!(name(cauchy(1.0, 0.0, &[])), "NoValue");
    assert_eq!(name(cauchy(1e-3, 1.5, &[[1.0, -400.0]])), "NoValue");
    assert_eq!(name(conrady(1.0, -1.5, 0.0, 0.0)), "NoValue");
    assert_eq!(name(herzberger(1.0, &[0.0; 6])), "NoValue");
}
