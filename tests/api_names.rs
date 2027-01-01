//! The names of the plain public functions: each one is in the pins and in the edge test. The list of the
//! validation report is checked by `tests/validation_report_coverage.rs`.
//! A name that is not there needs a line `// not here: NAME: REASON` in this test.

// not here: error_kind: reads the error code of a C result; it is not a calculation
// not here: version: gives a text, the crate version
// not here: error_kind_name: gives a text for an error code; it is not a calculation
// not here: batch_force_scalar: exists only with the feature `simd`; it takes a bool, no number

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// The start of each function name of the C header.
const PREFIX: &str = "rm_materialsoptical_";
/// Endings of a second form of a function. The plain function has the test.
const FORMS: [&str; 7] = [
    "_u",
    "_propagate",
    "_f32",
    "_batch",
    "_exact",
    "_ratio",
    "_i64",
];

fn read(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    fs::read_to_string(path).unwrap_or_default()
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
}

/// The names with a line `not here: NAME: REASON` in this test.
fn excused() -> BTreeSet<String> {
    read("tests/api_names.rs")
        .lines()
        .filter_map(|line| {
            line.trim_start_matches(['/', '!'])
                .trim()
                .strip_prefix("not here: ")
        })
        .filter_map(|rest| rest.split_once(": ").map(|(name, _)| name.to_string()))
        .collect()
}

/// The plain functions of the C header and of the register of the sources; empty in the crate package.
fn plain_functions() -> BTreeSet<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let header: String = fs::read_dir(root.join("capi/include"))
        .into_iter()
        .flatten()
        .filter_map(|file| fs::read_to_string(file.ok()?.path()).ok())
        .collect();
    let register: String = fs::read_dir(root.join("docs/bibliography/functions.d"))
        .into_iter()
        .flatten()
        .filter_map(|file| fs::read_to_string(file.ok()?.path()).ok())
        .collect();
    let exports = header
        .split(PREFIX)
        .skip(1)
        .filter_map(|rest| rest.split_once('(').map(|(name, _)| name));
    let entries = register
        .lines()
        .filter_map(|line| line.strip_prefix("[\"")?.strip_suffix("\"]"));
    let all: BTreeSet<&str> = exports
        .chain(entries)
        .map(|name| name.rsplit("::").next().unwrap_or(name))
        .filter(|name| words(name).count() == 1)
        .collect();
    let second = |name: &str| {
        FORMS.iter().any(|form| {
            name.strip_suffix(form)
                .is_some_and(|base| all.contains(base))
        })
    };
    let excused = excused();
    all.iter()
        .filter(|name| !second(name) && !excused.contains(**name))
        .map(ToString::to_string)
        .collect()
}

fn missing(text: &str) -> Vec<String> {
    let there: BTreeSet<&str> = words(text).collect();
    plain_functions()
        .into_iter()
        .filter(|name| !there.contains(name.as_str()))
        .collect()
}

#[test]
fn each_function_has_a_pin_and_an_edge_test() {
    for (what, text) in [
        (
            "the pins (tests/data/plain_api.txt)",
            read("tests/data/plain_api.txt"),
        ),
        ("tests/edge_inputs.rs", read("tests/edge_inputs.rs")),
    ] {
        let lost = missing(&text);
        assert!(lost.is_empty(), "{what} lacks {lost:?}");
    }
}

#[test]
fn a_function_that_is_absent_is_named() {
    let all = plain_functions();
    let Some(first) = all.first() else {
        return;
    };
    let rest: Vec<String> = all.iter().skip(1).cloned().collect();
    assert_eq!(missing(&rest.join(" ")), core::slice::from_ref(first));
}
