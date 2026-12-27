//! `release-ci.yml` tests the unpacked crate package in each of its three jobs. The test reads text only.

use core::error::Error;
use std::fs;
use std::path::Path;

type Checked<T = ()> = Result<T, Box<dyn Error>>;

fn workflow() -> Checked<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/release-ci.yml");
    Ok(fs::read_to_string(path)?)
}

/// The text of one job: from its header line to the next job header.
fn job<'a>(text: &'a str, name: &str) -> Result<&'a str, String> {
    let header = format!("\n  {name}:\n");
    let start = text.find(&header).ok_or(format!("job {name} is missing"))? + 1;
    let rest = &text[start..];
    let end = rest
        .match_indices("\n  ")
        .map(|(at, _)| at + 1)
        .find(|&at| {
            let line = &rest[at..];
            !line.starts_with("   ")
                && line.contains(":\n")
                && at > 0
                && line
                    .find('\n')
                    .is_some_and(|n| !line[..n].starts_with("  #"))
        })
        .unwrap_or(rest.len());
    Ok(&rest[..end])
}

fn covers_all_c_tests(body: &str) -> bool {
    let files = fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests"))
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "rs"))
                .count()
        })
        .unwrap_or_default();
    files > 0
        && body.lines().any(|line| {
            let command = line.trim();
            command.starts_with("cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"")
                && !command.contains("--test ")
        })
}

fn check(text: &str) -> Result<(), String> {
    for name in ["native", "musl", "emulated"] {
        let body = job(text, name)?;
        if !body.contains("cargo package --no-verify --allow-dirty --locked") {
            return Err(format!("job {name} does not make the package"));
        }
        if !body.contains("tar -xzf") || !body.contains("package-test") {
            return Err(format!("job {name} does not test the unpacked package"));
        }
        if !covers_all_c_tests(body) {
            return Err(format!("job {name} does not run every C package test"));
        }
        if !body.contains("expected exactly one .crate file") && name != "emulated" {
            return Err(format!("job {name} does not check for one .crate file"));
        }
    }
    if !job(text, "native")?.contains("cygpath -u") {
        return Err("the Windows path does not go through cygpath".into());
    }
    if !job(text, "emulated")?.contains("cross test --release --target") {
        return Err("the emulated job does not run cross test in the unpacked folder".into());
    }
    Ok(())
}

#[test]
fn each_job_tests_the_unpacked_package() -> Checked {
    check(&workflow()?)?;
    Ok(())
}

#[test]
fn check_fails_when_cygpath_is_removed() -> Checked {
    let bad = workflow()?.replace("cygpath -u", "echo");
    assert!(check(&bad).is_err());
    Ok(())
}

#[test]
fn check_fails_when_the_native_job_loses_the_one_crate_check() -> Checked {
    let bad = workflow()?.replacen("expected exactly one .crate file", "ok", 1);
    assert!(check(&bad).is_err());
    Ok(())
}

#[test]
fn emulated_targets_have_a_cross_config() -> Checked {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/cross.toml");
    let text = fs::read_to_string(path)?;
    for target in [
        "i686-unknown-linux-gnu",
        "armv7-unknown-linux-gnueabihf",
        "s390x-unknown-linux-gnu",
        "riscv64gc-unknown-linux-gnu",
        "powerpc64le-unknown-linux-gnu",
    ] {
        assert!(text.contains(&format!("[target.{target}]")), "{target}");
    }
    Ok(())
}

#[test]
fn check_fails_when_a_c_test_file_is_not_covered_by_a_full_package_command() -> Checked {
    // Given the old workflow's named single test, when coverage is checked, then it fails.
    let old = workflow()?.replace(
        "cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"",
        "cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\" --test mutants_1_error_kind",
    );
    assert!(check(&old).is_err());
    Ok(())
}
