//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helper the fixture values themselves (no function of the crate), so
//! they prove that the bounds and the monotonic runs of the fixtures hold for exact data, for
//! every function of the plan.

mod common;

use std::collections::HashMap;

use common::Out;
use ricemath_materials_optical::sellmeier::{sellmeier, sellmeier_derivatives};
use ricemath_materials_optical::{Error, Float};

fn terms<T: Float>(a: &[T]) -> Vec<[T; 2]> {
    common::rows_of::<T, 2>(&a[2..])
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("sellmeier", |a, _| {
        sellmeier(a[0], a[1], &terms(a)).map(|v| common::one(v * (1.0 + 1e-12)))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("sellmeier", |a, _| {
        sellmeier(a[0], a[1], &terms(a)).map(|v| common::one(v * (1.0 + 1e-5)))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_second_derivative() {
    common::replay::<f64, _>("sellmeier_derivatives", |a, _| {
        sellmeier_derivatives(a[0], a[1], &terms(a))
            .map(|[n, d1, d2]| common::three([n, d1, d2 * (1.0 + 1e-9)]))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    common::replay::<f64, _>("sellmeier", |a, _| {
        let s: f64 = 1.0 + a[1];
        Ok(common::one(s.sqrt()))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("sellmeier", |a, _| {
        sellmeier(a[0], a[1], &terms(a))
            .map_err(|e| match e {
                Error::InvalidInput { reason, .. } => Error::InvalidInput { name: "x", reason },
                other => other,
            })
            .map(common::one)
    });
}

/// The plain form `b l^2 / (l^2 - c^2)` loses digits within 2^-20 of a resonance: the rows
/// near a resonance reject it (header line "rows that reject the plain form").
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_plain_form_near_a_resonance() {
    common::replay::<f64, _>("sellmeier", |a, _| {
        sellmeier(a[0], a[1], &terms(a)).map(|_| {
            let l = a[0];
            let mut s = 1.0 + a[1];
            for [b, c] in terms(a) {
                s += b * (l * l) / (l * l - c * c);
            }
            common::one(s.sqrt())
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_exact_value() {
    common::replay::<f64, _>("find", |_, s| Ok(Out::Text(format!("{s}x"))));
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_float_result_for_an_exact_function() {
    common::replay::<f64, _>("material", |_, _| Ok(common::one(1.0)));
}

/// The oracle of the fixture files: the value or the error of each row, by the function and
/// the argument text.
struct Oracle {
    map: HashMap<(String, String), Result<Answer, String>>,
}

#[derive(Clone, Debug)]
enum Answer {
    Floats(Vec<f64>),
    Text(String),
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let mut map = HashMap::new();
        for r in common::rows::<T>() {
            let v = r.error.clone().map_or(Ok(Answer::Floats(r.o)), Err);
            map.insert((r.function, r.text), v);
        }
        for r in common::exact_rows() {
            let v = r.error.clone().map_or(Ok(Answer::Text(r.value)), Err);
            map.insert((r.function, r.text), v);
        }
        Self { map }
    }

    fn get<T: Float>(&self, function: &str, s: &str) -> Result<Out<T>, Error> {
        match self.map.get(&(function.to_string(), s.to_string())) {
            Some(Ok(Answer::Floats(o))) => {
                Ok(Out::Values(o.iter().map(|&v| T::from_f64(v)).collect()))
            }
            Some(Ok(Answer::Text(t))) => Ok(Out::Text(t.clone())),
            Some(Err(e)) => match e.strip_prefix("InvalidInput:") {
                Some(name) => Err(Error::InvalidInput {
                    name: NAMES.iter().find(|n| **n == name).copied().unwrap_or("?"),
                    reason: "fixture",
                }),
                None => Err(Error::NoValue { reason: "fixture" }),
            },
            None => panic!("{function}: no row for {s:?}"),
        }
    }
}

/// The argument names of the error rows.
const NAMES: [&str; 27] = [
    "a",
    "b",
    "c",
    "coefficients",
    "d2n_dlambda2",
    "dn_dlambda",
    "energy_ev",
    "eps",
    "eps_inf",
    "f0",
    "formula",
    "gamma",
    "gamma0",
    "k",
    "lambda",
    "lambda_um",
    "n",
    "n_c",
    "n_d",
    "n_f",
    "omega",
    "omega_p",
    "oscillators",
    "out",
    "table",
    "terms",
    "text",
];

fn helper_accepts_the_oracle<T: Float>(functions: &[String]) -> (usize, usize, usize) {
    let oracle = Oracle::new::<T>();
    let mut total = (0, 0, 0);
    for function in functions {
        let (rows, errors, x) =
            common::replay::<T, _>(function, |_, s| oracle.get(function, s)).counts();
        total = (total.0 + rows, total.1 + errors, total.2 + x);
    }
    total
}

fn names(rows: Vec<common::Row>) -> Vec<String> {
    let mut v: Vec<String> = rows.into_iter().map(|r| r.function).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn helper_accepts_the_f64_oracle() {
    let f = names(common::rows::<f64>());
    assert_eq!(f.len(), 27);
    assert_eq!(helper_accepts_the_oracle::<f64>(&f), (633, 276, 349));
}

#[test]
fn helper_accepts_the_f32_oracle() {
    let f = names(common::rows::<f32>());
    assert_eq!(helper_accepts_the_oracle::<f32>(&f), (633, 301, 332));
}

#[test]
fn helper_accepts_the_exact_oracle() {
    let f = names(common::exact_rows());
    assert_eq!(f.len(), 4);
    assert_eq!(helper_accepts_the_oracle::<f64>(&f), (72, 18, 0));
}
