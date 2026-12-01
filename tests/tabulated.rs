//! Tests of the table interpolation: the replay of every fixture row (routes O, X and P) and the
//! properties of route P.

mod common;

use common::Out;
use ricemath_materials_optical::tabulated::interpolate_nk;
use ricemath_materials_optical::{Error, Float};

fn f<T: Float>(a: &[T], _: &str) -> Result<Out<T>, Error> {
    interpolate_nk(a[0], &common::rows_of::<T, 3>(&a[1..])).map(common::pair)
}

#[test]
fn interpolate_nk_replays() {
    assert_eq!(
        common::replay::<f64, _>("interpolate_nk", f).counts(),
        (21, 10, 11)
    );
    assert_eq!(
        common::replay::<f32, _>("interpolate_nk", f).counts(),
        (21, 11, 10)
    );
}

/// Test numbers (not a material), all dyadic, so the node differences are exact: `n` and `k`
/// rise and fall.
const TABLE: [[f64; 3]; 4] = [
    [0.375, 1.5, 0.25],
    [0.5, 2.25, 0.125],
    [1.0, 1.25, 0.0],
    [3.0, 1.75, 4.0],
];

fn table<T: Float>() -> [[T; 3]; 4] {
    TABLE.map(|r| r.map(T::from_f64))
}

fn bits<T: Float>(v: T) -> u64 {
    v.to_f64().to_bits()
}

fn nodes_are_exact<T: Float>() {
    let t = table::<T>();
    for [lambda, n, k] in t {
        let z = interpolate_nk(lambda, &t).unwrap();
        assert_eq!((bits(z.re), bits(z.im)), (bits(n), bits(k)));
    }
}

/// Route P (a): each node returns its row exactly.
#[test]
fn nodes_return_their_rows() {
    nodes_are_exact::<f64>();
    nodes_are_exact::<f32>();
}

fn between<T: Float>(v: T, a: T, b: T) -> bool {
    (a <= v && v <= b) || (b <= v && v <= a)
}

fn results_are_bounded<T: Float>() {
    let t = table::<T>();
    for (&[l0, n0, k0], &[l1, n1, k1]) in t.iter().zip(t.iter().skip(1)) {
        for step in 0..=64_u32 {
            let s = T::from_f64(f64::from(step) / 64.0);
            let lambda = (l1 - l0).fma(s, l0);
            let z = interpolate_nk(lambda, &t).unwrap();
            assert!(between(z.re, n0, n1), "n at {lambda:?}: {:?}", z.re);
            assert!(between(z.im, k0, k1), "k at {lambda:?}: {:?}", z.im);
        }
    }
}

/// Route P (b): the result lies between the two node values of its interval.
#[test]
fn results_lie_between_the_nodes() {
    results_are_bounded::<f64>();
    results_are_bounded::<f32>();
}

fn name<T>(r: Result<T, Error>) -> &'static str {
    match r.map(|_| ()) {
        Err(Error::InvalidInput { name, .. }) => name,
        Err(Error::NoValue { .. }) => "NoValue",
        Err(_) => "other",
        Ok(()) => "none",
    }
}

/// Route P (c): no extrapolation below the first or above the last node.
#[test]
fn outside_the_table_is_invalid_lambda() {
    let t = table::<f64>();
    for lambda in [0.375 - f64::EPSILON, 0.1, 3.0 + 4.0 * f64::EPSILON, 10.0] {
        assert_eq!(name(interpolate_nk(lambda, &t)), "lambda", "{lambda}");
    }
    let t = table::<f32>();
    for lambda in [0.1_f32, 10.0] {
        assert_eq!(name(interpolate_nk(lambda, &t)), "lambda", "{lambda}");
    }
}

/// Route P (d): a table of 1 row (or none) is `table`, also at its own wavelength.
#[test]
fn short_table_is_invalid_table() {
    assert_eq!(
        name(interpolate_nk(0.5_f64, &[[0.5, 1.5, 0.0]])),
        "table"
    );
    assert_eq!(name(interpolate_nk(0.5_f32, &[[0.5, 1.5, 0.0]])), "table");
    assert_eq!(name(interpolate_nk(0.5_f64, &[])), "table");
}

/// The rules apply in the order of the module doc: `lambda` P, the rows, the row count, the
/// order of the wavelengths, then the range.
#[test]
fn rules_in_order() {
    assert_eq!(name(interpolate_nk(-1.0_f64, &[])), "lambda");
    assert_eq!(name(interpolate_nk(1.0_f64, &[[0.0, 1.5, 0.0]])), "table");
    let unsorted = [[2.0_f64, 1.5, 0.0], [2.0, 1.5, 0.0]];
    assert_eq!(name(interpolate_nk(1.0, &unsorted)), "table");
    let late = [[1.0_f64, 1.5, 0.0], [2.0, 1.5, 0.0], [1.5, 1.5, 0.0]];
    assert_eq!(name(interpolate_nk(9.0, &late)), "table");
}
