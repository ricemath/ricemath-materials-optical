//! Regression tests for the oscillator, polynomial and tabulated mutation audit.

use ricemath_materials_optical::Float;
use ricemath_materials_optical::tabulated::interpolate_nk;

fn interior_node_bits<T: Float>() {
    // Test numbers: the large-to-small subtraction rounds away the upper value.
    // At the node the stored row is exact, independent of either adjacent slope.
    let large = T::from_f64(2.0_f64.powi(64));
    let table = [
        [T::ONE, large, large],
        [T::TWO, T::ONE, T::HALF],
        [T::from_f64(3.0), T::TWO, T::ONE],
    ];
    let got = interpolate_nk(T::TWO, &table).unwrap();
    assert_eq!(got.re.to_f64().to_bits(), 1.0_f64.to_bits());
    assert_eq!(got.im.to_f64().to_bits(), 0.5_f64.to_bits());
}

/// Given a node after a large drop, when queried exactly, then its stored bits survive.
#[test]
fn interior_node_after_large_drop_returns_stored_bits() {
    interior_node_bits::<f64>();
    interior_node_bits::<f32>();
}
