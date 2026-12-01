//! Optical conversions: fixture replays (routes O and X) and route P properties.
mod common;

use common::Out;
use ricemath_materials_optical::optical::{
    absorption_coefficient, nk_from_permittivity, permittivity_from_nk, photon_energy_ev,
    wavelength_um,
};
use ricemath_materials_optical::{Complex, Error, Float};

fn nk<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    nk_from_permittivity(Complex::new(a[0], a[1])).map(|z| {
        // Route P on every successful fixture row, including both metal branches.
        assert!(z.re >= T::ZERO && z.im >= T::ZERO);
        common::pair(z)
    })
}

fn eps<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    permittivity_from_nk(a[0], a[1]).map(common::pair)
}

fn alpha<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    absorption_coefficient(a[0], a[1]).map(common::one)
}

fn energy<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    photon_energy_ev(a[0]).map(common::one)
}

fn wavelength<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    wavelength_um(a[0]).map(common::one)
}

#[test]
fn nk_from_permittivity_replays() {
    assert_eq!(
        common::replay::<f64, _>("nk_from_permittivity", nk).counts(),
        (16, 5, 11)
    );
    assert_eq!(
        common::replay::<f32, _>("nk_from_permittivity", nk).counts(),
        (16, 7, 9)
    );
}

#[test]
fn permittivity_from_nk_replays() {
    assert_eq!(
        common::replay::<f64, _>("permittivity_from_nk", eps).counts(),
        (13, 7, 6)
    );
    assert_eq!(
        common::replay::<f32, _>("permittivity_from_nk", eps).counts(),
        (13, 7, 6)
    );
}

#[test]
fn absorption_coefficient_replays() {
    assert_eq!(
        common::replay::<f64, _>("absorption_coefficient", alpha).counts(),
        (15, 7, 8)
    );
    assert_eq!(
        common::replay::<f32, _>("absorption_coefficient", alpha).counts(),
        (15, 8, 7)
    );
}

#[test]
fn photon_energy_ev_replays() {
    assert_eq!(
        common::replay::<f64, _>("photon_energy_ev", energy).counts(),
        (11, 4, 7)
    );
    assert_eq!(
        common::replay::<f32, _>("photon_energy_ev", energy).counts(),
        (11, 5, 6)
    );
}

#[test]
fn wavelength_um_replays() {
    assert_eq!(
        common::replay::<f64, _>("wavelength_um", wavelength).counts(),
        (11, 4, 7)
    );
    assert_eq!(
        common::replay::<f32, _>("wavelength_um", wavelength).counts(),
        (11, 5, 6)
    );
}

fn permittivity_round_trip<T: Float>() {
    for [re, im] in [
        [4.0, 0.0],
        [2.5, 0.75],
        [-9.0, 0.5],
        [-1e6, 1e-4],
        [-4.0, 0.0],
        [0.0, 3.0],
    ] {
        let eps = Complex::new(T::from_f64(re), T::from_f64(im));
        let z = nk_from_permittivity(eps).unwrap();
        let back = permittivity_from_nk(z.re, z.im).unwrap();
        let bound = T::from_f64(16.0) * T::EPSILON * eps.abs();
        assert!((back - eps).abs() <= bound, "{eps:?}: {back:?}");
    }
    let zero = nk_from_permittivity(Complex::new(T::ZERO, T::ZERO)).unwrap();
    assert!(zero.re.abs() <= T::ZERO && zero.im.abs() <= T::ZERO);
}

#[test]
fn permittivity_round_trips_and_zero_is_exact() {
    permittivity_round_trip::<f64>();
    permittivity_round_trip::<f32>();
}

fn energy_round_trip<T: Float>() {
    for x in [1e-20, 0.125, 0.75, 2.0, 64.0, 1e20] {
        let x = T::from_f64(x);
        let back = wavelength_um(photon_energy_ev(x).unwrap()).unwrap();
        assert!((back - x).abs() <= T::from_f64(4.0) * T::EPSILON * x);
    }
}

#[test]
fn energy_and_wavelength_are_inverse() {
    energy_round_trip::<f64>();
    energy_round_trip::<f32>();
}
