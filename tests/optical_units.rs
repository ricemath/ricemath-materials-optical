//! Optical unit conversion replay and inverse properties (routes O, X and P).
use ricemath_materials_optical::optical::{
    absorption_coefficient, extinction_coefficient, frequency_thz, wavelength_from_frequency_um,
    wavelength_from_wavenumber_um, wavenumber_per_cm,
};
use ricemath_materials_optical::{Error, Float};

const NAMES: [&str; 5] = [
    "extinction_coefficient",
    "wavenumber_per_cm",
    "wavelength_from_wavenumber_um",
    "frequency_thz",
    "wavelength_from_frequency_um",
];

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
    assert!(
        bits(actual).abs_diff(bits(expected)) <= limit * spacing,
        "{actual} differs from {expected} by more than {limit} ulps"
    );
}

fn properties<T: Float>() {
    for lambda in [0.1, 0.5, 1.0, 100.0, 1e4].map(T::from_f64) {
        let nu = wavenumber_per_cm(lambda).unwrap();
        let f = frequency_thz(lambda).unwrap();
        ulps(wavelength_from_wavenumber_um(nu).unwrap(), lambda, 2);
        ulps(wavelength_from_frequency_um(f).unwrap(), lambda, 2);
        ulps(
            wavenumber_per_cm(wavelength_from_wavenumber_um(nu).unwrap()).unwrap(),
            nu,
            2,
        );
        ulps(
            frequency_thz(wavelength_from_frequency_um(f).unwrap()).unwrap(),
            f,
            2,
        );
        ulps(f / nu, T::from_f64(0.029_979_245_8), 4);
        for k in [0.0, 0.001, 1.0, 10.0].map(T::from_f64) {
            ulps(
                extinction_coefficient(absorption_coefficient(k, lambda).unwrap(), lambda).unwrap(),
                k,
                4,
            );
        }
    }
}

#[test]
fn inverse_properties_f64_and_f32() {
    properties::<f64>();
    properties::<f32>();
}

fn replay<T: Float>(text: &str) {
    let mut counts = [[0; 3]; 5];
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 9);
        let index = NAMES.iter().position(|n| *n == f[0]).unwrap();
        let a: Vec<_> = f[1]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let got = evaluate(f[0], &a);
        if f[2] != "-" {
            counts[index][1] += 1;
            match got {
                Err(Error::InvalidInput { name, .. }) => {
                    assert_eq!(f[2], format!("InvalidInput:{name}"))
                }
                Err(Error::NoValue { .. }) => assert_eq!(f[2], "NoValue"),
                other => panic!("{line}: expected error, got {other:?}"),
            }
            continue;
        }
        counts[index][0] += 1;
        let y = got.unwrap().to_f64();
        let o: f64 = f[3].parse().unwrap();
        let scale: f64 = f[4].parse().unwrap();
        let k: f64 = f[5].parse().unwrap();
        let bound = k * (T::EPSILON.to_f64() * scale + T::MIN_POSITIVE.to_f64());
        assert!((y - o).abs() <= bound, "route O: {line}, got {y}");
        let x: f64 = f[6].parse().unwrap();
        assert!((x - o).abs() <= 1e-12 * scale, "route X reference: {line}");
        assert!((y - x).abs() <= bound + (x - o).abs(), "route X: {line}");
        counts[index][2] += 1;
    }
    assert_eq!(
        counts,
        [[6, 8, 6], [5, 5, 5], [5, 5, 5], [5, 5, 5], [5, 5, 5]]
    );
}

#[test]
fn oracle_replay_f64_and_f32() {
    replay::<f64>(include_str!("data/optical_units.tsv"));
    replay::<f32>(include_str!("data/optical_units_f32.tsv"));
}
