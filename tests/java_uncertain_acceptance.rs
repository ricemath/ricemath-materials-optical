//! Acceptance of the Java measured overloads: plain compatibility, reference replay, boundary
//! behaviour and the documentation order. The Java scenarios run when a Java 22 toolchain and the C
//! library are present; `java/gate.sh` runs them in the gate.
use std::fs;
use std::path::Path;
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

/// Compile every Java source once per test process and run `class` with `extra` arguments.
fn run_java(class: &str, extra: &[&str]) -> Option<String> {
    if !tool_present("javac", "-version") {
        return None;
    }
    let library = ["release", "debug"]
        .iter()
        .map(|p| format!("target/{p}/libricemath_materials_optical_capi.so"))
        .find(|p| Path::new(p).exists());
    let javac = Command::new("javac")
        .arg("-version")
        .output()
        .ok()
        .filter(|o| {
            let text = String::from_utf8_lossy(&o.stdout).into_owned()
                + &String::from_utf8_lossy(&o.stderr);
            text.split_whitespace()
                .nth(1)
                .and_then(|v| v.split('.').next())
                .and_then(|v| v.parse::<u32>().ok())
                .is_some_and(|major| major >= 22)
        })
        .ok_or(());
    let (Some(library), Ok(_)) = (library, javac) else {
        eprintln!("skipped: no Java toolchain or C library; java/gate.sh runs the scenarios");
        return None;
    };
    let classes = format!("target/java-acceptance-{class}");
    fs::create_dir_all(&classes).unwrap();
    let mut compile = Command::new("javac");
    compile.args(["--release", "22", "-Xlint:all", "-Werror", "-d", &classes]);
    for dir in ["java/src/main/java", "java/src/test/java"] {
        for entry in fs::read_dir(format!("{dir}/com/ricemath/materialsoptical")).unwrap() {
            compile.arg(entry.unwrap().path());
        }
    }
    assert!(compile.status().unwrap().success(), "javac");
    let run = Command::new("java")
        .args(["--enable-native-access=ALL-UNNAMED"])
        .arg(format!("-Dricemath.materials-optical.lib={library}"))
        .args(["-cp", &classes])
        .arg(format!("com.ricemath.materialsoptical.{class}"))
        .args(extra)
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    Some(String::from_utf8_lossy(&run.stdout).into_owned())
}

#[test]
fn plain_java_calls_compile_without_casts_and_keep_their_bits() {
    // OverloadTest calls every scoped plain method and its Measured.exact twin, and compares bits.
    if let Some(out) = run_java("OverloadTest", &[]) {
        assert!(out.contains("OverloadTest passed"));
    }
}

#[test]
fn java_measured_overloads_replay_the_reference_table() {
    if let Some(out) = run_java("ReplayTest", &["tests/data/uncertain_reference.tsv"]) {
        assert!(out.contains("ReplayTest passed"), "{out}");
    }
}

#[test]
fn java_boundary_errors_and_near_limit_warnings() {
    // UncertainTest checks the exception reason and input, near_limit warnings and availability.
    if let Some(out) = run_java("UncertainTest", &[]) {
        assert!(out.contains("UncertainTest passed"));
    }
}

#[test]
fn java_readme_shows_plain_calls_before_a_later_uncertainty_section() {
    let text = fs::read_to_string("java/README.md").unwrap();
    let example = text.find("## Example").unwrap();
    let section = text.find("## Uncertainty of inputs").unwrap();
    assert!(example < section, "plain example must come first");
    assert!(
        !text[..section].to_lowercase().contains("uncertain"),
        "no uncertainty terms before the section"
    );
    let body = &text[section..];
    assert!(body.contains("plain calls above do not change"));
    assert!(body.contains("| Plain call | Call with measured inputs |"));
    assert!(body.contains("MaterialsOptical.photonEnergyEv(0.8)"));
    assert!(body.contains("new Measured(0.8, 0.0001)"));
}
