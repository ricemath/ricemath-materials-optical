//! Release verification: independent fixture evidence, edge checks and documented regressions.
mod common;
use ricemath_materials_optical::{Error, Float, MATERIALS, photon_energy_ev, refractive_index};

#[test]
fn given_materials_when_looked_up_then_names_and_ranges_are_consistent() {
    assert_eq!(MATERIALS.len(), 13);
    for (index, record) in MATERIALS.iter().enumerate() {
        assert_eq!(ricemath_materials_optical::find(record.name), Some(record));
        assert_eq!(ricemath_materials_optical::material(index), Some(record));
        assert_ne!(record.references, "");
        assert!((1..=9).contains(&record.formula));
        for lambda in [record.range_um[0] * 0.999, record.range_um[1] * 1.001] {
            assert!(matches!(
                refractive_index(record, lambda),
                Err(Error::InvalidInput {
                    name: "lambda_um",
                    ..
                })
            ));
        }
    }
}

#[test]
fn given_extreme_positive_inputs_when_converted_then_finite_or_no_value() {
    for lambda in [f64::from_bits(1), f64::MIN_POSITIVE, f64::MAX] {
        match photon_energy_ev(lambda) {
            Ok(value) => assert!(value.is_finite()),
            Err(error) => assert!(matches!(error, Error::NoValue { .. })),
        }
    }
    for lambda in [f32::from_bits(1), f32::MIN_POSITIVE, f32::MAX] {
        match photon_energy_ev(lambda) {
            Ok(value) => assert!(value.is_finite()),
            Err(error) => assert!(matches!(error, Error::NoValue { .. })),
        }
    }
    assert!(matches!(
        photon_energy_ev(f32::INFINITY),
        Err(Error::InvalidInput {
            name: "lambda_um",
            ..
        })
    ));
}

#[test]
fn given_existing_independent_oracles_when_replayed_then_energy_matches_both_types() {
    for count in [
        common::replay::<f64, _>("photon_energy_ev", |a, _| {
            photon_energy_ev(a[0]).map(common::one)
        })
        .counts(),
        common::replay::<f32, _>("photon_energy_ev", |a, _| {
            photon_energy_ev(a[0]).map(common::one)
        })
        .counts(),
    ] {
        assert!(count.0 > 0 && count.1 > 0 && count.2 > 0);
    }
}

#[test]
fn given_report_when_read_then_each_statement_has_a_verdict() {
    let report = include_str!("../docs/sverif/report.md");
    for line in include_str!("../docs/sverif/dod.md")
        .lines()
        .filter(|s| s.starts_with("| D"))
    {
        let id = line.split('|').nth(1).unwrap().trim();
        assert_eq!(
            report
                .lines()
                .filter(|s| s.starts_with(&format!("| {id} |")))
                .count(),
            1,
            "{id}"
        );
    }
    for line in report.lines().filter(|line| line.starts_with("| D")) {
        let fields: Vec<_> = line.split('|').collect();
        assert!(
            matches!(fields[2].trim(), "yes" | "no" | "SKIPPED"),
            "{line}"
        );
        assert!(!fields[3].trim().is_empty(), "missing evidence: {line}");
    }
    assert!(report.lines().last().unwrap().starts_with("SVERIF: "));
}

#[test]
fn given_generated_points_when_read_then_header_names_generator_and_oracle() {
    let data = include_str!("sverif/generated/fresh_points.tsv");
    assert!(
        data.lines()
            .next()
            .unwrap()
            .contains("tools/sverif/fresh_points.py")
    );
    assert!(data.lines().next().unwrap().contains("mpmath "));
    assert!(data.contains("type\tfunction\targs\terror\to\tscale\tk\tx\tmono\tgroup"));
}

#[test]
#[ignore = "SVERIF F2: published coefficients are rounded before f32 evaluation"]
fn given_published_coefficients_when_f32_evaluated_then_rounds_once() {
    for record in &MATERIALS {
        for lambda in [0.271_f32, 0.537, 1.731, 3.193] {
            if !((record.range_um[0]..=record.range_um[1]).contains(&f64::from(lambda))) {
                continue;
            }
            let actual = refractive_index(record, lambda).unwrap();
            let expected =
                <f32 as Float>::from_f64(refractive_index(record, f64::from(lambda)).unwrap());
            assert_eq!(
                actual.to_bits(),
                expected.to_bits(),
                "{} at {lambda}: actual {actual}, D45 {expected}",
                record.name
            );
        }
    }
}

fn rounded_key<T: Float>(text: &str) -> Vec<u64> {
    text.split(',')
        .map(|v| T::from_f64(v.parse().unwrap()).to_f64().to_bits())
        .collect()
}

#[test]
fn given_equivalent_argument_text_when_rounded_then_overlap_is_detected() {
    assert_eq!(rounded_key::<f64>("1,0.5"), rounded_key::<f64>("1.0,5e-1"));
    assert_eq!(rounded_key::<f32>("1.00000001"), rounded_key::<f32>("1.0"));
    assert_ne!(rounded_key::<f64>("1.00000001"), rounded_key::<f64>("1.0"));
}

#[test]
fn given_generator_when_help_is_requested_then_evidence_options_are_documented() {
    let result = std::process::Command::new("python3")
        .args(["-I", "tools/sverif/fresh_points.py", "--help"])
        .output()
        .unwrap();
    assert!(result.status.success());
    let help = String::from_utf8(result.stdout).unwrap();
    assert!(help.contains("--output"));
    assert!(help.contains("--require-oracle"));
}

fn fresh_call<T: Float>(name: &str, a: &[T], text: &str) -> Result<Vec<T>, Error> {
    use ricemath_materials_optical as o;
    let pairs = |start| common::rows_of::<T, 2>(&a[start..]);
    let scalar = match name {
        "cauchy" => o::cauchy(a[0], a[1], &pairs(2)),
        "conrady" => o::conrady(a[0], a[1], a[2], a[3]),
        "herzberger" => o::herzberger(a[0], &core::array::from_fn(|i| a[i + 1])),
        "polynomial" => o::polynomial(a[0], a[1], &pairs(2)),
        "formula4" => o::formula4(a[0], &core::array::from_fn(|i| a[i + 1])),
        "gas" => o::gas(a[0], a[1], &pairs(2)),
        "retro" => o::retro(a[0], &core::array::from_fn(|i| a[i + 1])),
        "exotic" => o::exotic(a[0], &core::array::from_fn(|i| a[i + 1])),
        "sellmeier" => o::sellmeier(a[0], a[1], &pairs(2)),
        "sellmeier2" => o::sellmeier2(a[0], a[1], &pairs(2)),
        "evaluate" => o::evaluate(u8::try_from(common::index(text)).unwrap(), &a[2..], a[1]),
        "refractive_index" => refractive_index(&MATERIALS[common::index(text)], a[1]),
        "absorption_coefficient" => o::absorption_coefficient(a[0], a[1]),
        "photon_energy_ev" => photon_energy_ev(a[0]),
        "wavelength_um" => o::wavelength_um(a[0]),
        "group_index" => o::group_index(a[0], a[1], a[2]),
        "group_velocity_dispersion" => o::group_velocity_dispersion(a[0], a[1]),
        "dispersion_parameter" => o::dispersion_parameter(a[0], a[1]),
        "abbe_number" => o::abbe_number(a[0], a[1], a[2]),
        "extinction_coefficient" => o::optical::extinction_coefficient(a[0], a[1]),
        "wavenumber_per_cm" => o::optical::wavenumber_per_cm(a[0]),
        "wavelength_from_wavenumber_um" => o::optical::wavelength_from_wavenumber_um(a[0]),
        "frequency_thz" => o::optical::frequency_thz(a[0]),
        "wavelength_from_frequency_um" => o::optical::wavelength_from_frequency_um(a[0]),
        "kk_eps1" => o::tabulated::kk_eps1(a[0], a[1], &pairs(2)),
        _ => return fresh_multiple(name, a),
    };
    scalar.map(|v| vec![v])
}

fn fresh_multiple<T: Float>(name: &str, a: &[T]) -> Result<Vec<T>, Error> {
    use ricemath_materials_optical as o;
    let pairs = |start| common::rows_of::<T, 2>(&a[start..]);
    let derivative = match name {
        "sellmeier_derivatives" => o::sellmeier_derivatives(a[0], a[1], &pairs(2)),
        "cauchy_derivatives" => o::cauchy::cauchy_derivatives(a[0], a[1], &pairs(2)),
        "conrady_derivatives" => o::cauchy::conrady_derivatives(a[0], a[1], a[2], a[3]),
        "herzberger_derivatives" => {
            o::cauchy::herzberger_derivatives(a[0], &core::array::from_fn(|i| a[i + 1]))
        }
        "polynomial_derivatives" => o::polynomial::polynomial_derivatives(a[0], a[1], &pairs(2)),
        "formula4_derivatives" => {
            o::polynomial::formula4_derivatives(a[0], &core::array::from_fn(|i| a[i + 1]))
        }
        "gas_derivatives" => o::forms::gas_derivatives(a[0], a[1], &pairs(2)),
        "retro_derivatives" => {
            o::forms::retro_derivatives(a[0], &core::array::from_fn(|i| a[i + 1]))
        }
        "exotic_derivatives" => {
            o::forms::exotic_derivatives(a[0], &core::array::from_fn(|i| a[i + 1]))
        }
        _ => {
            let z = match name {
                "drude" => o::drude(a[0], a[1], a[2], a[3]),
                "lorentz" => o::lorentz(a[0], a[1], &common::rows_of::<T, 3>(&a[2..])),
                "drude_lorentz" => {
                    o::drude_lorentz(a[0], a[1], a[2], a[3], &common::rows_of::<T, 3>(&a[4..]))
                }
                "brendel_bormann" => {
                    o::brendel_bormann(a[0], a[1], a[2], a[3], &common::rows_of::<T, 4>(&a[4..]))
                }
                "nk_from_permittivity" => o::nk_from_permittivity(o::Complex::new(a[0], a[1])),
                "permittivity_from_nk" => o::permittivity_from_nk(a[0], a[1]),
                "interpolate_nk" => o::interpolate_nk(a[0], &common::rows_of::<T, 3>(&a[1..])),
                "tauc_lorentz" => o::oscillator::tauc_lorentz(a[0], a[1], a[2], a[3], a[4], a[5]),
                _ => panic!("unrecognized fresh function {name}"),
            }?;
            return Ok(vec![z.re, z.im]);
        }
    };
    derivative.map(|v| v.to_vec())
}

fn numbers(text: &str) -> Vec<f64> {
    text.split(',').map(|v| v.parse().unwrap()).collect()
}

fn meets_bounds<T: Float>(fields: &[&str], got: &[T]) -> bool {
    let oracle = numbers(fields[3]);
    let scale = numbers(fields[4]);
    let k: f64 = fields[5].parse().unwrap();
    assert!(k.is_finite() && k >= 16.0 && k.log2().fract().abs() <= f64::EPSILON);
    assert_eq!(oracle.len(), scale.len());
    assert_eq!(oracle.len(), got.len());
    let external = (fields[6] != "-").then(|| numbers(fields[6]));
    if let Some(x) = &external {
        assert_eq!(x.len(), got.len());
    }
    got.iter().enumerate().all(|(i, y)| {
        let bound = k * (T::EPSILON.to_f64() * scale[i] + T::MIN_POSITIVE.to_f64());
        let actual = y.to_f64();
        scale[i].is_finite()
            && scale[i] >= 0.0
            && (actual - oracle[i]).abs() <= bound
            && external
                .as_ref()
                .is_none_or(|x| (actual - x[i]).abs() <= bound + (x[i] - oracle[i]).abs())
    })
}

fn exact_call(name: &str, text: &str) -> String {
    use ricemath_materials_optical as o;
    match name {
        "material" => o::material(common::index(text)).map_or_else(
            || "none".to_string(),
            |m| {
                format!(
                    "{}|{}|{}|{}|{}",
                    m.name,
                    m.formula,
                    common::hex(m.coefficients),
                    common::hex(&m.range_um),
                    m.references
                )
            },
        ),
        "find" => o::find(&common::unescape(text))
            .and_then(|m| MATERIALS.iter().position(|record| record == m))
            .map_or_else(|| "none".to_string(), |i| i.to_string()),
        "parse_formula" => {
            let source = common::unescape(text);
            let e = o::parse_formula::<f64>(&source).unwrap();
            format!(
                "{}|{}|{}|{}|{}",
                e.formula,
                e.count,
                common::hex(&e.range_um),
                common::hex(&e.coefficients),
                e.references
            )
        }
        "parse_tabulated" => {
            let (len, escaped) = text.split_once(',').unwrap();
            let source = common::unescape(escaped);
            let mut out = vec![[0.0; 3]; len.parse().unwrap()];
            let count = o::parse_tabulated(&source, &mut out).unwrap();
            format!(
                "{count}|{}",
                common::hex(&out[..count].iter().flatten().copied().collect::<Vec<_>>())
            )
        }
        _ => panic!("unrecognized exact function {name}"),
    }
}

fn replay_fresh<T: Float>(fields: &[&str]) {
    let identity = rounded_key::<T>(fields[1]);
    let base = common::rows::<T>();
    assert!(
        !base
            .iter()
            .any(|r| r.function == fields[0] && rounded_key::<T>(&r.text) == identity),
        "rounded fixture overlap: {fields:?}"
    );
    let extra = additional_rows::<T>();
    let mut limit = base
        .iter()
        .filter(|r| r.function == fields[0] && r.error.is_none())
        .map(|r| r.k)
        .fold(0.0_f64, f64::max);
    for row in &extra {
        let f: Vec<_> = row.split('\t').collect();
        if f[0] != fields[0] {
            continue;
        }
        assert_ne!(
            rounded_key::<T>(f[1]),
            identity,
            "rounded supplemental overlap: {fields:?}"
        );
        if f[2] == "-" {
            limit = limit.max(f[5].parse().unwrap());
        }
    }
    if fields[2] == "-" {
        let k: f64 = fields[5].parse().unwrap();
        assert!(limit > 0.0 && k <= limit, "bound widened: {fields:?}");
    }
    let a: Vec<_> = numbers(fields[1]).into_iter().map(T::from_f64).collect();
    let result = fresh_call(fields[0], &a, fields[1]);
    if fields[2] == "-" {
        let actual = result.unwrap();
        assert!(
            meets_bounds(fields, &actual),
            "fresh O/X: {fields:?}: {actual:?}"
        );
        let mut mutated = actual;
        mutated[0] = T::from_f64(f64::NAN);
        assert!(
            !meets_bounds(fields, &mutated),
            "mutation escaped: {fields:?}"
        );
    } else {
        match result.unwrap_err() {
            Error::InvalidInput { name, .. } => {
                assert_eq!(fields[2], format!("InvalidInput:{name}"));
            }
            Error::NoValue { .. } => assert_eq!(fields[2], "NoValue"),
            other => panic!("unexpected error {other:?}"),
        }
    }
}

#[test]
fn given_fresh_oracles_when_replayed_then_all_functions_meet_bounds_and_mutations_fail() {
    let data = std::env::var("SVERIF_FRESH_POINTS").map_or_else(
        |_| include_str!("sverif/generated/fresh_points.tsv").to_string(),
        |path| std::fs::read_to_string(path).unwrap(),
    );
    let rows: Vec<_> = data
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .collect();
    if rows.is_empty() {
        assert!(data.contains("# SKIPPED:"));
        assert!(
            std::env::var("SVERIF_FRESH_POINTS").is_err(),
            "explicit evidence must contain rows"
        );
        eprintln!("SKIPPED: bundled fresh oracle evidence unavailable; set SVERIF_FRESH_POINTS");
        return;
    }
    let mut counts = std::collections::BTreeMap::new();
    let mut identities = std::collections::BTreeSet::new();
    for row in rows {
        let f: Vec<_> = row.split('\t').collect();
        assert_eq!(f.len(), 10, "{row}");
        *counts.entry((f[0], f[1])).or_insert(0) += 1;
        let identity = match f[0] {
            "f32" => format!("{:?}", rounded_key::<f32>(f[2])),
            "f64" => format!("{:?}", rounded_key::<f64>(f[2])),
            _ => f[2].to_string(),
        };
        assert!(
            identities.insert((f[0], f[1], identity)),
            "duplicate fresh row: {row}"
        );
        match f[0] {
            "f64" => replay_fresh::<f64>(&f[1..]),
            "f32" => replay_fresh::<f32>(&f[1..]),
            "exact" => {
                assert!(
                    !common::exact_rows()
                        .iter()
                        .any(|r| r.function == f[1] && r.text == f[2])
                );
                assert_eq!(exact_call(f[1], f[2]), f[4]);
            }
            other => panic!("unknown fresh type {other}"),
        }
    }
    assert_eq!(
        counts.len(),
        88,
        "42 functions in both types and four exact functions"
    );
    assert!(
        counts
            .iter()
            .all(|((_, name), count)| *count >= 3 && (*name == "refractive_index" || *count <= 6))
    );
}

fn additional_rows<T: Float>() -> Vec<String> {
    let suffix = if T::MANTISSA_DIGITS == 24 { "_f32" } else { "" };
    [
        "cauchy_derivatives",
        "forms_derivatives",
        "polynomial_derivatives",
        "optical_units",
        "tauc_lorentz",
        "kk_table",
    ]
    .into_iter()
    .flat_map(|name| {
        let path = format!(
            "{}/tests/data/{name}{suffix}.tsv",
            env!("CARGO_MANIFEST_DIR")
        );
        std::fs::read_to_string(path)
            .unwrap()
            .lines()
            .filter(|line| !line.starts_with('#'))
            .skip(1)
            .map(str::to_string)
            .collect::<Vec<_>>()
    })
    .collect()
}

fn exercise_dispatch<T: Float>() {
    let mut rows = additional_rows::<T>();
    rows.extend(
        common::rows::<T>()
            .into_iter()
            .filter(|r| r.error.is_none())
            .map(|r| {
                format!(
                    "{}\t{}\t-\t{}\t{}\t{}\t{}\t-\t-",
                    r.function,
                    r.text,
                    r.o.iter().map(f64::to_string).collect::<Vec<_>>().join(","),
                    r.scale
                        .iter()
                        .map(f64::to_string)
                        .collect::<Vec<_>>()
                        .join(","),
                    r.k,
                    r.x.map_or_else(
                        || "-".to_string(),
                        |x| x.iter().map(f64::to_string).collect::<Vec<_>>().join(",")
                    )
                )
            }),
    );
    let mut names = std::collections::BTreeSet::new();
    for row in rows {
        let fields: Vec<_> = row.split('\t').collect();
        if fields[2] != "-" {
            continue;
        }
        names.insert(fields[0].to_string());
        let a: Vec<_> = numbers(fields[1]).into_iter().map(T::from_f64).collect();
        let actual = fresh_call(fields[0], &a, fields[1]).unwrap();
        assert!(
            meets_bounds(&fields, &actual),
            "dispatch: {row}: {actual:?}"
        );
        let mut invalid = a.clone();
        let position = usize::from(matches!(fields[0], "evaluate" | "refractive_index"));
        invalid[position] = T::from_f64(f64::NAN);
        assert!(matches!(fresh_call(fields[0], &invalid, fields[1]),
            Err(Error::InvalidInput { name, .. }) if !name.is_empty()));
        let mut wrong = actual;
        let scale = numbers(fields[4])[0];
        let k: f64 = fields[5].parse().unwrap();
        let bound = k * (T::EPSILON.to_f64() * scale + T::MIN_POSITIVE.to_f64());
        let corrupted = wrong[0].to_f64() + 8.0 * bound + 1.0;
        if corrupted.is_finite() && corrupted < T::MAX.to_f64() {
            wrong[0] = T::from_f64(corrupted);
            assert!(
                !meets_bounds(&fields, &wrong),
                "finite mutation escaped: {row}"
            );
        }
        wrong[0] = T::from_f64(f64::NAN);
        assert!(!meets_bounds(&fields, &wrong));
    }
    assert_eq!(names.len(), 42);
}

#[test]
fn given_reference_rows_when_dispatch_is_exercised_then_all_numerical_functions_are_reachable() {
    exercise_dispatch::<f64>();
    exercise_dispatch::<f32>();
}

#[test]
fn given_missing_packages_when_oracle_is_required_then_no_output_is_written() {
    // -S disables site packages to test the missing-oracle path in any environment.
    let result = std::process::Command::new("python3")
        .args([
            "-I",
            "-S",
            "tools/sverif/fresh_points.py",
            "--require-oracle",
            "--output",
            "target/sverif-missing-oracle-output.tsv",
        ])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(2));
    assert_eq!(result.stdout, Vec::<u8>::new());
    assert!(
        String::from_utf8(result.stderr)
            .unwrap()
            .contains("no output written")
    );
    assert!(!std::path::Path::new("target/sverif-missing-oracle-output.tsv").exists());
}

#[test]
fn given_exact_reference_rows_when_dispatched_then_values_match_and_text_mutations_differ() {
    let mut names = std::collections::BTreeSet::new();
    for row in common::exact_rows()
        .into_iter()
        .filter(|r| r.error.is_none())
    {
        names.insert(row.function.clone());
        let result = exact_call(&row.function, &row.text);
        assert_eq!(result, row.value);
        assert_ne!(format!("{result}mutated"), row.value);
    }
    assert_eq!(names.len(), 4);
}

#[test]
fn given_concurrent_native_calls_when_replayed_then_both_float_types_match_oracles() {
    let first = std::thread::spawn(exercise_dispatch::<f32>);
    let second = std::thread::spawn(exercise_dispatch::<f64>);
    first.join().unwrap();
    second.join().unwrap();
}

#[test]
fn given_all_reference_inputs_when_generator_indexes_them_then_both_types_have_42_models() {
    let script = "import runpy; m = runpy.run_path('tools/sverif/fresh_points.py'); \
        print(*(len(m['references'](t)[0]) for t in ('f64', 'f32'))); \
        print(m['key']('probe', [1.00000001], 'f32') == m['key']('probe', [1.0], 'f32'))";
    let result = std::process::Command::new("python3")
        .args(["-I", "-S", "-c", script])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(String::from_utf8(result.stdout).unwrap(), "42 42\nTrue\n");
}
