//! Every in-scope Java method that has a C `_propagate` function has a same-name overload whose
//! arguments are all `Measured`, and the Java scenario test runs when a Java 22 toolchain and the
//! C library are present.
use std::fs;
use std::path::Path;
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

const DIR: &str = "java/src/main/java/com/ricemath/materialsoptical";

fn camel(name: &str) -> String {
    let mut words = name.split('_');
    let mut out = words.next().unwrap_or_default().to_string();
    for word in words {
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            out.push(first.to_ascii_uppercase());
            out.extend(chars);
        }
    }
    out
}

#[test]
fn every_propagate_function_has_a_measured_overload() {
    let header = fs::read_to_string("capi/include/ricemath_materials_optical_uncertain.h").unwrap();
    let text = fs::read_to_string(format!("{DIR}/MaterialsOptical.java")).unwrap();
    let mut count = 0;
    for name in header
        .lines()
        .filter_map(|line| line.strip_prefix("int32_t rm_materials_optical_"))
        .filter_map(|rest| rest.split_once("_propagate(").map(|(n, _)| camel(n)))
    {
        let head = format!("public static PropagationResult {name}(");
        let line = text
            .lines()
            .find(|l| l.contains(&head))
            .unwrap_or_else(|| panic!("no Measured overload of {name}"));
        assert!(line.contains("Measured "), "{name}");
        assert!(!line.contains("double "), "{name}");
        count += 1;
    }
    assert_eq!(count, 19);
}

#[test]
fn java_overload_scenarios_pass() {
    if !tool_present("javac", "-version") {
        return;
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
        return;
    };
    let classes = "target/java-overload-test";
    fs::create_dir_all(classes).unwrap();
    let mut compile = Command::new("javac");
    compile.args(["--release", "22", "-Xlint:all", "-Werror", "-d", classes]);
    for dir in ["java/src/main/java", "java/src/test/java"] {
        for entry in fs::read_dir(format!("{dir}/com/ricemath/materialsoptical")).unwrap() {
            compile.arg(entry.unwrap().path());
        }
    }
    assert!(compile.status().unwrap().success(), "javac");
    let run = Command::new("java")
        .args(["--enable-native-access=ALL-UNNAMED"])
        .arg(format!("-Dricemath.materials-optical.lib={library}"))
        .args(["-cp", classes, "com.ricemath.materialsoptical.OverloadTest"])
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(String::from_utf8_lossy(&run.stdout).contains("OverloadTest passed"));
}
