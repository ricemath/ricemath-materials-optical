//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_materials_optical::batch::{absorption_coefficient_batch, photon_energy_ev_batch};
use ricemath_materials_optical::cauchy::{
    cauchy_derivatives, conrady_derivatives, herzberger_derivatives,
};
use ricemath_materials_optical::forms::{exotic_derivatives, gas_derivatives, retro_derivatives};
use ricemath_materials_optical::optical::{
    extinction_coefficient, frequency_thz, wavelength_from_frequency_um,
    wavelength_from_wavenumber_um, wavenumber_per_cm,
};
use ricemath_materials_optical::oscillator::tauc_lorentz;
use ricemath_materials_optical::polynomial::{formula4_derivatives, polynomial_derivatives};
use ricemath_materials_optical::tabulated::kk_eps1;
use ricemath_materials_optical::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

/// A batch with an error in one element counts as an error of the call.
fn elements(out: [Result<f64, Error>; 2]) -> Result<[f64; 2], String> {
    let [first, second] = out;
    Ok([
        first.map_err(|e| format!("{e:?}"))?,
        second.map_err(|e| format!("{e:?}"))?,
    ])
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

#[test]
fn conversions() {
    sweeps! {
        photon_energy_ev(x = 0.5) => photon_energy_ev(x);
        wavelength_um(x = 2.0) => wavelength_um(x);
        frequency_thz(x = 0.5) => frequency_thz(x);
        wavelength_from_frequency_um(x = 300.0) => wavelength_from_frequency_um(x);
        wavenumber_per_cm(x = 0.5) => wavenumber_per_cm(x);
        wavelength_from_wavenumber_um(x = 5000.0) => wavelength_from_wavenumber_um(x);
        absorption_coefficient(k = 0.1, l = 0.5) => absorption_coefficient(k, l);
        extinction_coefficient(a = 100.0, l = 0.5) => extinction_coefficient(a, l);
        permittivity_from_nk(n = 1.5, k = 0.1) => permittivity_from_nk(n, k);
        nk_from_permittivity(re = 2.0, im = 0.2) => nk_from_permittivity(Complex::new(re, im));
        group_index(l = 0.5, n = 1.5, d = -0.1) => group_index(l, n, d);
        abbe_number(d = 1.52, f = 1.53, c = 1.51) => abbe_number(d, f, c);
        group_velocity_dispersion(l = 0.5, d = 0.2) => group_velocity_dispersion(l, d);
        dispersion_parameter(l = 0.5, d = 0.2) => dispersion_parameter(l, d);
    }
}

#[test]
fn series_models() {
    sweeps! {
        sellmeier(l = 0.6, a = 0.0, b = 0.7, c = 0.07) => sellmeier(l, a, &[[b, c]]);
        sellmeier2(l = 0.6, a = 0.0, b = 0.7, c = 0.07) => sellmeier2(l, a, &[[b, c]]);
        sellmeier_derivatives(l = 0.6, a = 0.0, b = 0.7, c = 0.07) => sellmeier_derivatives(l, a, &[[b, c]]);
        polynomial(l = 0.6, a = 1.0, b = 0.7, c = 2.0) => polynomial(l, a, &[[b, c]]);
        polynomial_derivatives(l = 0.6, a = 1.0, b = 0.7, c = 2.0) => polynomial_derivatives(l, a, &[[b, c]]);
        cauchy(l = 0.6, a = 1.5, b = 0.01, c = 2.0) => cauchy(l, a, &[[b, c]]);
        cauchy_derivatives(l = 0.6, a = 1.5, b = 0.01, c = 2.0) => cauchy_derivatives(l, a, &[[b, c]]);
        gas(l = 0.6, a = 0.0, b = 0.7, c = 0.07) => gas(l, a, &[[b, c]]);
        gas_derivatives(l = 0.6, a = 0.0, b = 0.7, c = 0.07) => gas_derivatives(l, a, &[[b, c]]);
        conrady(l = 0.6, a = 1.5, b = 0.01, c = 0.001) => conrady(l, a, b, c);
        conrady_derivatives(l = 0.6, a = 1.5, b = 0.01, c = 0.001) => conrady_derivatives(l, a, b, c);
        herzberger(l = 0.6, a = 1.5, b = 0.01, c = 0.001, d = 0.001, e = 0.0001, f = 0.0001) => herzberger(l, &[a, b, c, d, e, f]);
        herzberger_derivatives(l = 0.6, a = 1.5, b = 0.01, c = 0.001, d = 0.001, e = 0.0001, f = 0.0001) => herzberger_derivatives(l, &[a, b, c, d, e, f]);
        retro(l = 0.6, a = 0.2, b = 0.01, c = 0.1, d = 0.01) => retro(l, &[a, b, c, d]);
        retro_derivatives(l = 0.6, a = 0.2, b = 0.01, c = 0.1, d = 0.01) => retro_derivatives(l, &[a, b, c, d]);
        exotic(l = 0.6, a = 1.5, b = 0.01, c = 0.1, d = 0.01, e = 0.5, f = 0.1) => exotic(l, &[a, b, c, d, e, f]);
        exotic_derivatives(l = 0.6, a = 1.5, b = 0.01, c = 0.1, d = 0.01, e = 0.5, f = 0.1) => exotic_derivatives(l, &[a, b, c, d, e, f]);
        formula4(l = 0.6, a = 1.5, b = 0.01, c = 0.1, d = 0.01, e = 0.5, f = 0.1) => formula4(l, &[a, b, c, d, e, f, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
        formula4_derivatives(l = 0.6, a = 1.5, b = 0.01, c = 0.1, d = 0.01, e = 0.5, f = 0.1) => formula4_derivatives(l, &[a, b, c, d, e, f, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
        evaluate_sellmeier(l = 0.6, a = 0.0, b = 0.7, c = 0.07) => evaluate(1, &[a, b, c], l);
        evaluate_herzberger(l = 0.6, a = 1.5, b = 0.01, c = 0.001) => evaluate(7, &[a, b, c], l);
    }
}

#[test]
fn oscillators_and_tables() {
    sweeps! {
        drude(w = 1.0, e = 1.0, p = 9.0, g = 0.1) => drude(w, e, p, g);
        lorentz(w = 1.0, e = 1.0, f = 0.5, w0 = 2.0, g = 0.1) => lorentz(w, e, &[[f, w0, g]]);
        drude_lorentz(w = 1.0, p = 9.0, f0 = 0.5, g0 = 0.1, f = 0.5, w0 = 2.0, g = 0.1) => drude_lorentz(w, p, f0, g0, &[[f, w0, g]]);
        brendel_bormann(w = 1.0, p = 9.0, f0 = 0.5, g0 = 0.1, f = 0.5, w0 = 2.0, g = 0.1, s = 0.2) => brendel_bormann(w, p, f0, g0, &[[f, w0, g, s]]);
        tauc_lorentz(e = 2.0, i = 1.0, a = 50.0, e0 = 3.0, c = 1.0, g = 1.5) => tauc_lorentz(e, i, a, e0, c, g);
        interpolate_nk(l = 0.55, l1 = 0.5, n1 = 1.5, k1 = 0.1, l2 = 0.6, n2 = 1.4, k2 = 0.2) => interpolate_nk(l, &[[l1, n1, k1], [l2, n2, k2]]);
        kk_eps1(e = 2.0, i = 1.0, e1 = 1.0, k1 = 0.5, e2 = 3.0, k2 = 0.4) => kk_eps1(e, i, &[[e1, k1], [e2, k2]]);
        refractive_index(l = 0.6) => refractive_index(material(0).unwrap(), l);
    }
}

#[test]
fn batches() {
    sweeps! {
        photon_energy_ev_batch(l = 0.5, m = 1.0) => {
            let mut out = [Ok(0.0); 2];
            photon_energy_ev_batch(&[l, m], &mut out).map_err(|e| format!("{e:?}")).and_then(|()| elements(out))
        };
        absorption_coefficient_batch(k = 0.1, l = 0.5, m = 1.0) => {
            let mut out = [Ok(0.0); 2];
            absorption_coefficient_batch(&[k, k], &[l, m], &mut out).map_err(|e| format!("{e:?}")).and_then(|()| elements(out))
        };
    }
}

#[test]
fn whole_numbers_and_text() {
    let _ = batch_kernel();
    for index in [0, 1, usize::MAX, usize::MAX - 1, 12, 13] {
        let _ = material(index);
    }
    for formula in 0..=u8::MAX {
        for lambda in SPECIAL {
            run("evaluate", &[lambda], || {
                evaluate(formula, &[1.0, 0.7, 0.07], lambda)
            });
        }
    }
    for text in [
        "",
        "NaN",
        "inf",
        "-inf",
        "1e999",
        "formula",
        "\u{0}",
        "9 nan nan",
        "1 1 inf",
        "-0 -0",
    ] {
        let _ = find(text);
        run("parse_formula", &[], || parse_formula::<f64>(text));
        let mut out = [[0.0; 3]; 2];
        run("parse_tabulated", &[], || {
            parse_tabulated::<f64>(text, &mut out)
        });
    }
}

#[test]
fn empty_lists_and_wrong_lengths() {
    let l = 0.6;
    run("sellmeier", &[l], || sellmeier(l, 0.0, &[]));
    run("cauchy", &[l], || cauchy(l, 1.5, &[]));
    run("polynomial", &[l], || polynomial(l, 1.0, &[]));
    run("lorentz", &[l], || lorentz(l, 1.0, &[]));
    run("drude_lorentz", &[l], || {
        drude_lorentz(l, 9.0, 0.5, 0.1, &[])
    });
    run("brendel_bormann", &[l], || {
        brendel_bormann(l, 9.0, 0.5, 0.1, &[])
    });
    run("interpolate_nk", &[l], || interpolate_nk(l, &[]));
    run("kk_eps1", &[l], || kk_eps1(l, 1.0, &[]));
    run("kk_eps1", &[l], || kk_eps1(l, 1.0, &[[1.0, 1.0]]));
    run("interpolate_nk", &[l], || {
        interpolate_nk(l, &[[1.0, 1.0, 1.0]])
    });
    for n in 0..20 {
        let c = [0.5; 20];
        run("evaluate", &[l], || evaluate(1, &c[..n], l));
        run("evaluate", &[l], || evaluate(4, &c[..n], l));
    }
    let mut short = [Ok(0.0); 1];
    run("photon_energy_ev_batch", &[], || {
        photon_energy_ev_batch(&[1.0, 2.0], &mut short)
    });
    run("absorption_coefficient_batch", &[], || {
        absorption_coefficient_batch(&[1.0], &[1.0, 2.0], &mut short)
    });
    let mut none: [Result<f64, Error>; 0] = [];
    run("photon_energy_ev_batch", &[], || {
        photon_energy_ev_batch(&[], &mut none)
    });
    let mut table = [[0.0; 3]; 0];
    run("parse_tabulated", &[], || {
        parse_tabulated::<f64>("1 2 3", &mut table)
    });
}
