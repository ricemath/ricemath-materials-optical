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

#[test]
fn generated_forms_inherit_docs_but_handwritten_forms_need_sections() {
    // Given both kinds of form, when checking docs, then only generated files are exempt.
    python(&[
        "-c",
        r"
import os
import runpy
import tempfile
from pathlib import Path

checker = runpy.run_path('tools/lint/check_fn_docs.py')
pages = runpy.run_path('tools/check_pages.py')
kotlin = runpy.run_path('tools/gen_kotlin.py')['crate_names']
swift = runpy.run_path('tools/gen_swift.py')['crate_names']
php = runpy.run_path('tools/gen_php.py')['crate_names']
main = checker['main']
with tempfile.TemporaryDirectory() as folder:
    root = Path(folder)
    main.__globals__['__file__'] = str(root / 'tools/lint/check_fn_docs.py')
    generated = root / 'src/generated'
    generated.mkdir(parents=True)
    (generated / 'forms.rs').write_text('pub fn alpha_ratio() {}\n')
    handwritten = root / 'src/handwritten.rs'
    handwritten.write_text('pub fn beta_ratio() {}\n')
    (root / 'src/lib.rs').write_text('pub use forms::{alpha_ratio};\npub use handwritten::{beta_ratio};\n')
    assert pages['crate_functions'](root) == ['beta_ratio']
    kotlin.__globals__['ROOT'] = root
    assert kotlin() == ['beta_ratio']
    swift.__globals__['ROOT'] = root
    assert swift((root / 'src/lib.rs').read_text()) == ['beta_ratio']
    php.__globals__['ROOT'] = root
    php.__globals__['LIB_RS'] = root / 'src/lib.rs'
    assert php() == ['beta_ratio']
    previous = Path.cwd()
    os.chdir(root)
    assert main() == 1
    handwritten.write_text('/// # Usage\n/// # Examples\n/// # See also\npub fn beta_ratio() {}\n')
    assert main() == 0
    os.chdir(previous)
",
    ]);
}

#[test]
fn php_page_lists_deferred_c_forms_with_reasons() {
    // Given deferred C forms, when generating the PHP page, then each has its reason.
    python(&[
        "-c",
        r"
import runpy

generator = runpy.run_path('tools/gen_php.py')
functions = generator['all_functions']()
page = generator['readme_text'](functions)
outputs = generator['outputs'](functions)
exceptions = outputs[generator['NOT_IN_THIS_PACKAGE']]
rows = page.splitlines()
assert any('_ratio\t' in line for line in exceptions.splitlines())
assert any('_i64\t' in line for line in exceptions.splitlines())
for line in exceptions.splitlines():
    name, reason = line.split('\t')
    matches = [row for row in rows if row.startswith('| `' + name + '` |')]
    assert len(matches) == 1, (name, matches)
    assert reason in matches[0], (name, reason, matches[0])
",
    ]);
}
