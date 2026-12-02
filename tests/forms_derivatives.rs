//! Oracle replay and properties for formulas 6, 8 and 9 derivatives.
use ricemath_materials_optical::forms::{
    exotic, exotic_derivatives, gas, gas_derivatives, retro, retro_derivatives,
};
use ricemath_materials_optical::{Error, Float};

fn evaluate<T: Float>(name: &str, a: &[T]) -> (Result<[T; 3], Error>, Result<T, Error>) {
    match name {
        "gas_derivatives" => {
            let terms: Vec<_> = a[2..].chunks_exact(2).map(|v| [v[0], v[1]]).collect();
            (gas_derivatives(a[0], a[1], &terms), gas(a[0], a[1], &terms))
        }
        "retro_derivatives" => {
            let c = core::array::from_fn(|i| a[i + 1]);
            (retro_derivatives(a[0], &c), retro(a[0], &c))
        }
        "exotic_derivatives" => {
            let c = core::array::from_fn(|i| a[i + 1]);
            (exotic_derivatives(a[0], &c), exotic(a[0], &c))
        }
        _ => panic!("unknown function"),
    }
}

#[test]
fn given_smooth_models_when_differentiated_then_match_base_bits_and_central_differences() {
    for (name, rest) in [
        ("gas_derivatives", &[0.1, 0.01, 100.0][..]),
        ("retro_derivatives", &[0.1, 0.01, 0.01, 0.0001][..]),
        ("exotic_derivatives", &[2.25, 0.001, 0.01, 0.002, 0.1, 0.02][..]),
    ] {
        for lam in [0.2, 0.7, 2.0, 20.0] {
            let mut a = vec![lam];
            a.extend_from_slice(rest);
            let (d, base) = evaluate::<f64>(name, &a);
            let y = d.unwrap();
            assert_eq!(y[0].to_bits(), base.unwrap().to_bits());
            let h = lam * 1e-4;
            a[0] = lam + h;
            let plus = evaluate(name, &a).1.unwrap();
            a[0] = lam - h;
            let minus = evaluate(name, &a).1.unwrap();
            assert!(((plus - minus) / (2.0 * h) - y[1]).abs() <= 1e-6 * y[1].abs() + 1e-11);
            assert!(((plus - 2.0 * y[0] + minus) / (h * h) - y[2]).abs() <= 1e-4 * y[2].abs() + 1e-6);
        }
    }
}
