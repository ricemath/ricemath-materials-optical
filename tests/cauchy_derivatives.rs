//! Independent fixture replay and derivative properties (routes O, X and P).
use ricemath_materials_optical::cauchy::{
    cauchy, cauchy_derivatives, conrady, conrady_derivatives, herzberger, herzberger_derivatives,
};

use ricemath_materials_optical::{Error, Float};

fn evaluate<T: Float>(name: &str, a: &[T]) -> (Result<[T; 3], Error>, Result<T, Error>) {
    match name {
        "cauchy_derivatives" => {
            let terms: Vec<[T; 2]> = a[2..].chunks_exact(2).map(|r| [r[0], r[1]]).collect();
            (
                cauchy_derivatives(a[0], a[1], &terms),
                cauchy(a[0], a[1], &terms),
            )
        }
        "conrady_derivatives" => (
            conrady_derivatives(a[0], a[1], a[2], a[3]),
            conrady(a[0], a[1], a[2], a[3]),
        ),
        "herzberger_derivatives" => {
            let c = core::array::from_fn(|i| a[i + 1]);
            (herzberger_derivatives(a[0], &c), herzberger(a[0], &c))
        }
        _ => panic!("unknown model {name}"),
    }
}

fn numbers(s: &str) -> Vec<f64> {
    s.split(',').map(|v| v.parse().unwrap()).collect()
}

fn replay<T: Float>(text: &str) -> [[usize; 3]; 3] {
    let mut counts = [[0; 3]; 3];
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("function\targs\terror\to\tscale\tk\tx\tmono\tgroup")
    );
    for line in lines {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 9);
        let index = [
            "cauchy_derivatives",
            "conrady_derivatives",
            "herzberger_derivatives",
        ]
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
    counts
}

#[test]
fn fixture_routes_f64_and_f32() {
    let a = replay::<f64>(include_str!("data/cauchy_derivatives.tsv"));
    let b = replay::<f32>(include_str!("data/cauchy_derivatives_f32.tsv"));
    assert_eq!(a, [[31, 16, 15], [23, 11, 12], [30, 17, 13]]);
    assert_eq!(b, [[31, 17, 14], [23, 11, 12], [30, 17, 13]]);
}

#[test]
fn central_differences_agree() {
    for name in [
        "cauchy_derivatives",
        "conrady_derivatives",
        "herzberger_derivatives",
    ] {
        let rest: &[f64] = match name {
            "cauchy_derivatives" => &[1.5, 0.004, -2.0, 0.0001, -4.0],
            "conrady_derivatives" => &[1.5, 0.01, 0.001],
            _ => &[1.5, 0.01, 0.0001, -0.001, 0.00001, -0.000_001],
        };
        for lam in [0.4, 0.7, 1.2, 2.0] {
            let mut a = vec![lam];
            a.extend_from_slice(rest);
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

mod common;

#[test]
fn original_fixtures_keep_their_index_values() {
    fn check<T: Float>() {
        for name in ["cauchy", "conrady", "herzberger"] {
            let report = common::replay::<T, _>(name, |a, _| {
                evaluate(&format!("{name}_derivatives"), a)
                    .0
                    .map(|y| common::one(y[0]))
            });
            assert!(report.counts().0 >= 20);
        }
    }
    check::<f64>();
    check::<f32>();
}

#[test]
fn zero_and_unit_powers_do_not_evaluate_singular_derivative_powers() {
    let d = cauchy_derivatives(f64::MIN_POSITIVE, 1.5, &[[0.25, 0.0], [0.5, 1.0]]).unwrap();
    assert_eq!(d, [1.75, 0.5, 0.0]);
    let d = cauchy_derivatives(f32::MIN_POSITIVE, 1.5, &[[0.25, 0.0], [0.5, 1.0]]).unwrap();
    assert_eq!(d, [1.75, 0.5, 0.0]);
}
