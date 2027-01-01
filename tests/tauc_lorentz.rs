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
// Use generated O/S/X values to quantify the finite-energy correction to a
// limit. The triangle inequality adds that correction to the oracle roundoff
// budget; there is no arbitrary continuity or high-energy tolerance.
fn limit_checks<T: Float>(text: &str) {
    let rows: Vec<Vec<&str>> = text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split('\t').collect())
        .collect();
    let edge = rows.iter().find(|f| f[1].starts_with("1.0,")).unwrap();
    let edge_value = numbers(edge[3])[0];
    let edge_bound = edge[5].parse::<f64>().unwrap() * T::EPSILON.to_f64() * numbers(edge[4])[0];
    let at = tauc_lorentz(
        T::ONE,
        T::from_f64(1.5),
        T::from_f64(2.0),
        T::from_f64(3.0),
        T::from_f64(0.5),
        T::ONE,
    )
    .unwrap();
    let mut checked = 0;
    for f in &rows {
        let a = numbers(f[1]);
        let near = (a[0] - 1.0).abs() <= 2_f64.powi(-19);
        let high = a[0].to_bits() == 1000_f64.to_bits();
        if f[2] != "-" || a[1..] != [1.5, 2.0, 3.0, 0.5, 1.0] || !(near || high) {
            continue;
        }
        let oracle = numbers(f[3])[0];
        let bound = f[5].parse::<f64>().unwrap() * T::EPSILON.to_f64() * numbers(f[4])[0];
        let a: Vec<T> = a.into_iter().map(T::from_f64).collect();
        let z = tauc_lorentz(a[0], a[1], a[2], a[3], a[4], a[5]).unwrap();
        assert!((z.re.to_f64() - oracle).abs() <= bound);
        let (limit, actual, rounding) = if high {
            (1.5, z.re.to_f64() - 1.5, bound)
        } else {
            (
                edge_value,
                z.re.to_f64() - at.re.to_f64(),
                bound + edge_bound,
            )
        };
        let correction = (oracle - limit).abs();
        // One extra rounding for subtracting the reference values.
        let subtraction = f64::EPSILON * (oracle.abs() + limit.abs());
        assert!(actual.abs() <= correction + rounding + subtraction);
        checked += 1;
    }
    assert_eq!(checked, 4);
}

/// Given generated neighbors of the gap and a high energy, when evaluated,
/// then the limit correction plus the O/S/X roundoff budget bounds the result.
#[test]
fn threshold_and_high_energy_limits() {
    limit_checks::<f64>(include_str!("data/tauc_lorentz.tsv"));
    limit_checks::<f32>(include_str!("data/tauc_lorentz_f32.tsv"));
}
