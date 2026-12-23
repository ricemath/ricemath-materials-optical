//! Validation of measured inputs and covariance propagation.
use ricemath_materials_optical::{
    derived,
    uncertain::{Measured, UncertainError},
};

#[test]
fn measured_and_group_index_covariance() -> Result<(), UncertainError> {
    assert!(Measured::new(1.0, -0.1).is_err());
    let result = derived::group_index_u(
        Measured::exact(2.0_f64),
        Measured::new(1.5, 0.1)?,
        Measured::exact(-0.25),
    )?;
    assert_eq!(result.value.to_bits(), 2.0_f64.to_bits());
    assert!((result.std_dev - 0.1).abs() < 1e-15);
    let result = derived::group_index_propagate([2.0, 1.5, -0.25], [0.1; 3], None)?;
    assert_eq!(result.gradient, [0.25, 1.0, -2.0]);
    Ok(())
}
