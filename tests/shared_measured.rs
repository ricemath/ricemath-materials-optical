//! The shared measured-value type of ricemath-core goes into the `_u` functions with no conversion.
use num_core::measured::Measured;
use ricemath_materials_optical::optical;
use ricemath_materials_optical::uncertain::UncertainError;

#[test]
fn shared_measured_goes_into_a_u_function() {
    let re = Measured::new(2.25_f64, 0.01).unwrap();
    let im = Measured::exact(0.0_f64);
    let out = optical::nk_from_permittivity_u(re, im).unwrap();
    assert!(out.re.is_ok());
}

#[test]
fn from_fraction_gives_an_exact_input() {
    let f = num_core::Fraction::new(9, 4).unwrap();
    let m = Measured::<f64>::from_fraction(f).unwrap();
    assert_eq!(m.value(), 2.25);
    assert_eq!(m.std_dev(), 0.0);
    let out = optical::nk_from_permittivity_u(m, Measured::exact(0.0)).unwrap();
    assert!(out.re.is_ok());
}

fn make(sd: f64) -> Result<Measured<f64>, UncertainError> {
    Ok(Measured::new(1.0, sd)?)
}

#[test]
fn shared_error_text_is_unchanged() {
    let e = make(-1.0).unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "" });
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
}
