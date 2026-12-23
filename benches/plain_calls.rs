//! Dependency-free scalar timings: `cargo bench --offline --locked -j 2 --bench plain_calls`.
use core::hint::black_box;
use ricemath_materials_optical::{absorption_coefficient, photon_energy_ev, sellmeier};
use std::io::Write;
use std::time::Instant;

fn measure(mut call: impl FnMut()) -> f64 {
    let mut best = f64::MAX;
    for _ in 0..5 {
        let start = Instant::now();
        for _ in 0..1_000_000 {
            call();
        }
        best = best.min(start.elapsed().as_secs_f64() * 1_000.0);
    }
    best
}

fn main() -> std::io::Result<()> {
    let terms = [[0.3_f64, 0.1], [0.2, 0.2]];
    let rows = [
        (
            "sellmeier",
            measure(|| {
                let _ = black_box(sellmeier(black_box(1.0), black_box(0.2), black_box(&terms)));
            }),
        ),
        (
            "absorption_coefficient",
            measure(|| {
                let _ = black_box(absorption_coefficient(black_box(0.02_f64), black_box(1.0)));
            }),
        ),
        (
            "photon_energy_ev",
            measure(|| {
                let _ = black_box(photon_energy_ev(black_box(1.0_f64)));
            }),
        ),
    ];
    let mut out = std::io::stdout().lock();
    writeln!(out, "| Function | ns/call (f64) |")?;
    writeln!(out, "|---|---:|")?;
    for (name, ns) in rows {
        writeln!(out, "| `{name}` | {ns:.2} |")?;
    }
    Ok(())
}
