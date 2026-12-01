//! Checks of the fixture files themselves: the files hold every function of the plan, the
//! value rows have a bound and the error rows have none, and the hard cases of `PLAN.md` have
//! rows.

mod common;

use std::collections::HashMap;

use common::{Out, Row, exact_rows, rows};
use ricemath_materials_optical::Error;

const FLOAT_PLAN: [&str; 27] = [
    "abbe_number",
    "absorption_coefficient",
    "brendel_bormann",
    "cauchy",
    "conrady",
    "dispersion_parameter",
    "drude",
    "drude_lorentz",
    "evaluate",
    "exotic",
    "formula4",
    "gas",
    "group_index",
    "group_velocity_dispersion",
    "herzberger",
    "interpolate_nk",
    "lorentz",
    "nk_from_permittivity",
    "permittivity_from_nk",
    "photon_energy_ev",
    "polynomial",
    "refractive_index",
    "retro",
    "sellmeier",
    "sellmeier2",
    "sellmeier_derivatives",
    "wavelength_um",
];

const EXACT_PLAN: [&str; 4] = ["find", "material", "parse_formula", "parse_tabulated"];

fn names(all: Vec<Row>) -> Vec<String> {
    let mut v: Vec<String> = all.into_iter().map(|r| r.function).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn the_files_hold_the_plan() {
    assert_eq!(names(rows::<f64>()), FLOAT_PLAN, "values.tsv");
    assert_eq!(names(rows::<f32>()), FLOAT_PLAN, "values_f32.tsv");
    assert_eq!(names(exact_rows()), EXACT_PLAN, "exact.tsv");
}

fn check_error(r: &Row) {
    let e = r.error.as_deref().unwrap_or("");
    assert!(e == "NoValue" || e.starts_with("InvalidInput:"), "{r:?}");
}

#[test]
fn value_rows_have_a_bound_and_error_rows_have_none() {
    for r in rows::<f64>().iter().chain(&rows::<f32>()) {
        if r.error.is_none() {
            assert!(r.k >= 16.0, "{r:?}");
            assert_eq!(r.o.len(), r.scale.len(), "{r:?}");
            assert!(
                r.o.iter().zip(&r.scale).all(|(o, s)| *s >= o.abs()),
                "{r:?}"
            );
            assert!(r.x.as_ref().is_none_or(|x| x.len() == r.o.len()), "{r:?}");
        } else {
            assert!(r.o.is_empty() && r.k.is_nan() && r.x.is_none(), "{r:?}");
            check_error(r);
        }
    }
    for r in exact_rows() {
        if r.error.is_none() {
            assert!(!r.value.is_empty(), "{r:?}");
        } else {
            assert!(r.value.is_empty(), "{r:?}");
            check_error(&r);
        }
    }
}

fn has(all: &[Row], function: &str, test: impl Fn(&Row) -> bool) -> bool {
    all.iter().any(|r| r.function == function && test(r))
}

/// The hard cases of `PLAN.md` have rows: a wavelength within 2^-30 of a resonance (value)
/// and at it (`NoValue`); `n^2 <= 0` (`NoValue`); a metal-like permittivity with
/// `|eps1| >> eps2`; `n` close to `k`; a pole of formula 6 within 2^-20; a table node.
#[test]
fn the_hard_cases_have_rows() {
    let f64_rows = rows::<f64>();
    for all in [&f64_rows, &rows::<f32>()] {
        assert!(has(all, "sellmeier", |r| r.error.as_deref() == Some("NoValue")));
        assert!(has(all, "lorentz", |r| r.error.as_deref() == Some("NoValue")));
        assert!(has(all, "retro", |r| r.error.as_deref() == Some("NoValue")));
        assert!(has(all, "interpolate_nk", |r| r.error.is_none()
            && r.args[0].to_bits() == r.args[1].to_bits()));
    }
    let near = |r: &Row| {
        r.error.is_none() && r.args.len() == 4 && {
            let off = (r.args[0] - r.args[3]).abs() / r.args[3];
            off > 0.0 && off < 1e-8
        }
    };
    assert!(has(&f64_rows, "sellmeier", near));
    assert!(has(&f64_rows, "sellmeier_derivatives", near));
    assert!(has(&f64_rows, "nk_from_permittivity", |r| {
        r.error.is_none() && r.args[0] < -1e5 && r.args[1] < 1e-2
    }));
    assert!(has(&f64_rows, "permittivity_from_nk", |r| {
        let d = (r.args[0] - r.args[1]).abs();
        r.error.is_none() && d > 0.0 && d < 1e-8
    }));
    assert!(has(&f64_rows, "gas", |r| r.error.is_none()
        && r.args[0] > 0.13
        && r.args[0] < 0.14));
}

/// The oracle replays itself: a lookup of the fixture values passes every row of `cauchy`
/// and of `find` (this also keeps every helper of `tests/common/` in use in this test file).
#[test]
fn the_oracle_replays() {
    let table: HashMap<String, Result<Vec<f64>, String>> = rows::<f64>()
        .into_iter()
        .filter(|r| r.function == "cauchy")
        .map(|r| (r.text.clone(), r.error.clone().map_or(Ok(r.o), Err)))
        .collect();
    let report = common::replay::<f64, _>("cauchy", |_, s| match table.get(s) {
        Some(Ok(o)) => Ok(Out::Values(o.clone())),
        Some(Err(e)) if e == "NoValue" => Err(Error::NoValue { reason: "fixture" }),
        Some(Err(e)) => Err(Error::InvalidInput {
            name: if e.ends_with(":lambda") {
                "lambda"
            } else if e.ends_with(":a") {
                "a"
            } else {
                "terms"
            },
            reason: "fixture",
        }),
        None => panic!("no row {s}"),
    });
    assert_eq!(report.counts(), (20, 10, 10));
    let words: HashMap<String, String> = exact_rows()
        .into_iter()
        .filter(|r| r.function == "find")
        .map(|r| (r.text, r.value))
        .collect();
    let report = common::replay::<f64, _>("find", |_, s| Ok(Out::Text(words[s].clone())));
    assert_eq!(report.counts(), (18, 0, 0));
}
