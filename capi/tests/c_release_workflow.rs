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

#[test]
fn matrix_has_ten_entries_with_levels_and_no_fma() -> Checked {
    let text = read(".github/workflows/c-release.yml")?;
    let build = text.split("\n  release:\n").next().ok_or("no build job")?;
    let entries = build.matches("          - target: ").count();
    assert_eq!(entries, 10);
    assert_eq!(build.matches("level: baseline").count(), 6);
    assert_eq!(build.matches("level: x86-64-v3").count(), 2);
    assert_eq!(build.matches("level: x86-64-v4").count(), 2);
    assert!(build.contains("target: aarch64-pc-windows-msvc"));
    assert!(build.contains("os: windows-11-arm"));
    assert!(build.contains("-C target-cpu=$LEVEL -C target-feature=-fma"));
    assert!(!build.contains("target-cpu=native"));
    assert!(build.contains("-arch=$arch -host_arch=$arch"));
    assert!(build.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(build.contains("RICEMATH_MATERIALS_OPTICAL_LIB"));
    assert!(build.contains("built and not run"));
    assert!(build.contains("name: c-archive-${{ matrix.target }}-${{ matrix.level }}"));
    let release = text
        .split("\n  release:\n")
        .nth(1)
        .ok_or("no release job")?;
    assert!(release.contains("-eq 10"));
    assert!(!release.contains("-eq 5"));
    Ok(())
}

#[test]
fn docs_table_lists_normal_archive_first() -> Checked {
    let doc = read("docs/c-api.md")?;
    let normal = doc.find("(normal, recommended)").ok_or("no normal row")?;
    let v3 = doc.find("-x86-64-v3`").ok_or("no v3 row")?;
    assert!(normal < v3);
    assert!(doc.contains("/lib64/ld-linux-x86-64.so.2 --help"));
    assert!(doc.contains("A program stops on a processor below the level"));
    Ok(())
}
