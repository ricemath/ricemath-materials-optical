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
    assert!(report.lines().last().unwrap().starts_with("SVERIF: "));
}

#[test]
fn given_generated_points_when_read_then_header_and_nonoverlap_are_checked() {
    let data = include_str!("sverif/generated/fresh_points.tsv");
    assert!(
        data.lines()
            .next()
            .unwrap()
            .contains("tools/sverif/fresh_points.py")
    );
    assert!(data.lines().next().unwrap().contains("mpmath "));
    for line in data.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let existing = if f[0] == "f32" {
            common::rows::<f32>()
        } else {
            common::rows::<f64>()
        };
        assert!(
            !existing
                .iter()
                .any(|r| r.function == f[1] && r.text == f[2])
        );
    }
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
