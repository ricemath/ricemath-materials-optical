//! Batch fixture replays and lane isolation (routes O, X and P).
mod common;
use ricemath_materials_optical::{
    BatchError, Error, Float, absorption_coefficient, absorption_coefficient_batch, batch_kernel,
    photon_energy_ev, photon_energy_ev_batch,
};
fn same<T: Float>(actual: Result<T, Error>, expected: Result<T, Error>) {
    // Widening f32 is exact and preserves signed zero; successful scalar values are finite.
    let bits = |x: T| x.to_f64().to_bits();
    assert_eq!(actual.map(bits), expected.map(bits));
}
fn suite<T: Float>() {
    for name in ["absorption_coefficient", "photon_energy_ev"] {
        let counts = common::replay::<T, _>(name, |a, _| {
            let mut result = Ok(T::ZERO);
            for count in [0, 1, 63, 64, 65, 200] {
                let input = vec![a[0]; count];
                let mut out = vec![Ok(T::ZERO); count];
                let scalar_lane = if name == "absorption_coefficient" {
                    absorption_coefficient_batch(&input, &vec![a[1]; count], &mut out).unwrap();
                    absorption_coefficient(a[0], a[1])
                } else {
                    photon_energy_ev_batch(&input, &mut out).unwrap();
                    photon_energy_ev(a[0])
                };
                for lane in out {
                    same(lane, scalar_lane);
                    result = lane;
                }
            }
            result.map(common::one)
        })
        .counts();
        assert!(counts.0 > 0 && counts.1 > 0 && counts.2 > 0);
    }
    for bad in [f64::NAN, f64::INFINITY, -1.0, 0.0] {
        for lane in [0, 63, 64, 65, 199] {
            let mut input = [T::ONE; 200];
            input[lane] = T::from_f64(bad);
            let mut out = [Ok(T::ZERO); 200];
            photon_energy_ev_batch(&input, &mut out).unwrap();
            for (&x, &result) in input.iter().zip(&out) {
                same(result, photon_energy_ev(x));
            }
            for (first, second) in [(&input, &[T::ONE; 200]), (&[T::ONE; 200], &input)] {
                absorption_coefficient_batch(first, second, &mut out).unwrap();
                for ((&a, &b), &result) in first.iter().zip(second).zip(&out) {
                    same(result, absorption_coefficient(a, b));
                }
            }
        }
    }
    for count in [0, 1, 63, 64, 65, 200] {
        let input = vec![T::ONE; count];
        for actual in [count + 1, count.saturating_sub(1)] {
            if actual == count {
                continue;
            }
            let expected = |name| {
                Err(BatchError::LengthMismatch {
                    name,
                    expected: count,
                    actual,
                })
            };
            let mut out = vec![Ok(-T::ONE); count];
            assert_eq!(
                absorption_coefficient_batch(&input, &vec![T::ONE; actual], &mut out),
                expected("lambda")
            );
            assert!(out.iter().all(|x| *x == Ok(-T::ONE)));
            let mut out = vec![Ok(-T::ONE); actual];
            assert_eq!(
                absorption_coefficient_batch(&input, &input, &mut out),
                expected("out")
            );
            assert!(out.iter().all(|x| *x == Ok(-T::ONE)));
            assert_eq!(photon_energy_ev_batch(&input, &mut out), expected("out"));
            assert!(out.iter().all(|x| *x == Ok(-T::ONE)));
        }
    }
    assert_eq!(batch_kernel(), "scalar");
}
// Given fixtures, bad lanes, and mismatched lengths, when batched, then scalar bits/errors
// agree for both types, exceptional lanes stay isolated, and shape errors write nothing.
#[test]
fn batch_contract() {
    suite::<f64>();
    suite::<f32>();
}

// Given mixed values across chunk boundaries, when batched, then each output keeps its lane.
fn mixed<T: Float>() {
    for count in [0, 1, 63, 64, 65, 200] {
        let input: Vec<_> = (0..count).map(|i| f64::from(i) + 0.5).collect();
        let k: Vec<_> = input.iter().map(|x| T::from_f64(x - 0.5)).collect();
        let input: Vec<_> = input.into_iter().map(T::from_f64).collect();
        let mut out = vec![Ok(T::ZERO); input.len()];
        photon_energy_ev_batch(&input, &mut out).unwrap();
        for (&x, &result) in input.iter().zip(&out) {
            same(result, photon_energy_ev(x));
        }
        absorption_coefficient_batch(&k, &input, &mut out).unwrap();
        for ((&k, &x), &result) in k.iter().zip(&input).zip(&out) {
            same(result, absorption_coefficient(k, x));
        }
    }
}

#[test]
fn mixed_lanes_keep_scalar_bits() {
    mixed::<f64>();
    mixed::<f32>();
}

// Given scalar fixtures, when specs are checked, then only the explicit batch aliases pass.
#[test]
fn spec_checker_requires_explicit_scalar_rows() {
    use std::{fs, path::Path, process::Command};
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let scratch = root.join(format!("target/batch-spec-check-{}", std::process::id()));
    for dir in ["tools", "src", "spec", "tests/fixtures"] {
        fs::create_dir_all(scratch.join(dir)).unwrap();
        for entry in fs::read_dir(root.join(dir)).unwrap() {
            let path = entry.unwrap().path();
            if path.is_file() {
                fs::copy(&path, scratch.join(dir).join(path.file_name().unwrap())).unwrap();
            }
        }
    }
    fs::copy(root.join("tests/batch.rs"), scratch.join("tests/batch.rs")).unwrap();
    // Each implemented spec needs its named test file, but the checker does not run them.
    for entry in fs::read_dir(root.join("tests")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "rs") {
            fs::copy(&path, scratch.join("tests").join(path.file_name().unwrap())).unwrap();
        }
    }
    let check = || {
        Command::new("python3")
            .arg("-I")
            .arg(scratch.join("tools/check_specs.py"))
            .output()
            .unwrap()
    };
    let result = check();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let spec = scratch.join("spec/batch.yaml");
    let original = fs::read_to_string(&spec).unwrap();
    fs::write(
        &spec,
        original.replace("photon_energy_ev_batch", "unknown_batch"),
    )
    .unwrap();
    let result = check();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("unknown_batch has no rows"));
    fs::write(
        &spec,
        original.replace(
            "values.tsv absorption_coefficient",
            "values.tsv wavelength_um",
        ),
    )
    .unwrap();
    let fixture = scratch.join("tests/fixtures/values.tsv");
    let rows = fs::read_to_string(&fixture).unwrap();
    for scalar in ["absorption_coefficient", "photon_energy_ev"] {
        let remaining = rows
            .lines()
            .filter(|line| !line.starts_with(&format!("{scalar}\t")))
            .collect::<Vec<_>>()
            .join("\n");
        fs::write(&fixture, remaining).unwrap();
        let result = check();
        assert!(!result.status.success());
        assert!(
            String::from_utf8_lossy(&result.stderr)
                .contains(&format!("{scalar}_batch has no rows"))
        );
    }
    fs::write(fixture, rows).unwrap();
}
