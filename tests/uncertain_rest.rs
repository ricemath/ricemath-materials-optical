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
            assert!((result.std_dev - expected).abs() <= 1e-7 * expected.abs());
        }};
    }
    check!(
        cauchy,
        herzberger,
        herzberger_u,
        [1.5, 0.01, 0.0, 0.0, 0.0, 0.0],
        |_| 1.0
    );
    check!(forms, retro, retro_u, [0.1, 0.05, 0.25, 0.001], |n: f64| (n
        * n
        + 2.0)
        .powi(2)
        / (6.0 * n));
    check!(
        forms,
        exotic,
        exotic_u,
        [2.0, 0.3, 0.25, 0.2, 0.4, 0.5],
        |n: f64| 0.5 / n
    );
    check!(
        polynomial,
        formula4,
        formula4_u,
        [
            2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.1, -2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0
        ],
        |n: f64| 0.5 / n
    );
}

#[test]
fn sum_forms_preserve_bits_and_match_analytic_slopes() {
    let terms = [[Measured::new(0.1, 0.01).unwrap(), Measured::exact(-2.0)]];
    let mut work = [[0.0_f64; 2]];
    let result = cauchy::cauchy_u(
        Measured::new(2.0, 0.02).unwrap(),
        Measured::new(1.5, 0.03).unwrap(),
        &terms,
        &mut work,
    )
    .unwrap();
    assert_eq!(
        result.value.to_bits(),
        cauchy(2.0, 1.5, &work).unwrap().to_bits()
    );
    let expected = 0.03_f64.hypot(0.25 * 0.01).hypot(-0.025 * 0.02);
    assert!((result.std_dev - expected).abs() < 1e-12);
    let terms = [[
        Measured::new(0.2, 0.01).unwrap(),
        Measured::new(3.0, 0.02).unwrap(),
    ]];
    let result = forms::gas_u(
        Measured::new(2.0, 0.02).unwrap(),
        Measured::new(0.1, 0.03).unwrap(),
        &terms,
        &mut work,
    )
    .unwrap();
    assert_eq!(
        result.value.to_bits(),
        forms::gas(2.0, 0.1, &work).unwrap().to_bits()
    );
    let d = 2.75_f64;
    let expected = 0.03_f64
        .hypot(0.01 / d)
        .hypot(0.2 * 0.02 / (d * d))
        .hypot(0.05 * 0.02 / (d * d));
    assert!((result.std_dev - expected).abs() < 1e-12);
}

#[test]
fn invalid_domains_short_buffers_exact_inputs_and_f32() {
    let exact = Measured::exact;
    assert!(
        cauchy::cauchy_u(
            exact(2.0),
            exact(1.5),
            &[[exact(0.1), exact(-2.0)]],
            &mut []
        )
        .is_err()
    );
    assert!(
        forms::gas_u(
            exact(2.0),
            exact(0.1),
            &[[exact(0.2), exact(0.25)]],
            &mut [[0.0; 2]]
        )
        .is_err()
    );
    assert!(forms::retro_u(exact(-1.0), &[exact(0.0); 4]).is_err());
    let c = [1.5_f32, 0.01, 0.0, 0.0, 0.0, 0.0];
    let result = cauchy::herzberger_u(Measured::exact(2.0_f32), &c.map(Measured::exact)).unwrap();
    assert_eq!(
        result.value.to_bits(),
        cauchy::herzberger(2.0, &c).unwrap().to_bits()
    );
    assert_eq!(result.std_dev.to_bits(), 0.0_f32.to_bits());
    let result =
        forms::gas_u(Measured::new(0.01, 0.01).unwrap(), exact(1.5), &[], &mut []).unwrap();
    assert!(result.warning.is_some());
    // Uncertain fields cannot be constructed with negative or nonfinite deviations.
    assert!(Measured::new(1.0, -0.1).is_err());
    assert!(Measured::new(1.0, f64::NAN).is_err());
}

#[test]
fn all_23_named_functions_have_a_form_or_a_permitted_reason() {
    let modules = [
        ("brendel_bormann", "brendel_bormann"),
        (
            "cauchy",
            "cauchy herzberger cauchy_derivatives herzberger_derivatives",
        ),
        (
            "forms",
            "gas retro exotic gas_derivatives retro_derivatives exotic_derivatives",
        ),
        ("formula", "evaluate"),
        ("oscillator", "lorentz drude_lorentz"),
        (
            "polynomial",
            "polynomial formula4 polynomial_derivatives formula4_derivatives",
        ),
        ("sellmeier", "sellmeier sellmeier2 sellmeier_derivatives"),
        ("tabulated", "interpolate_nk kk_eps1"),
    ];
    let mut count = 0;
    for (module, names) in modules {
        let list = std::fs::read_to_string(format!("docs/number-forms/{module}.tsv")).unwrap();
        for name in names.split_whitespace() {
            let row = list
                .lines()
                .find(|line| line.starts_with(&format!("{name}\t")))
                .unwrap();
            let fields: Vec<_> = row.split('\t').collect();
            assert!(
                fields[3] == "yes"
                    || fields[8] == "uncertain: list input, use Monte Carlo of the caller"
                    || fields[8] == "uncertain: derivative form is part of the propagation",
                "{module}::{name}"
            );
            count += 1;
        }
    }
    assert_eq!(count, 23);
}

#[test]
fn fixed_array_forms_match_fixed_seed_monte_carlo() {
    // A bounded symmetric uniform distribution has known variance 1/3.
    // Small deviations keep the sampling test in the first-order regime.
    fn compare<const N: usize>(
        c: [f64; N],
        plain: impl Fn(f64, &[f64; N]) -> f64,
        measured: impl Fn(Measured<f64>, &[Measured<f64>; N]) -> f64,
    ) {
        let sigma = 1e-6;
        let expected = measured(
            Measured::new(2.0, sigma).unwrap(),
            &c.map(|v| Measured::new(v, sigma).unwrap()),
        );
        let nominal = plain(2.0, &c);
        let mut state = 739_391_u32;
        let mut draw = || {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (2.0 * f64::from(state) / f64::from(u32::MAX) - 1.0) * 3.0_f64.sqrt() * sigma
        };
        let mut sum = 0.0;
        let mut squares = 0.0;
        for _ in 0..12000 {
            let wavelength = 2.0 + draw();
            let coefficients = c.map(|v| v + draw());
            let delta = plain(wavelength, &coefficients) - nominal;
            sum += delta;
            squares += delta * delta;
        }
        let observed = (squares / 12000.0 - (sum / 12000.0).powi(2)).sqrt();
        assert!(
            (observed / expected - 1.0).abs() < 0.03,
            "{observed} {expected}"
        );
    }
    compare(
        [1.5, 0.01, 0.001, 0.0001, 0.00001, 0.000_001],
        |l, c| cauchy::herzberger(l, c).unwrap(),
        |l, c| cauchy::herzberger_u(l, c).unwrap().std_dev,
    );
    compare(
        [0.1, 0.05, 0.25, 0.001],
        |l, c| forms::retro(l, c).unwrap(),
        |l, c| forms::retro_u(l, c).unwrap().std_dev,
    );
    compare(
        [2.0, 0.3, 0.25, 0.2, 0.4, 0.5],
        |l, c| forms::exotic(l, c).unwrap(),
        |l, c| forms::exotic_u(l, c).unwrap().std_dev,
    );
    compare(
        [
            2.0, 0.1, 2.0, 0.5, 2.0, 0.2, 2.0, 0.6, 2.0, 0.1, -2.0, 0.01, -1.0, 0.01, 1.0, 0.001,
            2.0,
        ],
        |l, c| polynomial::formula4(l, c).unwrap(),
        |l, c| polynomial::formula4_u(l, c).unwrap().std_dev,
    );
}
