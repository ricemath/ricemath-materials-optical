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
        .current_dir(root)
        .env("PYTHONPATH", "python")
        .args(["tools/python/check_assistant_resource.py"])
        .output()
        .expect("resource check starts");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn python(code: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("python").is_dir() {
        return;
    }
    let output = Command::new("python3")
        .current_dir(root)
        .env("PYTHONPATH", "python:.")
        .args(["-c", code])
        .output()
        .expect("Python check starts");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

// Given nested record results, when serialized, then their fields remain JSON data.
#[test]
fn nested_record_results_are_json_data() {
    python(
        r#"
from collections import namedtuple
from dataclasses import dataclass
from tools import check_assistant as check

Pair = namedtuple("Pair", ["re", "im"])

@dataclass
class Record:
    value: object

result = [Record(Pair(2.0, 0.5)), (True, None), "text", 7]
assert check.simple(result) == [
    {"value": {"re": 2.0, "im": 0.5}}, [True, None], "text", 7
]
"#,
    );
}

// Given a newly exported function, when it has no catalog entry, then the checker names it.
#[test]
fn new_public_function_is_reported() {
    python(
        r#"
import json
import pyrmathmaterialsoptical as api
from tools import check_assistant as check
api.assistant_new_function = lambda: 0
api.__all__ = [*api.__all__, "assistant_new_function"]
data = json.loads((check.ROOT / check.DATA).read_text())
questions = [line.split("\t") for line in (check.ROOT / check.QUESTIONS).read_text().splitlines()]
errors = check.check(data, questions, check.public(api))
assert "assistant_new_function: no entry" in errors, errors
"#,
    );
}

// Given the catalog, when metadata is compared to declarations, then forms and sources are real.
#[test]
fn metadata_and_record_examples_match_the_api() {
    python(
        r#"
import copy
import json
import tomllib
import pyrmathmaterialsoptical as api
from tools import check_assistant as check
from pyrmathmaterialsoptical import _native
entries = json.loads((check.ROOT / check.DATA).read_text())["functions"]
functions = check.public(api)
assert set(functions) == {name for name, _, _ in _native.PROTOTYPES}
bibliography = tomllib.loads((check.ROOT / "docs/bibliography/functions.toml").read_text())
for entry in entries:
    name = entry["function"]
    expected = [name + suffix for suffix in check.FORMS if name + suffix in api.__all__]
    assert entry["forms"] == expected, name
    source = bibliography[name]
    expected_source = {"derived": "derivation", "definition": "definition"}.get(source["kind"])
    assert entry["source"] == (expected_source or source["refs"][0]["work"]), name
    assert all(isinstance(x, str) and x for x in entry["other_names"]), name
    assert all(isinstance(x[k], str) and x[k] for x in entry["inputs"] + entry["outputs"] for k in ("name", "unit", "meaning")), name
    before = copy.deepcopy(entry)
    result = check.run(functions[name], entry)
    assert entry == before, name
    if name in {"find", "material", "parse_formula"}:
        assert isinstance(result, dict), name
    if name == "nk_from_permittivity":
        assert result == {"re": 2.0, "im": 0.0}
"#,
    );
}

// Given an installed wheel, when resources open its catalog, then it equals the documentation.
#[test]
fn installed_wheel_resource_equals_documentation() {
    let Some(interpreter) = std::env::var_os("ASSISTANT_WHEEL_PYTHON") else {
        eprintln!("installed wheel check runs in the assistant gate part after wheel installation");
        return;
    };
    let output = Command::new(interpreter)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env_remove("PYTHONPATH")
        .env_remove("RICEMATH_MATERIALS_OPTICAL_LIB")
        .env_remove("RICEMATH_MATERIALS_OPTICAL_PYO3")
        .args(["-I", "tools/python/check_assistant_resource.py"])
        .output()
        .expect("installed Python starts");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
