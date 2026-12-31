//! Tests of tools/lint.sh with a temporary git repository and false linters.
//! The unpacked crate ships only tools/oracle/: repository lint tests print a message and pass.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Find the script only when the repository lint configuration folder is present.
fn script_at(root: &Path) -> Option<PathBuf> {
    let path = root.join("tools/lint.sh");
    if root.join("tools/lint").is_dir() {
        assert!(path.is_file(), "tools/lint.sh is absent");
        Some(path)
    } else {
        eprintln!("no tools/lint/ folder: repository lint test skipped");
        None
    }
}

fn run(dir: &Path, args: &[&str], envs: &[(&str, &Path)], program: &str) -> Output {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .current_dir(dir)
        .env("HOME", dir.join("home"));
    for (k, v) in envs {
        cmd.env(k, v);
    }
    cmd.output().expect("program starts")
}

fn git(dir: &Path, args: &[&str]) {
    let out = run(dir, args, &[], "git");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A temporary repository with the script, the folders `matlab` and `perl`, and a remote branch at HEAD.
fn repo(name: &str, tools: &[&str]) -> Option<(PathBuf, PathBuf)> {
    let script = script_at(Path::new(env!("CARGO_MANIFEST_DIR")))?;
    if Command::new("git").arg("--version").output().is_err() {
        eprintln!("no git: test skipped");
        return None;
    }
    let dir = std::env::temp_dir().join(format!("lint_script_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("tools")).expect("tools folder");
    fs::create_dir_all(dir.join("matlab")).expect("matlab folder");
    fs::create_dir_all(dir.join("perl")).expect("perl folder");
    fs::create_dir_all(dir.join("home")).expect("home folder");
    fs::copy(&script, dir.join("tools/lint.sh")).expect("copy script");
    fs::write(dir.join("matlab/a.m"), "x = 1;\n").expect("write");
    fs::write(dir.join("perl/a.pm"), "1;\n").expect("write");
    let bin = dir.join("bin");
    fs::create_dir_all(&bin).expect("bin folder");
    for tool in tools {
        let file = bin.join(tool);
        let body = "#!/bin/sh\necho \"$0\" >> \"$LINT_LOG\"\n[ ! -e matlab/bad.m ] || [ \"${0##*/}\" != mh_lint ]\n";
        fs::write(&file, body).expect("write tool");
        run(&dir, &["+x", file.to_str().expect("utf8")], &[], "chmod");
    }
    git(&dir, &["init", "-q"]);
    git(
        &dir,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "add",
            "-A",
        ],
    );
    git(
        &dir,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "commit",
            "-q",
            "-m",
            "x",
        ],
    );
    git(&dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    Some((dir, bin))
}

fn lint(dir: &Path, bin: &Path, args: &[&str]) -> (Output, String) {
    let log = dir.join("log.txt");
    let _ = fs::remove_file(&log);
    let path = format!("{}:/usr/bin:/bin", bin.display());
    let mut cmd = Command::new("sh");
    cmd.arg("tools/lint.sh").args(args).current_dir(dir);
    cmd.env("HOME", dir.join("home"))
        .env("PATH", path)
        .env("LINT_LOG", &log);
    let out = cmd.output().expect("script starts");
    (out, fs::read_to_string(&log).unwrap_or_default())
}

const TOOLS: [&str; 4] = ["mh_lint", "mh_style", "perlcritic", "podchecker"];

// Given a clean branch, when the script runs with no argument, then it names no language.
#[test]
fn clean_branch_lints_no_language() {
    let Some((dir, bin)) = repo("clean", &TOOLS) else {
        return;
    };
    let (out, log) = lint(&dir, &bin, &[]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    assert!(!text.contains("lint:"), "{text}");
    assert!(log.is_empty(), "{log}");
}

// Given a new file that is not in git, when the script runs, then it lints only that language.
#[test]
fn new_file_lints_only_its_language() {
    let Some((dir, bin)) = repo("new", &TOOLS) else {
        return;
    };
    fs::write(dir.join("perl/b.pm"), "1;\n").expect("write");
    let (out, log) = lint(&dir, &bin, &[]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    assert!(text.contains("lint: perl is done"), "{text}");
    assert!(!text.contains("matlab"), "{text}");
    assert!(
        log.contains("perlcritic") && !log.contains("mh_lint"),
        "{log}"
    );
}

// Given a finding, when the script runs, then it exits 1 and names the language.
#[test]
fn finding_exits_1_and_names_language() {
    let Some((dir, bin)) = repo("finding", &TOOLS) else {
        return;
    };
    fs::write(dir.join("matlab/bad.m"), "x = 1;\n").expect("write");
    let (out, _) = lint(&dir, &bin, &[]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(text.contains("lint: matlab has findings"), "{text}");
}

// Given a tool that is not installed, when the script needs it, then it fails.
#[test]
fn missing_tool_fails() {
    let Some((dir, bin)) = repo("missing", &["mh_style"]) else {
        return;
    };
    let (out, _) = lint(&dir, &bin, &["matlab"]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(text.contains("lint: matlab has findings"), "{text}");
}

// Given a package with only the shipped oracle, when locating the script, then repository tests skip.
#[test]
fn packaged_oracle_does_not_require_lint_script() {
    let dir = std::env::temp_dir().join(format!("lint_script_package_{}", std::process::id()));
    fs::create_dir_all(dir.join("tools/oracle")).expect("oracle folder");
    fs::write(
        dir.join("tools/oracle/gen_plain_api.rs"),
        "// package helper\n",
    )
    .expect("oracle helper");
    assert!(script_at(&dir).is_none());
    fs::remove_dir_all(dir).expect("remove package sandbox");
}

// Given repository lint configuration without its script, when locating it, then the test fails.
#[test]
#[should_panic(expected = "tools/lint.sh is absent")]
fn checkout_missing_lint_script_fails() {
    let dir = std::env::temp_dir().join(format!("lint_script_absent_{}", std::process::id()));
    fs::create_dir_all(dir.join("tools/lint")).expect("lint configuration folder");
    let result = std::panic::catch_unwind(|| script_at(&dir));
    fs::remove_dir_all(dir).expect("remove checkout sandbox");
    if let Err(error) = result {
        std::panic::resume_unwind(error);
    }
}
