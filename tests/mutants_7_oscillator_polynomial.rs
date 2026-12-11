//! Boundary checks next to three mutants that no test can tell from the real code.
use ricemath_materials_optical::oscillator::tauc_lorentz;

#[test]
fn tauc_lorentz_at_the_gap_has_zero_absorption() {
    let eps = tauc_lorentz(1.0_f64, 1.0, 2.0, 3.0, 0.5, 1.0).unwrap();
    assert_eq!(eps.im.to_bits(), 0.0_f64.to_bits());
    let below = tauc_lorentz(0.5_f64, 1.0, 2.0, 3.0, 0.5, 1.0).unwrap();
    assert_eq!(below.im.to_bits(), 0.0_f64.to_bits());
}
