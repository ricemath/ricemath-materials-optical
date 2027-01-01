//! Tests of the Sellmeier models: the replay of every fixture row (routes O, X and P) and the
//! properties of route P.

mod common;

use common::Out;
use ricemath_materials_optical::sellmeier::{sellmeier, sellmeier_derivatives, sellmeier2};
use ricemath_materials_optical::{Error, Float};

fn f1<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    sellmeier(a[0], a[1], &common::rows_of::<T, 2>(&a[2..])).map(common::one)
}

fn f2<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    sellmeier2(a[0], a[1], &common::rows_of::<T, 2>(&a[2..])).map(common::one)
}

fn d<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    sellmeier_derivatives(a[0], a[1], &common::rows_of::<T, 2>(&a[2..])).map(common::three)
}

#[test]
fn sellmeier_replays() {
    assert_eq!(
        common::replay::<f64, _>("sellmeier", f1).counts(),
        (43, 17, 23)
    );
    assert_eq!(
        common::replay::<f32, _>("sellmeier", f1).counts(),
        (43, 21, 22)
    );
}

#[test]
fn sellmeier2_replays() {
    assert_eq!(
        common::replay::<f64, _>("sellmeier2", f2).counts(),
        (27, 11, 14)
    );
    assert_eq!(
        common::replay::<f32, _>("sellmeier2", f2).counts(),
        (27, 14, 13)
    );
}

#[test]
fn sellmeier_derivatives_replays() {
    let r = common::replay::<f64, _>("sellmeier_derivatives", d);
    assert_eq!(r.counts(), (43, 17, 23));
    let r = common::replay::<f32, _>("sellmeier_derivatives", d);
    assert_eq!(r.counts(), (43, 21, 22));
}

const SILICA: [[f64; 2]; 3] = [
    [0.696_166_3, 0.068_404_3],
    [0.407_942_6, 0.116_241_4],
    [0.897_479_4, 9.896_161],
];

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / a.abs().max(b.abs())
}

/// Route P: the index of the derivatives equals `sellmeier` bit for bit; formula 2 with
/// `c = c1^2` equals formula 1 within a few roundings; the first derivative agrees with a
/// central difference.
#[test]
fn models_agree() {
    for lam in [0.3_f64, 0.6328, 1.55, 3.0] {
        let [n, dn, _] = sellmeier_derivatives(lam, 0.0, &SILICA).unwrap();
        assert_eq!(n.to_bits(), sellmeier(lam, 0.0, &SILICA).unwrap().to_bits());
        let squared = SILICA.map(|[b, c]| [b, c * c]);
        let n2 = sellmeier2(lam, 0.0, &squared).unwrap();
        assert!(rel(n, n2) <= 8.0 * f64::EPSILON, "{lam}: {n} {n2}");
        let h = 1e-5 * lam;
        let up = sellmeier(lam + h, 0.0, &SILICA).unwrap();
        let down = sellmeier(lam - h, 0.0, &SILICA).unwrap();
        // Central differences have O(h²) truncation and O(eps/h) rounding.
        // All sampled wavelengths are away from either pole; 64 times these
        // dimensionless scales covers their derivative conditioning.
        let bound = 64.0 * ((h / lam).powi(2) + f64::EPSILON * lam / h);
        assert!(rel(dn, (up - down) / (2.0 * h)) <= bound, "{lam}");
    }
}

/// Route P: normal dispersion between the resonances (`dn < 0`), and the order of the terms
/// does not change the index by more than a few roundings.
#[test]
fn dispersion_is_normal_and_order_free() {
    let mut reversed = SILICA;
    reversed.reverse();
    for lam in [0.25_f32, 0.5, 1.0, 2.0, 5.0] {
        let terms = SILICA.map(|r| r.map(<f32 as Float>::from_f64));
        let [n, dn, _] = sellmeier_derivatives(lam, 0.0, &terms).unwrap();
        assert!(dn < 0.0);
        let back = reversed.map(|r| r.map(<f32 as Float>::from_f64));
        let m = sellmeier(lam, 0.0, &back).unwrap();
        assert!((n - m).abs() <= 8.0 * f32::EPSILON * n, "{lam}");
    }
}
