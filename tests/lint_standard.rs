//! Regression checks for the lint standard's configuration and attribute scanner.

mod tool_present;

use std::process::Command;
use tool_present::tool_present;

fn python(arguments: &[&str]) {
    if !tool_present("python3", "--version") {
        return;
    }
    let output = Command::new("python3")
        .arg("-I")
        .args(arguments)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 starts");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn repository_matches_lint_standard_and_baselines() {
    // Given the repository, when checked, then its configurations and counts agree.
    python(&["tools/lint/check_lints.py"]);
}

#[test]
fn lint_standard_rejects_mutated_repository() {
    // Given a valid copy, when the required regressions are added, then each fails.
    python(&["tools/lint/check_lints.py", "--self-test"]);
}

#[test]
fn rust_exception_reasons_are_data() {
    // Given reason strings, when scanning attributes, then only actual lint names count.
    python(&[
        "-c",
        r##"
import runpy
checker = runpy.run_path('tools/lint/check_lints.py')
scan = checker['rust_exceptions']
cases = [
    ('#[expect(dead_code, reason = "allow(dead_code) documents a forbidden form")]', 1),
    ('#[expect(dead_code, reason = "a closing ) parenthesis")]', 1),
    ('#[expect(dead_code, unused_imports, reason = "expect(fake) is text")]', 2),
    ('#[cfg_attr(test, expect(dead_code, reason = "nested (reason)"))]', 1),
    ('// #[allow(dead_code)]\nconst S: &str = "#[expect(dead_code)]";', 0),
]
for source, expected in cases:
    faults = []
    actual = scan(source, 'probe.rs', faults)
    assert (actual, faults) == (expected, []), (source, actual, faults)
"##,
    ]);
}

#[test]
fn validation_report_has_no_assigned_lint_exceptions() {
    // Given the assigned files, when inspected, then no listed lint exception remains.
    for source in [
        include_str!("../examples/validation_report.rs"),
        include_str!("lint_standard.rs"),
    ] {
        assert!(
            !source
                .lines()
                .any(|line| line.trim_start().starts_with("#[expect("))
        );
    }
    // Given the baseline, when the cleared files are checked, then both entries are gone.
    let shown = Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "tools/lint/baseline.txt"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(shown.status.success());
    let baseline = String::from_utf8_lossy(&shown.stdout).into_owned();
    for name in ["examples/validation_report.rs", "tests/lint_standard.rs"] {
        assert!(!baseline.lines().any(|line| line.starts_with(name)));
    }
}

#[test]
fn batch_dispatch_preserves_numeric_spec_coverage() {
    // Given dispatch helpers, when numeric specs are checked, then both batch formulas stay covered.
    python(&["tools/check_specs.py"]);
    python(&["tools/check_pages.py"]);
}
