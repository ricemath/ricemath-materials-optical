//! Generated KK oracle rows and sign properties for test-number tables.
use ricemath_materials_optical::tabulated::kk_eps1;

/// Given zero loss, when transformed, then the background is returned exactly.
#[test]
fn zero_loss_is_background() {
    assert_eq!(kk_eps1(1.5_f64, 2.0, &[[1.0, 0.0], [2.0, 0.0]]).unwrap().to_bits(), 2.0_f64.to_bits());
}
