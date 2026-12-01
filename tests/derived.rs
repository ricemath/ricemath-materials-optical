//! Tests of the derived quantities: the replay of every fixture row (routes O and X) and the
//! properties of route P.

mod common;

use common::Out;
use ricemath_materials_optical::derived::{
    abbe_number, dispersion_parameter, group_index, group_velocity_dispersion,
};
use ricemath_materials_optical::sellmeier::sellmeier_derivatives;
use ricemath_materials_optical::{Error, Float};

fn ng<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    group_index(a[0], a[1], a[2]).map(common::one)
}

fn gvd<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    group_velocity_dispersion(a[0], a[1]).map(common::one)
}

fn dp<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    dispersion_parameter(a[0], a[1]).map(common::one)
}

fn abbe<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    abbe_number(a[0], a[1], a[2]).map(common::one)
}

#[test]
fn group_index_replays() {
    let r = common::replay::<f64, _>("group_index", ng);
    assert_eq!(r.counts(), (15, 10, 5));
    let r = common::replay::<f32, _>("group_index", ng);
    assert_eq!(r.counts(), (15, 10, 5));
}

#[test]
fn group_velocity_dispersion_replays() {
    let r = common::replay::<f64, _>("group_velocity_dispersion", gvd);
    assert_eq!(r.counts(), (11, 6, 5));
    let r = common::replay::<f32, _>("group_velocity_dispersion", gvd);
    assert_eq!(r.counts(), (11, 6, 5));
}

#[test]
fn dispersion_parameter_replays() {
    let r = common::replay::<f64, _>("dispersion_parameter", dp);
    assert_eq!(r.counts(), (11, 6, 5));
    let r = common::replay::<f32, _>("dispersion_parameter", dp);
    assert_eq!(r.counts(), (11, 6, 5));
}

#[test]
fn abbe_number_replays() {
    let r = common::replay::<f64, _>("abbe_number", abbe);
    assert_eq!(r.counts(), (18, 13, 5));
    let r = common::replay::<f32, _>("abbe_number", abbe);
    assert_eq!(r.counts(), (18, 14, 4));
}

/// The test terms of `tests/sellmeier.rs` (fused silica).
const SILICA: [[f64; 2]; 3] = [
    [0.696_166_3, 0.068_404_3],
    [0.407_942_6, 0.116_241_4],
    [0.897_479_4, 9.896_161],
];

/// Route P: `D = -(2 pi c / lambda^2) beta2`; `c` in um/ps gives ps/(um km), so the factor
/// `1e-3` gives ps/(nm km).
#[test]
fn dispersion_parameter_follows_from_beta2() {
    for (lambda, d2n) in [(1.55_f64, -0.004_18), (0.8, 0.04), (2.0, -1.0)] {
        let beta2 = group_velocity_dispersion(lambda, d2n).unwrap();
        let want = -(core::f64::consts::TAU * 299.792_458 / (lambda * lambda)) * beta2 * 1e-3;
        let d = dispersion_parameter(lambda, d2n).unwrap();
        assert!(
            (d - want).abs() <= 16.0 * f64::EPSILON * want.abs(),
            "{lambda}: {d} {want}"
        );
    }
}

/// Route P: fused silica has anomalous dispersion at 1.55 um and normal dispersion at 0.8 um.
#[test]
fn silica_dispersion_changes_sign() {
    let d = |lambda: f64| {
        let [_, _, d2n] = sellmeier_derivatives(lambda, 0.0, &SILICA).unwrap();
        dispersion_parameter(lambda, d2n).unwrap()
    };
    assert!(d(1.55) > 0.0);
    assert!(d(0.8) < 0.0);
}

/// Route P: without dispersion the group index is the index, bit for bit.
#[test]
fn group_index_without_dispersion_is_the_index() {
    for n in [1.0_f64, 1.444, 3.5] {
        assert_eq!(
            group_index(1.55, n, 0.0).map(f64::to_bits),
            Ok(n.to_bits())
        );
    }
}

/// Route P: equal indices at the F and C lines give no Abbe number.
#[test]
fn abbe_number_of_equal_indices_has_no_value() {
    assert!(matches!(
        abbe_number(1.5_f64, 1.6, 1.6),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        abbe_number(1.5_f32, 1.6, 1.6),
        Err(Error::NoValue { .. })
    ));
}
