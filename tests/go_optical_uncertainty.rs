//! The Go package has a U form and a Propagate form for every scoped function
//! that the Rust crate offers, each beside its plain counterpart. Measured
//! coefficient forms deferred to a separate Go task have explicit page reasons.
use std::{collections::BTreeSet, fs};

const FUNCTIONS: [(&str, &str); 19] = [
    ("optical.go", "AbsorptionCoefficient"),
    ("optical.go", "ExtinctionCoefficient"),
    ("optical.go", "PhotonEnergyEv"),
    ("optical.go", "WavelengthUm"),
    ("optical.go", "WavenumberPerCm"),
    ("optical.go", "WavelengthFromWavenumberUm"),
    ("optical.go", "FrequencyThz"),
    ("optical.go", "WavelengthFromFrequencyUm"),
    ("optical.go", "NkFromPermittivity"),
    ("optical.go", "PermittivityFromNk"),
    ("derived.go", "GroupIndex"),
    ("derived.go", "GroupVelocityDispersion"),
    ("derived.go", "DispersionParameter"),
    ("derived.go", "AbbeNumber"),
    ("cauchy.go", "Conrady"),
    ("cauchy.go", "ConradyDerivatives"),
    ("oscillator.go", "Drude"),
    ("oscillator.go", "TaucLorentz"),
    ("materials.go", "RefractiveIndex"),
];

#[test]
fn every_rust_uncertain_function_has_both_go_forms_beside_the_plain_one() {
    for (file, name) in FUNCTIONS {
        let text = fs::read_to_string(format!("go/{file}")).unwrap();
        assert!(text.contains(&format!("func {name}[T Float]")), "{name}");
        for suffix in ["U(", "Propagate("] {
            assert!(
                text.contains(&format!("func {name}{suffix}")),
                "{name}{suffix}"
            );
        }
    }
}

#[test]
fn rust_has_the_same_pairs() {
    let mut expected: BTreeSet<_> = FUNCTIONS
        .iter()
        .map(|(file, name)| (file.to_string(), name.to_lowercase()))
        .collect();
    let page = fs::read_to_string("go/README.md").unwrap();
    let deferred = page
        .split_once("## Forms with uncertainty that are not in this language yet\n")
        .unwrap()
        .1
        .split("\n## ")
        .next()
        .unwrap();
    for (rust, go) in [("cauchy", "Cauchy"), ("herzberger", "Herzberger")] {
        assert!(
            deferred.contains(&format!(
                "| `{rust}_u` | The measured coefficient form is not exported by the Go package; use the Rust API. |"
            )),
            "{rust}_u needs its Go page reason"
        );
        let text = fs::read_to_string("go/cauchy.go").unwrap();
        assert!(text.contains(&format!("func {go}[T Float]")), "{go}");
        for suffix in ["U(", "Propagate("] {
            assert!(
                !text.contains(&format!("func {go}{suffix}")),
                "{rust}_u is exported: remove its deferral and check both Go forms"
            );
        }
        assert!(expected.insert(("cauchy.go".to_string(), rust.to_string())));
    }
    let mut actual = BTreeSet::new();
    for file in ["optical", "derived", "cauchy", "oscillator", "materials"] {
        let text = fs::read_to_string(format!("src/{file}.rs")).unwrap();
        for name in text.lines().filter_map(|line| {
            line.strip_prefix("pub fn ")?
                .split_once("_u<T: Float>(")
                .map(|(name, _)| name)
        }) {
            assert!(actual.insert((format!("{file}.go"), name.replace('_', ""))));
        }
    }
    assert_eq!(actual, expected);
}
