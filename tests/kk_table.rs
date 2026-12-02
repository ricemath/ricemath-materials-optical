//! Generated KK oracle rows and sign properties for test-number tables.
mod common;
use ricemath_materials_optical::tabulated::kk_eps1;
use ricemath_materials_optical::{Error, Float};

fn replay<T: Float>(text: &str) {
    let (mut count, mut errors, mut external) = (0, 0, 0);
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 9);
        assert_eq!(f[0], "kk_eps1");
        let a: Vec<T> = f[1]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let result = kk_eps1(a[0], a[1], &common::rows_of::<T, 2>(&a[2..]));
        count += 1;
        if f[2] != "-" {
            errors += 1;
            match result.unwrap_err() {
                Error::InvalidInput { name, .. } => {
                    assert_eq!(f[2], format!("InvalidInput:{name}"));
                }
                Error::NoValue { .. } => assert_eq!(f[2], "NoValue"),
                other => panic!("unexpected error: {other}"),
            }
            continue;
        }
        let got = result.unwrap().to_f64();
        let want: f64 = f[3].parse().unwrap();
        let scale: f64 = f[4].parse().unwrap();
        let k: f64 = f[5].parse().unwrap();
        assert!(k >= 16.0 && k.log2().fract().abs() <= f64::EPSILON);
        let bound = k * (T::EPSILON.to_f64() * scale + T::MIN_POSITIVE.to_f64());
        assert!(
            (got - want).abs() <= bound,
            "{line}: got {got}, bound {bound}"
        );
        let x: f64 = f[6].parse().unwrap();
        assert!((x - want).abs() <= 1e-8 * scale);
        assert!((got - x).abs() <= bound + (x - want).abs());
        external += 1;
    }
    assert_eq!((count, errors, external), (23, 12, 11));
}

/// Given generated f64/f32 rows, when replayed, then every O/X bound and error holds.
#[test]
fn oracle_replays() {
    // Replay the unchanged interpolation API as a control for the extended module.
    assert_eq!(
        common::replay::<f64, _>("interpolate_nk", |a, _| {
            ricemath_materials_optical::tabulated::interpolate_nk(
                a[0],
                &common::rows_of::<_, 3>(&a[1..]),
            )
            .map(common::pair)
        })
        .counts(),
        (21, 10, 11)
    );
    replay::<f64>(include_str!("data/kk_table.tsv"));
    replay::<f32>(include_str!("data/kk_table_f32.tsv"));
}

fn properties<T: Float>() {
    let bg = T::from_f64(-2.0);
    let zero = [[T::ONE, T::ZERO], [T::TWO, T::ZERO]];
    for e in [0.5, 1.0, 1.5, 2.0, 4.0] {
        assert_eq!(
            kk_eps1(T::from_f64(e), bg, &zero)
                .unwrap()
                .to_f64()
                .to_bits(),
            bg.to_f64().to_bits()
        );
    }
    let table = [
        [T::ONE, T::ZERO],
        [T::TWO, T::ONE],
        [T::from_f64(3.0), T::ZERO],
    ];
    assert!(kk_eps1(T::HALF, bg, &table).unwrap() > bg);
    assert!(kk_eps1(T::from_f64(4.0), bg, &table).unwrap() < bg);
    assert!(matches!(
        kk_eps1(T::ZERO, T::MAX, &[]),
        Err(Error::InvalidInput { name: "energy", .. })
    ));
}

/// Given zero or positive loss, when transformed, then exact background and exterior signs hold.
#[test]
fn background_and_exterior_signs() {
    properties::<f64>();
    properties::<f32>();
}
