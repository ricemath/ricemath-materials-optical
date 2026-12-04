//! Regression tests for the oscillator, polynomial and tabulated mutation audit.

use ricemath_materials_optical::oscillator::tauc_lorentz;
use ricemath_materials_optical::tabulated::interpolate_nk;
use ricemath_materials_optical::{Error, Float};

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

fn absorption_at_gap<T: Float>() {
    let gap = T::ONE;
    let got = tauc_lorentz(gap, T::TWO, T::ONE, T::TWO, T::HALF, gap).unwrap();
    assert!(got.re.is_finite());
    assert_eq!(got.im.to_f64().to_bits(), 0.0_f64.to_bits());

    // Normalizing these equal energies underflows to zero; the real integral
    // has no finite value, irrespective of the absorption branch at equality.
    assert!(matches!(
        tauc_lorentz(
            T::MIN_POSITIVE,
            T::ONE,
            T::ONE,
            T::MAX,
            T::ONE,
            T::MIN_POSITIVE,
        ),
        Err(Error::NoValue { .. })
    ));
}

/// Given energy equal to the gap, when evaluated, then loss is +0 or the integral has no value.
#[test]
fn equal_gap_has_zero_loss_and_rejects_underflowed_normalization() {
    absorption_at_gap::<f64>();
    absorption_at_gap::<f32>();
}
