//! Given independent measurements, when a remaining dispersion form runs, then its
//! nominal bits and first-order deviation agree with the plain and analytic calls.
use ricemath_materials_optical::{cauchy, forms, polynomial, uncertain::Measured};

#[test]
fn fixed_forms_preserve_bits_and_coefficient_slopes() {
    macro_rules! check {
        ($module:ident, $plain:ident, $form:ident, $c:expr, $slope:expr) => {{
            let c: [f64; _] = $c;
            let mut measured = c.map(Measured::exact);
            measured[0] = Measured::new(c[0], 0.01).unwrap();
            let result = $module::$form(Measured::exact(2.0), &measured).unwrap();
            let value = $module::$plain(2.0, &c).unwrap();
            assert_eq!(result.value.to_bits(), value.to_bits());
            let expected: f64 = $slope(value) * 0.01;
            assert!((result.std_dev - expected).abs() <= 1e-6 * expected.abs());
        }};
    }
    check!(cauchy, herzberger, herzberger_u, [1.5, 0.01, 0.0, 0.0, 0.0, 0.0], |_| 1.0);
    check!(forms, retro, retro_u, [0.1, 0.05, 0.25, 0.001], |n: f64| (n*n+2.0).powi(2)/(6.0*n));
    check!(forms, exotic, exotic_u, [2.0, 0.3, 0.25, 0.2, 0.4, 0.5], |n: f64| 0.5/n);
    check!(polynomial, formula4, formula4_u, [2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.1, -2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], |n: f64| 0.5/n);
}

#[test]
fn sum_forms_preserve_bits_and_match_analytic_slopes() {
    let terms = [[Measured::new(0.1, 0.01).unwrap(), Measured::exact(-2.0)]];
    let mut work = [[0.0_f64; 2]];
    let result = cauchy::cauchy_u(Measured::new(2.0, 0.02).unwrap(), Measured::new(1.5, 0.03).unwrap(), &terms, &mut work).unwrap();
    assert_eq!(result.value.to_bits(), ricemath_materials_optical::cauchy(2.0, 1.5, &work).unwrap().to_bits());
    let expected = 0.03_f64.hypot(0.25 * 0.01).hypot(-0.025 * 0.02);
    assert!((result.std_dev - expected).abs() < 1e-12);
    let terms = [[Measured::new(0.2, 0.01).unwrap(), Measured::new(3.0, 0.02).unwrap()]];
    let result = forms::gas_u(Measured::new(2.0, 0.02).unwrap(), Measured::new(0.1, 0.03).unwrap(), &terms, &mut work).unwrap();
    assert_eq!(result.value.to_bits(), forms::gas(2.0, 0.1, &work).unwrap().to_bits());
    let d = 2.75_f64;
    let expected = 0.03_f64.hypot(0.01/d).hypot(0.2*0.02/(d*d)).hypot(0.05*0.02/(d*d));
    assert!((result.std_dev - expected).abs() < 1e-12);
}
