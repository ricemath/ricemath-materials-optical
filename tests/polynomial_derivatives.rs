//! Polynomial derivative replay and properties (routes O, X and P).
use ricemath_materials_optical::polynomial::{polynomial, polynomial_derivatives, formula4, formula4_derivatives};
use ricemath_materials_optical::{Error, Float};

fn tiny_powers<T: Float>() {
    let terms = [[T::from_f64(0.25), T::ZERO], [T::from_f64(0.5), T::ONE]];
    let y = polynomial_derivatives(T::MIN_POSITIVE, T::ONE, &terms).unwrap();
    assert_eq!(y[0].to_f64().to_bits(), polynomial(T::MIN_POSITIVE, T::ONE, &terms).unwrap().to_f64().to_bits());
    assert!(y[1].to_f64() > 0.0);
    let mut c = [T::ZERO; 17];
    c[0] = T::ONE;
    c[9] = terms[0][0]; c[10] = terms[0][1];
    c[11] = terms[1][0]; c[12] = terms[1][1];
    let z = formula4_derivatives(T::MIN_POSITIVE, &c).unwrap();
    assert_eq!(y.map(Float::to_f64), z.map(Float::to_f64));
}

#[test]
fn constant_and_linear_at_tiny_wavelength() {
    tiny_powers::<f64>(); tiny_powers::<f32>();
}
