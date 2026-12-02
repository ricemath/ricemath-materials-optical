//! Oracle replay and properties for formulas 6, 8 and 9 derivatives.
use ricemath_materials_optical::forms::{
    exotic, exotic_derivatives, gas, gas_derivatives, retro, retro_derivatives,
};
use ricemath_materials_optical::{Error, Float};

mod common;

fn replay<T: Float>(text: &str) {
    let evaluate = |name: &str, a: &[T]| match name.trim_end_matches("_derivatives") {
        "gas" => {
            let terms = common::rows_of::<T, 2>(&a[2..]);
            (gas_derivatives(a[0], a[1], &terms), gas(a[0], a[1], &terms))
        }
        "retro" => {
            let c = core::array::from_fn(|i| a[i + 1]);
            (retro_derivatives(a[0], &c), retro(a[0], &c))
        }
        "exotic" => {
            let c = core::array::from_fn(|i| a[i + 1]);
            (exotic_derivatives(a[0], &c), exotic(a[0], &c))
        }
        _ => panic!("unknown function"),
    };
    let numbers = |s: &str| -> Vec<f64> { s.split(',').map(|v| v.parse().unwrap()).collect() };
    let mut counts = [[0; 3]; 3];
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let j = ["gas_derivatives", "retro_derivatives", "exotic_derivatives"]
            .iter()
            .position(|n| *n == f[0])
            .unwrap();
        counts[j][0] += 1;
        let args: Vec<T> = numbers(f[1]).into_iter().map(T::from_f64).collect();
        let (got, base) = evaluate(f[0], &args);
        if f[2] != "-" {
            counts[j][1] += 1;
            match got {
                Err(Error::InvalidInput { name, .. }) => {
                    assert_eq!(f[2], format!("InvalidInput:{name}"));
                }
                Err(Error::NoValue { .. }) => assert_eq!(f[2], "NoValue"),
                other => panic!("{line}: {other:?}"),
            }
            continue;
        }
        let y = got.unwrap().map(Float::to_f64);
        assert_eq!(y[0].to_bits(), base.unwrap().to_f64().to_bits());
        let (o, scales) = (numbers(f[3]), numbers(f[4]));
        let k: f64 = f[5].parse().unwrap();
        for i in 0..3 {
            let bound = k * (T::EPSILON.to_f64() * scales[i] + T::MIN_POSITIVE.to_f64());
            assert!((y[i] - o[i]).abs() <= bound, "O: {line}, got {y:?}");
            if f[6] != "-" {
                let x = numbers(f[6]);
                assert!(
                    (y[i] - x[i]).abs() <= bound + (x[i] - o[i]).abs(),
                    "X: {line}"
                );
            }
        }
        counts[j][2] += usize::from(f[6] != "-");
    }
    assert_eq!(counts, [[8, 3, 5]; 3]);
    for name in ["gas", "retro", "exotic"] {
        let report =
            common::replay::<T, _>(name, |a, _| evaluate(name, a).0.map(|y| common::one(y[0])));
        assert_eq!(report.counts().0, if name == "gas" { 20 } else { 18 });
    }
    if T::MANTISSA_DIGITS == 53 {
        for (name, rest) in [
            ("gas", &[0.1, 0.01, 100.0, -0.002, 50.0][..]),
            ("retro", &[0.1, 0.01, 0.01, 0.0001][..]),
            ("exotic", &[2.25, 0.001, 0.01, 0.002, 0.1, 0.02][..]),
        ] {
            for lam in [0.2, 0.7, 2.0, 20.0] {
                let mut a = vec![lam];
                a.extend_from_slice(rest);
                let args: Vec<T> = a.iter().copied().map(T::from_f64).collect();
                let (d, base) = evaluate(name, &args);
                let y = d.unwrap().map(Float::to_f64);
                assert_eq!(y[0].to_bits(), base.unwrap().to_f64().to_bits());
                let h = lam * 1e-4;
                a[0] = lam + h;
                let plus = evaluate(
                    name,
                    &a.iter().copied().map(T::from_f64).collect::<Vec<_>>(),
                )
                .1
                .unwrap()
                .to_f64();
                a[0] = lam - h;
                let minus = evaluate(
                    name,
                    &a.iter().copied().map(T::from_f64).collect::<Vec<_>>(),
                )
                .1
                .unwrap()
                .to_f64();
                assert!(((plus - minus) / (2.0 * h) - y[1]).abs() <= 1e-6 * y[1].abs() + 1e-11);
                assert!(
                    ((plus - 2.0 * y[0] + minus) / (h * h) - y[2]).abs()
                        <= 1e-4 * y[2].abs() + 1e-6
                );
            }
        }
    }
    let huge = T::MAX * T::from_f64(0.75);
    assert!(matches!(
        gas_derivatives(T::ONE, T::ZERO, &[[-huge, T::ZERO]]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        exotic_derivatives(T::ONE, &[T::ONE, T::ZERO, T::ZERO, huge, T::ONE, T::ONE]),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn given_oracle_rows_when_replayed_then_match_o_x_errors_and_base_bits() {
    replay::<f64>(include_str!("data/forms_derivatives.tsv"));
    replay::<f32>(include_str!("data/forms_derivatives_f32.tsv"));
}
