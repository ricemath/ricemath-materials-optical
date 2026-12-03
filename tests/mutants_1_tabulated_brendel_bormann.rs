//! Tests that pin boundary and operator behaviour found by mutation testing in the table
//! interpolation, the Kramers-Kronig integral, the Brendel-Bormann model, the formula reader and
//! the power-term derivatives. All numbers are chosen so the exact result is known.

use ricemath_materials_optical::Error;
use ricemath_materials_optical::brendel_bormann::brendel_bormann;
use ricemath_materials_optical::cauchy::cauchy_derivatives;
use ricemath_materials_optical::forms::{gas, retro};
use ricemath_materials_optical::loader::parse_formula;
use ricemath_materials_optical::polynomial::polynomial_derivatives;
use ricemath_materials_optical::tabulated::{interpolate_nk, kk_eps1};

fn is_no_value<V>(r: &Result<V, Error>) -> bool {
    matches!(r, Err(Error::NoValue { .. }))
}

#[test]
fn interpolate_hits_interior_node_exactly() {
    // Non-dyadic values: the end of the previous segment (t = 1) would not reproduce the node.
    let table = [
        [1.0_f64, 1.1, 0.3],
        [2.0, 1.7, 0.1],
        [3.0, 1.3, 0.7],
        [4.0, 1.9, 0.2],
    ];
    for row in &table[..3] {
        let v = interpolate_nk(row[0], &table).unwrap();
        assert_eq!(v.re.to_bits(), row[1].to_bits());
        assert_eq!(v.im.to_bits(), row[2].to_bits());
    }
}

#[test]
fn kk_endpoint_with_loss_has_no_value() {
    let first_loss = [[1.0_f64, 0.5], [2.0, 0.0], [3.0, 0.0]];
    let last_loss = [[1.0_f64, 0.0], [2.0, 0.0], [3.0, 0.5]];
    let divergent = Err(Error::NoValue {
        reason: "the endpoint integral diverges",
    });
    assert_eq!(kk_eps1(1.0, 1.0, &first_loss), divergent);
    assert_eq!(kk_eps1(3.0, 1.0, &last_loss), divergent);
    // Zero loss at the endpoint is a value; an endpoint with loss is fine at another energy.
    assert!(kk_eps1(1.0, 1.0, &last_loss).is_ok());
    assert!(kk_eps1(3.0, 1.0, &first_loss).is_ok());
    assert!(kk_eps1(2.0, 1.0, &first_loss).is_ok());
}

#[test]
fn brendel_bormann_skips_zero_terms() {
    // omega^2 underflows to 0, so any term that is evaluated gives NaN and an error.
    let omega = 1e-200_f64;
    assert_eq!(brendel_bormann(omega, 1.0, 0.0, 0.5, &[]).unwrap().re, 1.0);
    assert_eq!(brendel_bormann(omega, 0.0, 1.0, 0.5, &[]).unwrap().re, 1.0);
    // Oscillator with zero strength, or zero plasma frequency, is skipped.
    assert_eq!(
        brendel_bormann(omega, 1.0, 0.0, 0.0, &[[0.0, 1.0, 0.0, 1.0]])
            .unwrap()
            .re,
        1.0
    );
    assert_eq!(
        brendel_bormann(omega, 0.0, 0.0, 0.0, &[[1.0, 1.0, 0.0, 1.0]])
            .unwrap()
            .re,
        1.0
    );
}

#[test]
fn brendel_bormann_continued_fraction_boundary() {
    // With zero damping and resonance, both arguments of the Faddeeva function are real and
    // equal to omega / (sqrt(2) sigma) = 12 exactly. The integral form (used up to and
    // including |z| = 12) has a nonzero real part; the continued fraction has exactly zero.
    let w = 2.0_f64.sqrt();
    let omega = 12.0 * w;
    assert_eq!(omega / w, 12.0);
    let eps = brendel_bormann(omega, 1.0, 0.0, 0.0, &[[1.0, 0.0, 0.0, 1.0]]).unwrap();
    assert_ne!(eps.im.to_bits(), 0.0_f64.to_bits());
}

#[test]
fn derivatives_with_unit_exponent_and_subnormal_wavelength() {
    // lambda^-1 overflows, so a second-derivative term for exponent 1 must be skipped.
    let lambda = 1e-310_f64;
    let c = cauchy_derivatives(lambda, 1.0, &[[2.0, 1.0]]).unwrap();
    assert_eq!(c[1], 2.0);
    assert_eq!(c[2], 0.0);
    let p = polynomial_derivatives(lambda, 1.0, &[[2.0, 1.0]]).unwrap();
    assert_eq!(p[1], 1.0);
    assert_eq!(p[2], -1.0);
}

#[test]
fn zero_square_or_index_is_no_value() {
    assert!(is_no_value(&gas(1.0_f64, -1.0, &[])));
    assert!(gas(1.0_f64, -0.5, &[]).is_ok());
    // r = -1/2 gives n^2 = 0 exactly.
    assert!(is_no_value(&retro(1.0_f64, &[-0.5, 0.0, 0.0, 0.0])));
}

#[test]
fn parse_formula_reads_every_number() {
    for k in 1..=9_u8 {
        let text =
            format!("DATA:\n- type: formula {k}\n  wavelength_range: 1 2\n  coefficients: 3\n");
        let entry = parse_formula::<f64>(&text).unwrap();
        assert_eq!(entry.formula, k);
    }
}
