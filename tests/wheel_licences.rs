//! Every workflow step that runs `maturin build` stages the licence files first (`tools/python/stage_licences.sh`),
//! and every job that builds wheels checks them (`tools/python/check_wheel_licences.py`) before its upload.
//! The test reads the workflow text; a changed copy of the text (a call taken out) is refused.

use std::fs;
use std::path::PathBuf;

const STAGE: &str = "tools/python/stage_licences.sh";
const CHECK: &str = "tools/python/check_wheel_licences.py";

// The crate package does not ship .github/, so these repository-only checks run from tools/gate.sh.
fn workflows() -> Vec<(String, String)> {
    ["wheels.yml", "platform-wheels.yml"]
        .into_iter()
        .filter_map(|name| {
            let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join(".github/workflows")
                .join(name);
            fs::read_to_string(&path)
                .ok()
                .map(|text| (name.to_owned(), text))
        })
        .collect()
}

// Split the text into the steps (lines that start a step with "      - ") and check each one that runs maturin build.
// Each job (a line with two spaces of indent that ends with ":") that builds wheels must check them before its upload.
fn problems(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    let mut step_start = 0;
    for i in 0..=lines.len() {
        let is_step = i == lines.len() || lines[i].starts_with("      - ");
        if is_step && i > step_start {
            let step = &lines[step_start..i];
            if let Some(build) = step.iter().position(|l| l.contains("maturin build")) {
                let staged = step[..build].iter().any(|l| l.contains(STAGE));
                if !staged {
                    found.push(format!(
                        "step without {STAGE} before maturin build: {}",
                        step[0].trim()
                    ));
                }
            }
            step_start = i;
        }
    }
    let mut job_start = None;
    for i in 0..=lines.len() {
        let is_job = i == lines.len()
            || (lines[i].starts_with("  ")
                && !lines[i].starts_with("   ")
                && lines[i].ends_with(':'));
        if is_job {
            if let Some(start) = job_start {
                let job = &lines[start..i];
                let builds = job.iter().any(|l| l.contains("maturin build"));
                if builds {
                    let upload = job.iter().position(|l| l.contains("upload-artifact"));
                    let checked = job.iter().position(|l| l.contains(CHECK));
                    match (checked, upload) {
                        (Some(c), Some(u)) if c < u => {}
                        _ => found.push(format!(
                            "job {} builds wheels without {CHECK} before its upload",
                            lines[start].trim()
                        )),
                    }
                }
            }
            job_start = Some(i);
        }
    }
    found
}

#[test]
fn every_maturin_build_step_stages_the_licence_files_first() {
    let workflows = workflows();
    if workflows.is_empty() {
        return;
    }
    for (name, text) in workflows {
        assert!(text.contains("maturin build"), "{name} has no wheel build");
        let bad: Vec<String> = problems(&text)
            .into_iter()
            .filter(|p| p.starts_with("step"))
            .collect();
        assert!(bad.is_empty(), "{name}: {bad:?}");
    }
}

#[test]
fn every_wheel_job_checks_its_wheels_before_the_upload() {
    let workflows = workflows();
    if workflows.is_empty() {
        return;
    }
    for (name, text) in workflows {
        let bad: Vec<String> = problems(&text)
            .into_iter()
            .filter(|p| p.starts_with("job"))
            .collect();
        assert!(bad.is_empty(), "{name}: {bad:?}");
    }
}

#[test]
fn a_changed_copy_without_the_stage_call_or_the_check_is_refused() {
    let workflows = workflows();
    if workflows.is_empty() {
        return;
    }
    for (name, text) in workflows {
        let without_stage = text
            .lines()
            .filter(|line| !line.contains(STAGE))
            .collect::<Vec<_>>()
            .join("\n");
        let stage_problems = problems(&without_stage);
        assert!(
            stage_problems.iter().any(|p| p.starts_with("step")),
            "{name}: {stage_problems:?}"
        );

        let without_check = text
            .lines()
            .filter(|line| !line.contains(CHECK))
            .collect::<Vec<_>>()
            .join("\n");
        let check_problems = problems(&without_check);
        assert!(
            check_problems.iter().any(|p| p.starts_with("job")),
            "{name}: {check_problems:?}"
        );
    }
}
