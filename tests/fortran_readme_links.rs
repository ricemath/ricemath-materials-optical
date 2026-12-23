//! Fortran page link rule: a link to a missing section becomes a code name.

use std::process::Command;

fn python(code: &str) -> (bool, String) {
    let out = Command::new("python3")
        .args(["-I", "-c", code])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

const LOAD: &str = "import sys,importlib.util as u;\
s=u.spec_from_file_location('g','fortran/tools/gen_binding.py');\
m=u.module_from_spec(s);sys.modules['g']=m;s.loader.exec_module(m);";

#[test]
fn committed_page_is_current() {
    let out = Command::new("python3")
        .args(["-I", "fortran/tools/gen_binding.py", "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs");
    assert!(out.status.success());
}

#[test]
fn missing_section_becomes_code_name() {
    let code = format!("{LOAD}print(m.unlink_missing('### a\\nsee [b](#b) now'))");
    let (ok, text) = python(&code);
    assert!(ok);
    assert!(text.contains("see `b` now"), "{text}");
}

#[test]
fn present_section_stays_link() {
    let code = format!("{LOAD}print(m.unlink_missing('### a\\n### b\\nsee [b](#b) now'))");
    let (ok, text) = python(&code);
    assert!(ok);
    assert!(text.contains("see [b](#b) now"), "{text}");
}
