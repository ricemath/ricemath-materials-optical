//! Boundary checks for the oscillator and polynomial mutation audit (row 4).

use ricemath_materials_optical::oscillator::tauc_lorentz;
use ricemath_materials_optical::Float;

fn probe<T: Float>(c: f64) {
    let got = tauc_lorentz(T::ONE, T::TWO, T::ONE, T::ONE, T::from_f64(c), T::ONE);
    println!("{c:e} {got:?}");
}

#[test]
fn probe_den_zero() {
    probe::<f64>(1.0e-200);
    probe::<f32>(1.0e-30);
}
