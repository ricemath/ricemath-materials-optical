//! The release workflows run to their end: each `$LIB_` name is defined, each job that calls
//! `cpanm`, `pytest`, `javac`, `java` or `mvn` installs it first, and the CPAN tag check works.
//! These checks read `.github/workflows/`, which the crate package does not ship, so they run
//! from the repository (tools/gate.sh).
use std::fs;
use std::path::Path;
use std::process::Command;

fn workflows() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out: Vec<(String, String)> = entries
        .filter_map(Result::ok)
        .filter(|e| e.path().extension().is_some_and(|x| x == "yml"))
        .map(|e| {
            let text = fs::read_to_string(e.path()).unwrap_or_default();
            (e.file_name().to_string_lossy().into_owned(), text)
        })
        .collect();
    out.sort();
    out
}

/// Split a workflow into (job name, lines of the job).
fn jobs(text: &str) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if !line.starts_with(' ') && !line.is_empty() {
            in_jobs = false;
            continue;
        }
        let is_job = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim_start().starts_with('#');
        if is_job {
            out.push((line.trim().trim_end_matches(':').to_string(), Vec::new()));
        } else if let Some(job) = out.last_mut() {
            job.1.push(line.to_string());
        }
    }
    out
}

fn code_lines(lines: &[String]) -> Vec<&String> {
    lines
        .iter()
        .filter(|l| {
            let t = l.trim_start();
            !t.starts_with('#') && !t.starts_with("name:") && !t.starts_with("- name:")
        })
        .collect()
}

fn has_token(line: &str, word: &str) -> bool {
    line.split(|c: char| c.is_whitespace() || "\"'();|&`".contains(c))
        .any(|t| t == word)
}

fn first_line(lines: &[&String], pred: impl Fn(&str) -> bool) -> Option<usize> {
    lines.iter().position(|l| pred(l))
}

fn lib_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("LIB_") {
        let before = &rest[..i];
        let tail = &rest[i..];
        let len = tail
            .find(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
            .unwrap_or(tail.len());
        let boundary = !before.ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_');
        if boundary && len > 4 {
            names.push(tail[..len].to_string());
        }
        rest = &tail[len.max(4)..];
    }
    names.sort();
    names.dedup();
    names
}

/// Names that are used but not defined, as "file: NAME".
fn undefined_lib_names(name: &str, text: &str) -> Vec<String> {
    lib_names(text)
        .into_iter()
        .filter(|n| {
            !text
                .lines()
                .any(|l| l.trim_start().starts_with(&format!("{n}:")))
        })
        .map(|n| format!("{name}: {n}"))
        .collect()
}

#[test]
fn every_lib_name_is_defined() {
    let missing: Vec<String> = workflows()
        .iter()
        .flat_map(|(n, t)| undefined_lib_names(n, t))
        .collect();
    assert!(missing.is_empty(), "undefined $LIB_ names: {missing:?}");
}

#[test]
fn an_undefined_lib_name_fails_and_is_named() {
    let text = "env:\n  LIB_A: x\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    assert_eq!(undefined_lib_names("t.yml", text), vec!["t.yml: LIB_B"]);
}

#[test]
fn cpanm_and_pytest_are_installed_before_use() {
    let mut bad = Vec::new();
    for (file, text) in workflows() {
        for (job, lines) in jobs(&text) {
            let code = code_lines(&lines);
            if let Some(use_at) = first_line(&code, |l| has_token(l, "cpanm")) {
                let install =
                    first_line(&code, |l| l.contains("install") && l.contains("cpanminus"));
                if install.is_none_or(|i| i > use_at) {
                    bad.push(format!("{file}/{job}: cpanm without an earlier install"));
                }
                let joined = lines.join("\n");
                if !(joined.contains("PERL5LIB=") && joined.contains("GITHUB_ENV")) {
                    bad.push(format!(
                        "{file}/{job}: cpanm without PERL5LIB in GITHUB_ENV"
                    ));
                }
            }
            if let Some(use_at) = first_line(&code, |l| {
                l.contains("pytest") && !l.contains("install") && !l.contains("--version")
            }) {
                let install = first_line(&code, |l| l.contains("install") && l.contains("pytest"));
                if install.is_none_or(|i| i > use_at) {
                    bad.push(format!("{file}/{job}: pytest without an earlier install"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn each_java_job_has_the_setup_java_step() {
    let mut bad = Vec::new();
    for (file, text) in workflows() {
        for (job, lines) in jobs(&text) {
            let code = code_lines(&lines);
            let uses = first_line(&code, |l| {
                ["javac", "java", "mvn"].iter().any(|w| has_token(l, w))
            });
            if let Some(use_at) = uses {
                let setup = first_line(&code, |l| l.contains("actions/setup-java@"));
                if setup.is_none_or(|i| i > use_at) {
                    bad.push(format!("{file}/{job}: Java used without setup-java before"));
                }
            }
            let joined = lines.join("\n");
            for old in ["JAVA_HOME_", "JAVA_HOME*", "install-jdk.sh"] {
                if file == "maven.yml" && joined.contains(old) {
                    bad.push(format!("{file}/{job}: {old} still used"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

/// The `run:` text of the step with this name.
fn step_run(text: &str, step: &str) -> String {
    let mut lines = text.lines().skip_while(|l| !l.contains(step));
    let mut out = String::new();
    let mut in_run = false;
    lines.next();
    for line in lines {
        if in_run {
            if line.starts_with("          ") || line.trim().is_empty() {
                out.push_str(line.trim_start_matches(' '));
                out.push('\n');
                continue;
            }
            break;
        }
        if line.trim() == "run: |" {
            in_run = true;
        }
    }
    out
}

fn tag_check(tag: &str, tarball: &str) -> Option<bool> {
    let text = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/cpan.yml"),
    )
    .unwrap_or_default();
    if text.is_empty() {
        return None;
    }
    let script = step_run(&text, "Check the tag version against the tarball");
    assert!(!script.is_empty(), "step not found");
    let dir = std::env::temp_dir().join(format!("cpan-tag-{}-{tag}-{tarball}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(tarball), b"").unwrap();
    let env_file = dir.join("github_env");
    fs::write(&env_file, b"").unwrap();
    let ok = Command::new("bash")
        .arg("-c")
        .arg(&script)
        .current_dir(&dir)
        .env("TAG_REF", tag)
        .env("GITHUB_ENV", &env_file)
        .output()
        .unwrap()
        .status
        .success();
    let _ = fs::remove_dir_all(&dir);
    Some(ok)
}

#[test]
fn the_cpan_tag_check_takes_the_v_from_both_sides() {
    for tarball in [
        "Math-RiceMath-MaterialsOptical-v0.2.0.tar.gz",
        "Math-RiceMath-MaterialsOptical-0.2.0.tar.gz",
    ] {
        assert!(
            tag_check("v0.2.0", tarball) != Some(false),
            "v0.2.0 / {tarball}"
        );
        assert!(
            tag_check("perl-v0.2.0", tarball) != Some(false),
            "perl-v0.2.0 / {tarball}"
        );
        assert!(
            tag_check("v0.2.1", tarball) != Some(true),
            "v0.2.1 / {tarball}"
        );
    }
}
