//! Boundary checks for the oscillator and polynomial mutation audit (row 5).
//!
//! The three uncaught mutants of this row are equivalent (see
//! `docs/mutants/5-oscillator-polynomial.md`); these tests pin the gap boundary from both sides.

use ricemath_materials_optical::oscillator::tauc_lorentz;

/// Given an energy one step above the gap, when evaluated, then the loss is positive.
#[test]
fn tauc_lorentz_loss_just_above_gap_is_positive() {
    // Test numbers: gap 0.5, energy the next f64 above it.
    let gap = 0.5_f64;
    let above = f64::from_bits(gap.to_bits() + 1);
    let got = tauc_lorentz(above, 2.0, 1.0, 2.0, 0.5, gap).unwrap();
    assert!(got.re.is_finite());
    assert!(got.im > 0.0, "{got:?}");
}

/// Given an energy one step below the gap, when evaluated, then the loss is positive zero.
#[test]
fn tauc_lorentz_loss_just_below_gap_is_positive_zero() {
    // Test numbers: gap 0.5, energy the next f64 below it.
    let gap = 0.5_f64;
    let below = f64::from_bits(gap.to_bits() - 1);
    let got = tauc_lorentz(below, 2.0, 1.0, 2.0, 0.5, gap).unwrap();
    assert!(got.re.is_finite());
    assert_eq!(got.im.to_bits(), 0.0_f64.to_bits());
}
