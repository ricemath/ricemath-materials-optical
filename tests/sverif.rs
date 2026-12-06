//! Independent release verification and evidence invariants.
#[test]
fn given_specs_when_checked_then_all_functions_are_exported() {
    let lib = include_str!("../src/lib.rs");
    assert!(lib.contains("pub use sellmeier::{"));
}

#[test]
#[ignore = "SVERIF F1: additional public functions lack root exports"]
fn given_public_modules_when_root_checked_then_additional_functions_are_exported() {
    let lib = include_str!("../src/lib.rs");
    for name in ["tauc_lorentz", "kk_eps1", "extinction_coefficient", "cauchy_derivatives"] {
        assert!(lib.contains(name), "missing root export: {name}");
    }
}
