//! Exact boundary regressions for the oscillator and Sellmeier mutation sites.

use ricemath_materials_optical::oscillator::tauc_lorentz;
use ricemath_materials_optical::{Error, sellmeier, sellmeier_derivatives};

/// Given equal wavelength and resonance, when either formula-1 API is called,
/// then the error identifies the pole, including for a zero-strength term.
#[test]
fn exact_sellmeier_pole_preserves_error_detail() {
    let pole = Error::NoValue {
        reason: "the wavelength is at a resonance of the model",
    };
    for strength in [0.0, 1.0] {
        assert_eq!(sellmeier(1.0_f64, 0.0, &[[strength, 1.0]]), Err(pole));
        assert_eq!(
            sellmeier_derivatives(1.0_f64, 0.0, &[[strength, 1.0]]),
            Err(pole)
        );
    }
    for strength in [0.0, 1.0] {
        assert_eq!(sellmeier(1.0_f32, 0.0, &[[strength, 1.0]]), Err(pole));
        assert_eq!(
            sellmeier_derivatives(1.0_f32, 0.0, &[[strength, 1.0]]),
            Err(pole)
        );
    }
}

/// Given energy exactly at the gap, when permittivity is evaluated,
/// then absorption is positive zero in both supported precisions.
#[test]
fn exact_tauc_gap_has_positive_zero_absorption() {
    let eps = tauc_lorentz(1.0_f64, 1.0, 2.0, 3.0, 0.5, 1.0).unwrap();
    assert!(eps.re.is_finite());
    assert_eq!(eps.im.to_bits(), 0.0_f64.to_bits());
    let eps = tauc_lorentz(1.0_f32, 1.0, 2.0, 3.0, 0.5, 1.0).unwrap();
    assert!(eps.re.is_finite());
    assert_eq!(eps.im.to_bits(), 0.0_f32.to_bits());
}
