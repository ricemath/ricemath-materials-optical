//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_materials_optical::batch::photon_energy_ev_batch;
use ricemath_materials_optical::cauchy::conrady_derivatives;
use ricemath_materials_optical::optical::{
    extinction_coefficient, frequency_thz, wavelength_from_frequency_um,
    wavelength_from_wavenumber_um, wavenumber_per_cm,
};
use ricemath_materials_optical::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// Round trip of a conversion and its inverse. Each conversion is one division or product of
/// constants, so the error is a few units in the last place; the limit is 1e-13.
#[test]
fn conversions_are_inverse_functions() {
    law(1, [(0.05, 500.0)], |[l]| {
        let e = photon_energy_ev(l).unwrap();
        close("energy", wavelength_um(e).unwrap(), l, 1e-13);
        let f = frequency_thz(l).unwrap();
        close(
            "frequency",
            wavelength_from_frequency_um(f).unwrap(),
            l,
            1e-13,
        );
        let w = wavenumber_per_cm(l).unwrap();
        close(
            "wavenumber",
            wavelength_from_wavenumber_um(w).unwrap(),
            l,
            1e-13,
        );
    });
}

/// Energy is proportional to 1 / wavelength: doubling the wavelength halves the energy.
#[test]
fn photon_energy_scales_with_inverse_wavelength() {
    law(2, [(0.05, 500.0)], |[l]| {
        let e = photon_energy_ev(l).unwrap();
        close("scale", photon_energy_ev(2.0 * l).unwrap(), e / 2.0, 1e-13);
    });
}

#[test]
fn absorption_and_extinction_are_inverse_functions() {
    law(3, [(1.0e-4, 5.0), (0.1, 50.0)], |[k, l]| {
        let alpha = absorption_coefficient(k, l).unwrap();
        close("k", extinction_coefficient(alpha, l).unwrap(), k, 1e-13);
    });
}

#[test]
fn permittivity_and_index_are_inverse_functions() {
    law(4, [(0.2, 5.0), (1.0e-3, 3.0)], |[n, k]| {
        let eps = permittivity_from_nk(n, k).unwrap();
        let back = nk_from_permittivity(eps).unwrap();
        close("n", back.re, n, 1e-12);
        close("k", back.im, k, 1e-12);
    });
}

/// The identity n_g = n - lambda dn/dlambda, and the Abbe identity (nd - 1) = V (nF - nC).
#[test]
fn derived_quantities_obey_their_definitions() {
    law(5, [(0.3, 2.0), (1.2, 2.5), (-2.0, -0.01)], |[l, n, d]| {
        close(
            "group index",
            group_index(l, n, d).unwrap(),
            n - l * d,
            1e-12,
        );
    });
    law(6, [(1.4, 2.0), (1.5, 2.1), (1.3, 1.9)], |[nd, nf, nc]| {
        if (nf - nc).abs() > 1e-3 {
            close(
                "abbe",
                abbe_number(nd, nf, nc).unwrap() * (nf - nc),
                nd - 1.0,
                1e-12,
            );
        }
    });
}

/// The dispatch is the model: formula 1 is `sellmeier`, and the value of the derivative function is the model.
#[test]
fn dispatch_and_derivative_value_equal_the_model() {
    law(
        7,
        [(0.3, 2.0), (0.0, 0.5), (0.1, 2.0), (0.001, 0.05)],
        |[l, a, b, c]| {
            let direct = sellmeier(l, a, &[[b, c]]).unwrap();
            assert_eq!(
                evaluate(1, &[a, b, c], l).unwrap().to_bits(),
                direct.to_bits()
            );
        },
    );
    law(
        8,
        [(0.3, 2.0), (1.4, 1.6), (0.001, 0.02), (0.0001, 0.001)],
        |[l, a, b, c]| {
            let [n, _, _] = conrady_derivatives(l, a, b, c).unwrap();
            close("conrady", n, conrady(l, a, b, c).unwrap(), 1e-13);
        },
    );
}

/// With a positive coefficient the Cauchy index falls as the wavelength rises (order).
#[test]
fn cauchy_index_decreases_with_wavelength() {
    law(9, [(0.3, 1.0), (1.3, 1.7), (0.001, 0.05)], |[l, a, b]| {
        let low = cauchy(l, a, &[[b, -2.0]]).unwrap();
        let high = cauchy(l * 1.01, a, &[[b, -2.0]]).unwrap();
        assert!(low > high, "cauchy({l}) = {low:e} is not above {high:e}");
    });
}

/// A loss-free medium is not a source: the imaginary part of the Drude permittivity is not negative.
#[test]
fn drude_imaginary_part_is_not_negative() {
    law(
        10,
        [(0.1, 20.0), (1.0, 5.0), (1.0, 15.0), (0.01, 2.0)],
        |[w, e, p, g]| {
            let eps = drude(w, e, p, g).unwrap();
            assert!(eps.im >= 0.0, "drude: {:e}", eps.im);
        },
    );
}

/// Interpolation gives the node at a node, and a value between its neighbours between two nodes.
#[test]
fn interpolation_hits_nodes_and_stays_between() {
    law(
        11,
        [(1.0, 2.0), (0.0, 0.5), (1.0, 2.0), (0.0, 0.5), (0.0, 1.0)],
        |[n1, k1, n2, k2, t]| {
            let table = [[0.5, n1, k1], [0.7, n2, k2]];
            let at = interpolate_nk(0.5, &table).unwrap();
            close("node n", at.re, n1, 1e-12);
            let mid = interpolate_nk(0.5 + 0.2 * t, &table).unwrap();
            assert!(
                mid.re >= n1.min(n2) - 1e-12 && mid.re <= n1.max(n2) + 1e-12,
                "n {:e}",
                mid.re
            );
        },
    );
}

/// The batch function gives the scalar result bit for bit.
#[test]
fn batch_equals_scalar() {
    law(
        12,
        [(0.05, 500.0), (0.05, 500.0), (0.05, 500.0)],
        |[a, b, c]| {
            let mut out = [Ok(0.0); 3];
            photon_energy_ev_batch(&[a, b, c], &mut out).unwrap();
            for (x, got) in [a, b, c].into_iter().zip(out) {
                assert_eq!(
                    got.unwrap().to_bits(),
                    photon_energy_ev(x).unwrap().to_bits()
                );
            }
        },
    );
}
