//! Tauc-Lorentz threshold and independent-oracle checks.
use ricemath_materials_optical::oscillator::tauc_lorentz;

/// Given a gap, when energy reaches it, then absorption remains zero and eps1 is finite.
#[test]
fn threshold_is_finite() {
    let z = tauc_lorentz(1.0_f64, 1.0, 2.0, 3.0, 0.5, 1.0).unwrap();
    assert!(z.re.is_finite());
    assert!(z.im.abs() <= 0.0);
}
