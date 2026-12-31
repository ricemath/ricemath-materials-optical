//! Assistant catalog checks against the Python package and installed wheel resources.
use std::path::Path;
use std::process::Command;

fn check(mode: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/check_assistant.py").is_file() && !root.join("python").is_dir() {
        return;
    }
    let mut command = Command::new("python3");
    command.current_dir(root).env("PYTHONPATH", "python");
    command.args(["tools/check_assistant.py", "pyrmathmaterialsoptical"]);
    if !mode.is_empty() {
        command.arg(mode);
    }
    let output = command.output().expect("assistant checker starts");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

// Given a missing function or false example, when checked, then the checker names the fault.
#[test]
fn missing_entry_and_false_example_are_rejected() {
    check("--self-test");
}

// Given the catalog, when examples and questions run, then results match and search finds the top three.
#[test]
fn examples_and_search_questions_match() {
    check("");
}

// Given the package, when resources open its catalog, then it equals the documentation.
#[test]
fn package_resource_equals_documentation() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("python").is_dir() {
        return;
    }
    let output = Command::new("python3")
        .current_dir(root).env("PYTHONPATH", "python")
        .args(["-c", "from importlib.resources import files; from pathlib import Path; assert files(pyrmathmaterialsoptical).joinpath(assistant.json).read_bytes() == Path(docs/assistant/functions.json).read_bytes()"])
        .output().expect("resource check starts");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
