//! Independent evaluations of the supplied formula places, using synthetic coefficients.
use ricemath_materials_optical::{
    cauchy, derived, forms, formula, optical, oscillator, polynomial,
};
use ricemath_materials_optical::{sellmeier, sellmeier_derivatives, sellmeier2, tabulated};

fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance * expected.abs().max(1.0),
        "actual {actual}, expected {expected}"
    );
}

fn derivatives(actual: [f64; 3], value: impl Fn(f64) -> f64) {
    let h = 0.0001;
    let center = value(2.0);
    let below = value(2.0 - h);
    let above = value(2.0 + h);
    let [n, dn, d2n] = actual;
    close(n, center, 2e-14);
    close(dn, (above - below) / (2.0 * h), 2e-7);
    close(d2n, (above - 2.0 * center + below) / (h * h), 2e-6);
}

// Given synthetic C1..C3, when formulas 1 and 2 are evaluated, then their
// squared-index equations and differentiated square-root relation hold.
#[test]
fn formulas_one_and_two() {
    let value = |l: f64| (1.0 + 0.25 + 0.4 * l * l / (l * l - 0.5 * 0.5)).sqrt();
    close(
        sellmeier(2.0, 0.25, &[[0.4, 0.5]]).unwrap(),
        value(2.0),
        2e-14,
    );
    close(
        sellmeier2(2.0, 0.25, &[[0.4, 0.25]]).unwrap(),
        value(2.0),
        2e-14,
    );
    derivatives(
        sellmeier_derivatives(2.0, 0.25, &[[0.4, 0.5]]).unwrap(),
        value,
    );
}

// Given two synthetic resonance terms and four powers, when formulas 3 and 4
// are evaluated, then the printed rational and power equations hold.
#[test]
fn formulas_three_and_four() {
    let value = |l: f64| (2.0 + 0.2 * l.powf(-2.0) + 0.1 * l.powf(1.5)).sqrt();
    let terms = [[0.2, -2.0], [0.1, 1.5]];
    close(polynomial(2.0, 2.0, &terms).unwrap(), value(2.0), 2e-14);
    derivatives(
        polynomial::polynomial_derivatives(2.0, 2.0, &terms).unwrap(),
        value,
    );
    let c = [
        2.0, 0.3, 1.5, 0.5, 2.0, 0.2, -1.0, 0.4, 3.0, 0.01, 2.0, 0.02, -2.0, 0.03, 1.0, 0.04, 0.5,
    ];
    let value = |l: f64| {
        (2.0 + 0.3 * l.powf(1.5) / (l * l - 0.5_f64.powf(2.0))
            + 0.2 * l.powf(-1.0) / (l * l - 0.4_f64.powf(3.0))
            + 0.01 * l.powf(2.0)
            + 0.02 * l.powf(-2.0)
            + 0.03 * l
            + 0.04 * l.powf(0.5))
        .sqrt()
    };
    close(polynomial::formula4(2.0, &c).unwrap(), value(2.0), 2e-14);
    derivatives(polynomial::formula4_derivatives(2.0, &c).unwrap(), value);
}

// Given the powers -1 and -3.5, when formula 5 and its specialization are
// evaluated, then Conrady agrees with that specialization and its derivatives.
#[test]
fn formula_five_and_conrady() {
    let value = |l: f64| 1.5 + 0.2 * l.powf(-1.0) + 0.3 * l.powf(-3.5);
    let terms = [[0.2, -1.0], [0.3, -3.5]];
    close(cauchy(2.0, 1.5, &terms).unwrap(), value(2.0), 2e-14);
    close(
        cauchy::conrady(2.0, 1.5, 0.2, 0.3).unwrap(),
        value(2.0),
        2e-14,
    );
    derivatives(cauchy::cauchy_derivatives(2.0, 1.5, &terms).unwrap(), value);
    derivatives(
        cauchy::conrady_derivatives(2.0, 1.5, 0.2, 0.3).unwrap(),
        value,
    );
}

// Given a two-pole gas and all six Herzberger terms, when formulas 6 and 7
// are evaluated, then the printed equations including 0.028 um^2 hold.
#[test]
fn formulas_six_and_seven() {
    let value = |l: f64| 1.0 + 0.1 + 0.2 / (3.0 - l.powf(-2.0)) + 0.3 / (4.0 - l.powf(-2.0));
    let terms = [[0.2, 3.0], [0.3, 4.0]];
    close(forms::gas(2.0, 0.1, &terms).unwrap(), value(2.0), 2e-14);
    derivatives(forms::gas_derivatives(2.0, 0.1, &terms).unwrap(), value);
    let c = [1.5, 0.2, 0.03, 0.004, 0.0005, 0.00006];
    let value = |l: f64| {
        let r = 1.0 / (l * l - 0.028);
        1.5 + 0.2 * r + 0.03 * r * r + 0.004 * l.powi(2) + 0.0005 * l.powi(4) + 0.00006 * l.powi(6)
    };
    close(cauchy::herzberger(2.0, &c).unwrap(), value(2.0), 2e-14);
    derivatives(cauchy::herzberger_derivatives(2.0, &c).unwrap(), value);
}

// Given formulas 8 and 9, when their implicit and rational forms are used,
// then index, derivatives and dispatcher use the same coefficient ordering.
#[test]
fn formulas_eight_and_nine() {
    let c = [0.1, 0.05, 0.25, 0.001];
    let value = |l: f64| {
        let r = 0.1 + 0.05 * l * l / (l * l - 0.25) + 0.001 * l * l;
        ((1.0 + 2.0 * r) / (1.0 - r)).sqrt()
    };
    let n = forms::retro(2.0, &c).unwrap();
    close(
        (n * n - 1.0) / (n * n + 2.0),
        0.1 + 0.05 * 4.0 / 3.75 + 0.001 * 4.0,
        2e-14,
    );
    derivatives(forms::retro_derivatives(2.0, &c).unwrap(), value);
    close(formula::evaluate(8, &c, 2.0).unwrap(), value(2.0), 2e-14);
    let c = [2.0, 0.3, 0.25, 0.2, 0.4, 0.5];
    let value =
        |l: f64| (2.0 + 0.3 / (l * l - 0.25) + 0.2 * (l - 0.4) / ((l - 0.4).powi(2) + 0.5)).sqrt();
    close(forms::exotic(2.0, &c).unwrap(), value(2.0), 2e-14);
    derivatives(forms::exotic_derivatives(2.0, &c).unwrap(), value);
    close(formula::evaluate(9, &c, 2.0).unwrap(), value(2.0), 2e-14);
}

// Given exact SI defining constants, when units are converted, then the
// frequency/energy products and both inverses satisfy the starting equations.
#[test]
fn si_conversion_equations() {
    let speed = 299_792_458.0;
    let h = 6.626_070_15e-34;
    let charge = 1.602_176_634e-19;
    let wavelength = 1.7;
    let frequency = optical::frequency_thz(wavelength).unwrap();
    close(frequency * 1e12 * wavelength * 1e-6, speed, 2e-15);
    close(
        optical::wavelength_from_frequency_um(frequency).unwrap(),
        wavelength,
        2e-15,
    );
    let energy = optical::photon_energy_ev(wavelength).unwrap();
    close(energy * charge / h, speed / (wavelength * 1e-6), 2e-15);
    close(optical::wavelength_um(energy).unwrap(), wavelength, 2e-15);
    // The task's final decimal digit and the existing constant encode identical f64 bits.
    assert_eq!(
        1.239_841_984_332_002_5_f64.to_bits(),
        1.239_841_984_332_002_6_f64.to_bits()
    );
}

// Given n(lambda)=1.5+0.2 lambda^2 in um, when k is differentiated in
// angular frequency, then beta2 obeys the chain rule and the D unit relation.
#[test]
fn dispersion_chain_rule() {
    let speed = 299.792_458; // um/ps, from the supplied SI definition
    let wavelength = 2.0;
    let omega = 2.0 * core::f64::consts::PI * speed / wavelength;
    let k = |w: f64| {
        let l = 2.0 * core::f64::consts::PI * speed / w;
        (1.5 + 0.2 * l * l) * w / speed
    };
    let step = omega * 0.0001;
    let beta = (k(omega + step) - 2.0 * k(omega) + k(omega - step)) / (step * step);
    let gvd = derived::group_velocity_dispersion(wavelength, 0.4).unwrap();
    close(gvd, beta * 1e9, 2e-7); // ps^2/um -> ps^2/km
    let d = derived::dispersion_parameter(wavelength, 0.4).unwrap();
    close(
        d,
        -2.0 * core::f64::consts::PI * speed * gvd / (wavelength * wavelength) * 1e-3,
        2e-15,
    );
}

// Given damped free and bound electrons, when susceptibility is calculated,
// then multiplying by the driven-equation denominator recovers the strength.
#[test]
fn oscillator_equation_residuals() {
    let eps = oscillator::lorentz(2.0, 1.5, &[[0.7, 3.0, 0.2]]).unwrap();
    // (eps-eps_inf) * (w0^2-omega^2-i gamma omega) = A.
    close((eps.re - 1.5) * 5.0 + eps.im * 0.4, 0.7, 2e-14);
    close(eps.im * 5.0 - (eps.re - 1.5) * 0.4, 0.0, 2e-14);
    let eps = oscillator::drude(2.0, 1.5, 3.0, 0.2).unwrap();
    close((eps.re - 1.5) * 4.0 - eps.im * 0.4, -9.0, 2e-14);
    close(eps.im * 4.0 + (eps.re - 1.5) * 0.4, 0.0, 2e-14);
    let eps = oscillator::drude_lorentz(2.0, 3.0, 0.4, 0.2, &[[0.7, 3.0, 0.2]]).unwrap();
    let free = oscillator::drude(2.0, 1.0, 3.0, 0.2).unwrap();
    let bound = oscillator::lorentz(2.0, 0.0, &[[0.7 * 9.0, 3.0, 0.2]]).unwrap();
    close(eps.re, 1.0 + 0.4 * (free.re - 1.0) + bound.re, 2e-14);
    close(eps.im, 0.4 * free.im + bound.im, 2e-14);
}

// Given constant loss on [1,3], when the symmetric principal-value limit
// is integrated, then KK agrees outside and inside the support and rejects divergence.
#[test]
fn kk_principal_value_equation() {
    let table = [[1.0, 0.4], [3.0, 0.4]];
    for energy in [0.5_f64, 2.0, 4.0] {
        // Integral of x*y/(x^2-E^2) = y/2 ln|x^2-E^2|.
        let integral = 0.2 * ((9.0 - energy * energy).abs() / (1.0 - energy * energy).abs()).ln();
        close(
            tabulated::kk_eps1(energy, 1.5, &table).unwrap(),
            1.5 + 2.0 / core::f64::consts::PI * integral,
            2e-14,
        );
    }
    assert!(tabulated::kk_eps1(1.0, 1.5, &table).is_err());
    let triangle = [[1.0, 0.0], [2.0, 0.4], [3.0, 0.0]];
    assert!(tabulated::kk_eps1(1.0, 1.5, &triangle).is_ok());
    assert!(tabulated::kk_eps1(2.0, 1.5, &triangle).is_ok());
    assert!(tabulated::kk_eps1(3.0, 1.5, &triangle).is_ok());
}
