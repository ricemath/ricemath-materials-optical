//! Tauc-Lorentz replay (O, X), input errors and physical properties (P).
use ricemath_materials_optical::oscillator::tauc_lorentz;
use ricemath_materials_optical::{Error, Float};

fn numbers(text: &str) -> Vec<f64> {
    text.split(',').map(|v| v.parse().unwrap()).collect()
}
fn replay<T: Float>(text: &str) {
    let (mut rows, mut errors, mut external) = (0, 0, 0);
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 9);
        assert_eq!(f[0], "tauc_lorentz");
        let a: Vec<_> = numbers(f[1]).into_iter().map(T::from_f64).collect();
        let got = tauc_lorentz(a[0], a[1], a[2], a[3], a[4], a[5]);
        rows += 1;
        if f[2] != "-" {
            errors += 1;
            match got.unwrap_err() {
                Error::InvalidInput { name, .. } => {
                    assert_eq!(f[2], format!("InvalidInput:{name}"));
                }
                Error::NoValue { .. } => assert_eq!(f[2], "NoValue"),
                other => panic!("unexpected error: {other}"),
            }
            continue;
        }
        let z = got.unwrap();
        let want = numbers(f[3]);
        let scale = numbers(f[4]);
        let k: f64 = f[5].parse().unwrap();
        for (i, y) in [z.re.to_f64(), z.im.to_f64()].into_iter().enumerate() {
            let bound = k * (T::EPSILON.to_f64() * scale[i] + T::MIN_POSITIVE.to_f64());
            assert!((y - want[i]).abs() <= bound, "{line}: {y} bound {bound}");
            if f[6] != "-" {
                let x = numbers(f[6])[i];
                assert!((x - want[i]).abs() <= 1e-9 * scale[i]);
                assert!((y - x).abs() <= bound + (x - want[i]).abs());
            }
        }
        external += usize::from(f[6] != "-");
        assert!(z.im >= T::ZERO);
        if a[0] <= a[5] {
            assert!(z.im.abs() <= T::ZERO);
        }
    }
    assert_eq!(rows, 30);
    assert_eq!(errors, if T::MANTISSA_DIGITS == 53 { 14 } else { 15 });
    assert_eq!(external, 30 - errors);
}
/// Given generated f64/f32 rows, when replayed, then O/X bounds, errors and passivity hold.
#[test]
fn oracle_replays() {
    replay::<f64>(include_str!("data/tauc_lorentz.tsv"));
    replay::<f32>(include_str!("data/tauc_lorentz_f32.tsv"));
}
/// Given the gap and its neighbors, when evaluated, then eps1 has a finite continuous limit.
#[test]
fn threshold_and_high_energy_limits() {
    for e in [1.0 - 1e-6, 1.0, 1.0 + 1e-6] {
        let z = tauc_lorentz(e, 1.0, 2.0, 3.0, 0.5, 1.0).unwrap();
        let at = tauc_lorentz(1.0, 1.0, 2.0, 3.0, 0.5, 1.0).unwrap();
        assert!((z.re - at.re).abs() < 1e-5);
    }
    let high = tauc_lorentz(1e4_f32, 1.0, 2.0, 3.0, 0.5, 1.0).unwrap();
    assert!((high.re - 1.0).abs() < 1e-5);
    let high = tauc_lorentz(1e4_f64, 1.0, 2.0, 3.0, 0.5, 1.0).unwrap();
    assert!((high.re - 1.0).abs() < 1e-5);
}
