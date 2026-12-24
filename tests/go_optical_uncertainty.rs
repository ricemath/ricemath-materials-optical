//! The Go package has a U form and a Propagate form for every scoped function
//! that the Rust crate offers, each beside its plain counterpart.
use std::fs;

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
    let mut count = 0;
    for file in ["optical", "derived", "cauchy", "oscillator", "materials"] {
        let text = fs::read_to_string(format!("src/{file}.rs")).unwrap();
        count += text.matches("_u<T: Float>(").count();
    }
    assert_eq!(count, FUNCTIONS.len());
}
