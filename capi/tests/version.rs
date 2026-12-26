//! Every package of the repository has the version of the root crate, and the gate checks the
//! Python package. This test is outside the root crate because it reads `tools/`.

use core::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

mod tool_present;
use tool_present::tool_present;

type Checked<T = ()> = Result<T, Box<dyn Error>>;

fn read(path: &str) -> Checked<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    Ok(fs::read_to_string(root.join(path))?)
}

/// The value of the first line that starts with `key`, without quotes.
fn value<'a>(text: &'a str, key: &str) -> Checked<&'a str> {
    let line = text.lines().find_map(|line| line.strip_prefix(key));
    Ok(line
        .ok_or_else(|| format!("no line {key}"))?
        .trim_matches('"'))
}

fn crate_version() -> Checked<String> {
    Ok(value(&read("Cargo.toml")?, "version = ")?.to_owned())
}

#[test]
fn every_package_states_the_crate_version() -> Checked {
    // Given the head, when each package file is read, then it states the root version.
    let version = crate_version()?;
    for path in [
        "capi/Cargo.toml",
        "wasm/Cargo.toml",
        "python/pyo3/Cargo.toml",
        "python/pyproject.toml",
    ] {
        assert_eq!(value(&read(path)?, "version = ")?, version, "{path}");
    }
    assert_eq!(value(&read("CITATION.cff")?, "version: ")?, version);
    Ok(())
}

#[test]
fn lock_files_state_the_crate_version_for_own_packages() -> Checked {
    // Given every Cargo.lock, when own entries are read, then each states the root version.
    let version = crate_version()?;
    for (path, own) in [("Cargo.lock", 3), ("python/pyo3/Cargo.lock", 3)] {
        let text = read(path)?;
        let entries: Vec<&str> = text
            .split("[[package]]")
            .filter(|entry| {
                // The shared number crate has its own version.
                !entry.contains("name = \"ricemath-core\"")
                    && (entry.contains("name = \"ricemath-") || entry.contains("name = \"pyrmath"))
            })
            .collect();
        assert_eq!(entries.len(), own, "{path}");
        for entry in entries {
            assert_eq!(value(entry, "version = ")?, version, "{path}: {entry}");
        }
    }
    Ok(())
}

/// Runs the Python version check of `tools/gate.sh` on a tree with these two versions.
fn gate_check(case: &str, crate_version: &str, python_version: &str) -> Checked<Option<Output>> {
    let gate = read("tools/gate.sh")?;
    let script = gate
        .split_once("step \"python version:")
        .and_then(|(_, step)| step.split_once("<<'PY'\n"))
        .and_then(|(_, body)| body.split_once("\nPY\n"))
        .ok_or("the gate has no python version check")?
        .0;
    let tree = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(case);
    fs::create_dir_all(tree.join("python"))?;
    for (path, table, version) in [
        ("Cargo.toml", "package", crate_version),
        ("python/pyproject.toml", "project", python_version),
    ] {
        let text = format!("[{table}]\nversion = \"{version}\"\n");
        fs::write(tree.join(path), text)?;
    }
    if !tool_present("python3", "--version") {
        return Ok(None);
    }
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(tree)
        .output()?;
    Ok(Some(output))
}

#[test]
fn gate_check_fails_when_the_python_version_differs() -> Checked {
    // Given a pyproject version that differs, when the gate check runs, then it fails.
    let Some(output) = gate_check("version-differs", "0.1.1", "0.1.0")? else {
        return Ok(());
    };
    assert!(!output.status.success());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("differs from Cargo.toml"), "{error}");
    Ok(())
}

#[test]
fn gate_check_passes_when_the_versions_are_equal() -> Checked {
    // Given equal versions, when the gate check runs, then it passes.
    let Some(output) = gate_check("version-equal", "0.1.1", "0.1.1")? else {
        return Ok(());
    };
    assert!(output.status.success(), "{output:?}");
    Ok(())
}
