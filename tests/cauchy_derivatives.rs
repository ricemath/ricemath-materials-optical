//! Independent fixture replay and derivative properties (routes O, X and P).
use ricemath_materials_optical::cauchy::{
    cauchy, cauchy_derivatives, conrady, conrady_derivatives, herzberger, herzberger_derivatives,
};

#[test]
fn constants_have_zero_derivatives() {
    assert_eq!(cauchy_derivatives(1.0_f64, 1.5, &[]).unwrap(), [1.5, 0.0, 0.0]);
    assert_eq!(conrady_derivatives(1.0_f32, 1.5, 0.0, 0.0).unwrap(), [1.5, 0.0, 0.0]);
    assert_eq!(herzberger_derivatives(1.0_f64, &[1.5, 0.0, 0.0, 0.0, 0.0, 0.0]).unwrap(), [1.5, 0.0, 0.0]);
}
