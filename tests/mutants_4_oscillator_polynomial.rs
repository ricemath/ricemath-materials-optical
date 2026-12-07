//! Boundary checks for the oscillator and polynomial mutation audit (row 4).
//!
//! The three uncaught mutants of this row are equivalent (see
//! `docs/mutants/4-oscillator-polynomial.md`); these tests pin the boundary behavior
//! that the equivalence argument relies on.

use ricemath_materials_optical::oscillator::tauc_lorentz;
use ricemath_materials_optical::{Error, Float};

fn loss_at_gap_is_positive_zero<T: Float>() {
    // Test numbers: energy exactly at the gap, a finite evaluation.
    let gap = T::HALF;
    let got = tauc_lorentz(gap, T::TWO, T::ONE, T::TWO, T::HALF, gap).unwrap();
    assert!(got.re.is_finite());
    assert_eq!(got.im.to_f64().to_bits(), 0.0_f64.to_bits());
}

/// Given an energy exactly at the gap, when evaluated, then the loss is positive zero.
#[test]
fn tauc_lorentz_loss_at_gap_is_positive_zero() {
    loss_at_gap_is_positive_zero::<f64>();
    loss_at_gap_is_positive_zero::<f32>();
}

fn zero_denominator_at_gap_is_rejected<T: Float>(c: f64) {
    // Test numbers: energy = e0 = eg and a width whose square underflows, so the
    // normalized denominator is zero; the real part is then not finite.
    let got = tauc_lorentz(T::ONE, T::TWO, T::ONE, T::ONE, T::from_f64(c), T::ONE);
    assert!(matches!(got, Err(Error::NoValue { .. })), "{got:?}");
}

/// Given energy = e0 = eg and an underflowing width, when evaluated, then `NoValue` is returned.
#[test]
fn tauc_lorentz_zero_denominator_at_gap_is_rejected() {
    zero_denominator_at_gap_is_rejected::<f64>(1.0e-200);
    zero_denominator_at_gap_is_rejected::<f32>(1.0e-30);
}
