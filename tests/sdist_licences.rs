//! The source package is built by `tools/python/build_sdist.sh`: the licence copies in python/ are moved out
//! for maturin and put back on exit, and no workflow runs `maturin sdist` directly.
//! The maturin program is a stub here (MATURIN=...): it records what it found in python/ and writes an
//! archive with those files at its root, so the test runs offline and in well under a second.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const LICENCES: [&str; 3] = ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"];

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

// A fresh copy of the script and a python/ folder with the three licence copies, in a temporary tree.
// None when the script is not in this tree: the crate package does not ship tools/, so the two script
// tests run only from the repository (tools/gate.sh), as the other repository-only tests do.
fn tree(name: &str) -> Option<PathBuf> {
    let script = repo().join("tools/python/build_sdist.sh");
    if !script.is_file() {
        return None;
    }
    let root = std::env::temp_dir().join(format!("sdist-licences-{}-{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("tools/python")).unwrap();
    fs::create_dir_all(root.join("python")).unwrap();
    fs::copy(script, root.join("tools/python/build_sdist.sh")).unwrap();
    fs::write(
        root.join("python/pyproject.toml"),
        "[project]\nname = \"x\"\n",
    )
    .unwrap();
    for licence in LICENCES {
        fs::write(root.join(licence), format!("text of {licence}\n")).unwrap();
        fs::write(
            root.join("python").join(licence),
            format!("text of {licence}\n"),
        )
        .unwrap();
    }
    Some(root)
}

// Stub maturin, run in python/: takes the licence files from the root crate (../) as maturin does, refuses
// a copy in python/ ("already added"), then writes pkg.tar.gz with the three files at its root.
fn stub(root: &Path) -> PathBuf {
    let path = root.join("maturin-stub.sh");
    let body = r#"#!/usr/bin/env bash
set -euo pipefail
out="$3"
stage="$(mktemp -d)"
[ "$1" = sdist ] || exit 3
for licence in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ -f "$licence" ]; then echo "File $licence was already added" >&2; exit 4; fi
  cp "../$licence" "$stage/$licence"
done
tar czf "$out/pkg-0.1.0.tar.gz" -C "$stage" .
rm -rf "$stage"
"#;
    fs::write(&path, body).unwrap();
    path
}

fn run(root: &Path, out: &Path, maturin: &Path) -> std::process::ExitStatus {
    Command::new("bash")
        .arg(root.join("tools/python/build_sdist.sh"))
        .arg(out)
        .env("MATURIN", format!("bash {}", maturin.display()))
        .status()
        .unwrap()
}

#[test]
fn script_builds_package_with_licence_copies_present_and_restores_them() {
    let Some(root) = tree("ok") else { return };
    let maturin = stub(&root);
    let out = root.join("out");
    let status = run(&root, &out, &maturin);
    assert!(status.success(), "build_sdist.sh failed: {status}");

    let archive = fs::read_dir(&out)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.extension().is_some_and(|x| x == "gz"))
        .expect("an archive in the out folder");
    let listing = Command::new("tar")
        .arg("tzf")
        .arg(&archive)
        .output()
        .unwrap();
    let names: Vec<String> = String::from_utf8(listing.stdout)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    for licence in LICENCES {
        let count = names
            .iter()
            .filter(|n| n.as_str() == licence || n.as_str() == format!("./{licence}"))
            .count();
        assert_eq!(
            count, 1,
            "{licence} must be one time at the root of the archive: {names:?}"
        );
    }

    for licence in LICENCES {
        let back = fs::read_to_string(root.join("python").join(licence)).unwrap();
        assert_eq!(
            back,
            format!("text of {licence}\n"),
            "{licence} must be back in python/"
        );
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn copies_are_restored_after_a_failed_build() {
    let Some(root) = tree("fail") else { return };
    let maturin = root.join("failing.sh");
    fs::write(&maturin, "#!/usr/bin/env bash\nexit 7\n").unwrap();
    let out = root.join("out");
    let status = run(&root, &out, &maturin);
    assert!(!status.success(), "a failing maturin must fail the script");
    for licence in LICENCES {
        assert!(
            root.join("python").join(licence).is_file(),
            "{licence} must be back after a failure"
        );
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn no_workflow_runs_maturin_sdist_directly() {
    for file in [
        ".github/workflows/wheels.yml",
        ".github/workflows/platform-wheels.yml",
    ] {
        let path = repo().join(file);
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        for (number, line) in text.lines().enumerate() {
            let words: Vec<&str> = line.split_whitespace().collect();
            let direct = words
                .windows(2)
                .any(|w| w[0] == "maturin" && w[1] == "sdist")
                || words
                    .windows(3)
                    .any(|w| w[0] == "-m" && w[1] == "maturin" && w[2] == "sdist");
            assert!(
                !direct,
                "{file}:{} runs maturin sdist directly: {line}",
                number + 1
            );
        }
    }
}
