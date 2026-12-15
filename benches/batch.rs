//! Times the batch functions: a scalar loop, the scalar kernel and the SIMD kernel.
//! Run: `cargo bench --offline --features simd --bench batch`. Output is a Markdown table.
use core::hint::black_box;
use ricemath_materials_optical::{
    Error, absorption_coefficient, absorption_coefficient_batch, batch_kernel, photon_energy_ev,
    photon_energy_ev_batch,
};
use std::io::Write;
use std::time::Instant;

const SIZES: [usize; 3] = [64, 1_000, 100_000];

/// Return nanoseconds per element for the best of several runs of `run`.
fn per_element(n: usize, mut run: impl FnMut()) -> f64 {
    let reps = (2_000_000 / n).max(3);
    let mut best = f64::MAX;
    for _ in 0..5 {
        let start = Instant::now();
        for _ in 0..reps {
            run();
        }
        let ns = start.elapsed().as_secs_f64() * 1e9;
        best = best.min(ns / f64::from(u32::try_from(reps * n).unwrap_or(u32::MAX)));
    }
    best
}

fn set_scalar(on: bool) {
    #[cfg(feature = "simd")]
    ricemath_materials_optical::batch::batch_force_scalar(on);
    #[cfg(not(feature = "simd"))]
    let _ = on;
}

fn main() -> std::io::Result<()> {
    let mut out = std::io::stdout().lock();
    writeln!(out, "Kernel: {}", batch_kernel())?;
    writeln!(
        out,
        "| Function | Elements | Scalar loop (ns/element) | Batch, scalar kernel (ns/element) | Batch, SIMD kernel (ns/element) |"
    )?;
    writeln!(out, "|---|---|---|---|---|")?;
    for n in SIZES {
        let lambda: Vec<f64> = (0..n)
            .map(|i| 0.4 + 0.000_01 * f64::from(u32::try_from(i).unwrap_or(0)))
            .collect();
        let k: Vec<f64> = (0..n)
            .map(|i| 0.001 * f64::from(u32::try_from(i % 100).unwrap_or(0)))
            .collect();
        let mut res: Vec<Result<f64, Error>> = vec![Ok(0.0); n];
        let mut row = |name: &str, scalar: &mut dyn FnMut(), batch: &mut dyn FnMut()| {
            let a = per_element(n, scalar);
            set_scalar(true);
            let b = per_element(n, &mut *batch);
            set_scalar(false);
            let c = per_element(n, batch);
            writeln!(out, "| `{name}` | {n} | {a:.2} | {b:.2} | {c:.2} |")
        };
        let mut sink = vec![Ok(0.0); n];
        row(
            "absorption_coefficient_batch",
            &mut || {
                for ((o, &k), &l) in sink.iter_mut().zip(&k).zip(&lambda) {
                    *o = absorption_coefficient(black_box(k), black_box(l));
                }
                black_box(&sink);
            },
            &mut || {
                let _ = absorption_coefficient_batch(black_box(&k), black_box(&lambda), &mut res);
                black_box(&res);
            },
        )?;
        let mut sink2: Vec<Result<f64, Error>> = vec![Ok(0.0); n];
        let mut res2: Vec<Result<f64, Error>> = vec![Ok(0.0); n];
        row(
            "photon_energy_ev_batch",
            &mut || {
                for (o, &l) in sink2.iter_mut().zip(&lambda) {
                    *o = photon_energy_ev(black_box(l));
                }
                black_box(&sink2);
            },
            &mut || {
                let _ = photon_energy_ev_batch(black_box(&lambda), &mut res2);
                black_box(&res2);
            },
        )?;
    }
    Ok(())
}
