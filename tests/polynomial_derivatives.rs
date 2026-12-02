//! Polynomial derivative replay and properties (routes O, X and P).
use ricemath_materials_optical::polynomial::{
    formula4, formula4_derivatives, polynomial, polynomial_derivatives,
};
use ricemath_materials_optical::{Error, Float};

fn tiny_powers<T: Float>() {
    let terms = [[T::from_f64(0.25), T::ZERO], [T::from_f64(0.5), T::ONE]];
    let y = polynomial_derivatives(T::MIN_POSITIVE, T::ONE, &terms).unwrap();
    assert_eq!(
        y[0].to_f64().to_bits(),
        polynomial(T::MIN_POSITIVE, T::ONE, &terms)
            .unwrap()
            .to_f64()
            .to_bits()
    );
    assert!(y[1].to_f64() > 0.0);
    let mut c = [T::ZERO; 17];
    c[0] = T::ONE;
    c[9] = terms[0][0];
    c[10] = terms[0][1];
    c[11] = terms[1][0];
    c[12] = terms[1][1];
    let z = formula4_derivatives(T::MIN_POSITIVE, &c).unwrap();
    assert_eq!(y.map(Float::to_f64), z.map(Float::to_f64));
}

#[test]
fn constant_and_linear_at_tiny_wavelength() {
    tiny_powers::<f64>();
    tiny_powers::<f32>();
}

fn evaluate<T: Float>(name: &str, a: &[T]) -> (Result<[T; 3], Error>, Result<T, Error>) {
    match name {
        "polynomial_derivatives" => {
            let terms = common::rows_of::<T, 2>(&a[2..]);
            (
                polynomial_derivatives(a[0], a[1], &terms),
                polynomial(a[0], a[1], &terms),
            )
        }
        "formula4_derivatives" => {
            let c = core::array::from_fn(|i| a[i + 1]);
            (formula4_derivatives(a[0], &c), formula4(a[0], &c))
        }
        _ => panic!("unknown model {name}"),
    }
}

fn replay<T: Float>(text: &str) -> [[usize; 3]; 2] {
    let numbers = |s: &str| -> Vec<f64> { s.split(',').map(|v| v.parse().unwrap()).collect() };
    let mut counts = [[0; 3]; 2];
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("function\targs\terror\to\tscale\tk\tx\tmono\tgroup")
    );
    for line in lines {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 9);
        let index = ["polynomial_derivatives", "formula4_derivatives"]
            .iter()
            .position(|n| *n == f[0])
            .unwrap();
        counts[index][0] += 1;
        let args: Vec<T> = numbers(f[1]).into_iter().map(T::from_f64).collect();
        let (got, base) = evaluate(f[0], &args);
        if f[2] != "-" {
            counts[index][1] += 1;
            match got {
                Err(Error::InvalidInput { name, .. }) => {
                    assert_eq!(f[2], format!("InvalidInput:{name}"));
                }
                Err(Error::NoValue { .. }) => assert_eq!(f[2], "NoValue"),
                other => panic!("{line}: expected error, got {other:?}"),
            }
            continue;
        }
        let y = got.unwrap().map(Float::to_f64);
        assert_eq!(y[0].to_bits(), base.unwrap().to_f64().to_bits(), "{line}");
        let o = numbers(f[3]);
        let scales = numbers(f[4]);
        let k: f64 = f[5].parse().unwrap();
        let x = (f[6] != "-").then(|| numbers(f[6]));
        for i in 0..3 {
            let bound = k * (T::EPSILON.to_f64() * scales[i] + T::MIN_POSITIVE.to_f64());
            assert!((y[i] - o[i]).abs() <= bound, "route O: {line}, got {y:?}");
            if let Some(x) = &x {
                assert!(
                    (y[i] - x[i]).abs() <= bound + (x[i] - o[i]).abs(),
                    "route X: {line}"
                );
            }
        }
        counts[index][2] += usize::from(x.is_some());
        if f[7] == "down" {
            assert!(y[1] < 0.0, "route P: {line}");
        }
    }
    for name in ["polynomial", "formula4"] {
        let report = common::replay::<T, _>(name, |a, _| {
            evaluate(&format!("{name}_derivatives"), a)
                .0
                .map(|y| common::one(y[0]))
        });
        assert!(report.counts().0 >= 20);
    }
    counts
}

mod common;

#[test]
fn fixture_routes_f64_and_f32() {
    let a = replay::<f64>(include_str!("data/polynomial_derivatives.tsv"));
    let b = replay::<f32>(include_str!("data/polynomial_derivatives_f32.tsv"));
    assert_eq!(a, [[28, 13, 15], [38, 22, 16]]);
    assert_eq!(b, [[28, 14, 14], [38, 22, 16]]);
}

#[test]
fn central_differences() {
    for name in ["polynomial_derivatives", "formula4_derivatives"] {
        for lam in [0.4, 0.7, 1.2, 2.0] {
            let mut a = if name == "polynomial_derivatives" {
                vec![lam, 2.2, 0.01, -2.0, 0.0004, -4.0, 0.002, 2.0]
            } else {
                vec![
                    lam, 2.2, 0.01, 1.0, 0.03, 2.0, 0.02, 0.5, 0.02, 2.0, 0.01, 2.0, 0.001, -2.0,
                    0.002, 1.5, 0.001, 3.0,
                ]
            };
            let y = evaluate(name, &a).0.unwrap();
            let h = lam * 1e-4;
            a[0] = lam + h;
            let plus = evaluate(name, &a).1.unwrap();
            a[0] = lam - h;
            let minus = evaluate(name, &a).1.unwrap();
            assert!(((plus - minus) / (2.0 * h) - y[1]).abs() <= 1e-5 * y[1].abs());
            assert!(((plus - 2.0 * y[0] + minus) / (h * h) - y[2]).abs() <= 1e-4 * y[2].abs());
        }
    }
}
