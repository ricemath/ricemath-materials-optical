//! The MATLAB gateway has a measured-struct entry for every `_propagate` function of the C
//! header, the gateway keeps the library warning identifier, and the MATLAB page documents the
//! contract. The Octave scenarios are in `matlab/tests/test_uncertain.m` and run in the gate.
use std::fs;
use std::path::Path;

fn read(path: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(root.join(path)).unwrap_or_default()
}

fn propagate_names() -> Vec<String> {
    let header = read("capi/include/ricemath_materials_optical_uncertain.h");
    header
        .lines()
        .filter_map(|l| l.strip_prefix("int32_t rm_materials_optical_"))
        .filter_map(|l| l.split_once("_propagate(").map(|(n, _)| n.to_string()))
        .collect()
}

#[test]
fn every_propagate_function_has_a_matlab_entry() {
    let names = propagate_names();
    assert!(names.len() >= 18);
    let table = read("matlab/generated/ricemath_materialsoptical_mex_uncertain.h");
    for name in names {
        assert!(
            table.contains(&format!("{{\"{name}\", rm_unc_{name},")),
            "{name}"
        );
    }
}

#[test]
fn gateway_uses_the_library_warning_identifier_and_names_std_dev() {
    let core = read("matlab/src/mex_core.c");
    assert!(core.contains("ricemath:materialsoptical:near_limit"));
    assert!(core.contains("struct arrays are not supported"));
    assert!(core.contains("std_dev must be a real scalar"));
}

#[test]
fn matlab_page_documents_the_uncertain_contract() {
    let doc = read("docs/matlab.md");
    let plain = doc.find("## Quick start").unwrap_or(usize::MAX);
    let later = doc.find("## Uncertain inputs").unwrap_or(0);
    assert!(plain < later);
    assert!(doc.contains("Plain calls do not change."));
    assert!(doc.contains("The inputs are independent"));
    assert!(doc.contains("r.gradient"));
    assert!(doc.contains("cannot recognize a RiceMath Uncertain handle"));
}
