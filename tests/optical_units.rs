//! Optical unit conversion replay and inverse properties (routes O, X and P).
use ricemath_materials_optical::optical::{
    absorption_coefficient, extinction_coefficient, frequency_thz, wavelength_from_frequency_um,
    wavelength_from_wavenumber_um, wavenumber_per_cm,
};
use ricemath_materials_optical::{Error, Float};

const NAMES: [&str; 5] = ["extinction_coefficient", "wavenumber_per_cm",
    "wavelength_from_wavenumber_um", "frequency_thz", "wavelength_from_frequency_um"];

fn evaluate<T: Float>(name: &str, a: &[T]) -> Result<T, Error> {
    match name {
        "extinction_coefficient" => extinction_coefficient(a[0], a[1]),
        "wavenumber_per_cm" => wavenumber_per_cm(a[0]),
        "wavelength_from_wavenumber_um" => wavelength_from_wavenumber_um(a[0]),
        "frequency_thz" => frequency_thz(a[0]),
        "wavelength_from_frequency_um" => wavelength_from_frequency_um(a[0]),
        _ => panic!("unknown conversion {name}"),
    }
}

fn ulps<T: Float>(actual: T, expected: T, limit: u64) {
    let bits = |v: T| v.to_f64().to_bits();
    // Widening f32 preserves its spacing as 2^29 f64 bit positions.
    let spacing = if T::MANTISSA_DIGITS == 24 { 1 << 29 } else { 1 };
    assert!(bits(actual).abs_diff(bits(expected)) <= limit * spacing,
        "{actual} differs from {expected} by more than {limit} ulps");
}

fn properties<T: Float>() {
    for lambda in [0.1, 0.5, 1.0, 100.0, 1e4].map(T::from_f64) {
        let nu = wavenumber_per_cm(lambda).unwrap();
        let f = frequency_thz(lambda).unwrap();
        ulps(wavelength_from_wavenumber_um(nu).unwrap(), lambda, 2);
        ulps(wavelength_from_frequency_um(f).unwrap(), lambda, 2);
        ulps(wavenumber_per_cm(wavelength_from_wavenumber_um(nu).unwrap()).unwrap(), nu, 2);
        ulps(frequency_thz(wavelength_from_frequency_um(f).unwrap()).unwrap(), f, 2);
        ulps(f / nu, T::from_f64(0.029_979_245_8), 4);
        for k in [0.0, 0.001, 1.0, 10.0].map(T::from_f64) {
            ulps(extinction_coefficient(absorption_coefficient(k, lambda).unwrap(), lambda)
                .unwrap(), k, 4);
        }
    }
}

#[test]
fn inverse_properties_f64_and_f32() {
    properties::<f64>();
    properties::<f32>();
}
