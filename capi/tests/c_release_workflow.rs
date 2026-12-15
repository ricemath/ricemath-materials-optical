//! The release workflow for the C archives keeps its safety rules. The test reads text only.

use core::error::Error;
use std::fs;
use std::path::Path;

type Checked<T = ()> = Result<T, Box<dyn Error>>;

fn read(path: &str) -> Checked<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    Ok(fs::read_to_string(root.join(path))?)
}

const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn check_workflow(text: &str) -> Result<(), String> {
    for need in ["'v*'", "'c-v*'", "workflow_dispatch:", "SHA256SUMS.txt"] {
        if !text.contains(need) {
            return Err(format!("missing {need}"));
        }
    }
    for target in TARGETS {
        if !text.contains(target) {
            return Err(format!("missing target {target}"));
        }
    }
    for line in text.lines().filter(|l| l.contains("uses:")) {
        let spec = line.split("uses:").nth(1).unwrap_or("").trim();
        let sha = spec
            .split('@')
            .nth(1)
            .unwrap_or("")
            .split_whitespace()
            .next()
            .unwrap_or("");
        if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("unpinned action: {line}"));
        }
    }
    let release = text
        .split("\n  release:\n")
        .nth(1)
        .ok_or("no release job")?;
    let cond = release
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .ok_or("release job has no if")?;
    if !cond.contains("github.event_name == 'push'") || !cond.contains("refs/tags/") {
        return Err("release job not gated on tag push".into());
    }
    Ok(())
}

#[test]
fn workflow_passes_the_checks() -> Checked {
    let text = read(".github/workflows/c-release.yml")?;
    check_workflow(&text)?;
    Ok(())
}

#[test]
fn check_fails_when_a_pin_is_removed() -> Checked {
    let text = read(".github/workflows/c-release.yml")?;
    let bad = text.replacen(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
        1,
    );
    assert!(check_workflow(&bad).is_err());
    Ok(())
}

#[test]
fn check_fails_when_dispatch_can_release() -> Checked {
    let text = read(".github/workflows/c-release.yml")?;
    let bad = text.replacen("github.event_name == 'push' && ", "", 1);
    assert!(check_workflow(&bad).is_err());
    Ok(())
}

#[test]
fn docs_describe_the_archives() -> Checked {
    let doc = read("docs/c-api.md")?;
    for need in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-materials-optical/releases",
        "ricemath-materials-optical-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(doc.contains(need), "missing {need}");
    }
    Ok(())
}
