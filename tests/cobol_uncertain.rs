//! COBOL binding of the measured inputs: the programs of `cobol/` are built with cobc against the C
//! library and run here. A machine without cobc or without the built library skips the build.
//! Criteria: reference agreement, covariance and exact inputs, invalid inputs, limit warning,
//! corner and unavailable outputs (`cobol/test/uncertain.cob`), the example with note text
//! (`cobol/example/uncertain.cob`), and the generated copybooks and the page.
use std::path::PathBuf;
use std::process::Command;

type TestResult = Result<(), Box<dyn core::error::Error>>;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn library_dir() -> Option<PathBuf> {
    ["release", "debug"]
        .iter()
        .map(|p| root().join("target").join(p))
        .find(|d| d.join("libricemath_materials_optical_capi.so").exists())
}

fn has_cobc() -> bool {
    Command::new("cobc")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

/// Build one program and run it from the repository root; `None` when the tools are absent.
fn run(source: &str, name: &str) -> Result<Option<String>, Box<dyn core::error::Error>> {
    let Some(lib) = library_dir() else {
        return Ok(None);
    };
    if !has_cobc() {
        return Ok(None);
    }
    let work = root().join("target").join("cobol-uncertain");
    std::fs::create_dir_all(&work)?;
    let exe = work.join(name);
    let built = Command::new("cobc")
        .args(["-x", "-free", "-fstatic-call", "-I"])
        .arg(root().join("cobol/copybooks"))
        .arg("-o")
        .arg(&exe)
        .arg(root().join(source))
        .arg(format!("-L{}", lib.display()))
        .arg("-lricemath_materials_optical_capi")
        .output()?;
    assert!(
        built.status.success(),
        "cobc failed for {source}: {}",
        String::from_utf8_lossy(&built.stderr)
    );
    let out = Command::new(&exe)
        .current_dir(root())
        .env("LD_LIBRARY_PATH", &lib)
        .output()?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(out.status.success(), "{name} failed:\n{text}");
    Ok(Some(text))
}

#[test]
fn cobol_reference_covariance_invalid_limit_corner_and_unavailable() -> TestResult {
    if let Some(text) = run("cobol/test/uncertain.cob", "uncertain")? {
        assert!(text.contains("failures=+0000000000"), "{text}");
        assert!(text.contains("uncertain: rows="), "{text}");
    }
    Ok(())
}

#[test]
fn cobol_example_reads_note_text() -> TestResult {
    if let Some(text) = run("cobol/example/uncertain.cob", "example")? {
        assert!(text.contains("absorption note: no warning"), "{text}");
        assert!(
            text.contains("refractive_index note: near_limit:") && text.contains("(input 1)"),
            "{text}"
        );
    }
    Ok(())
}

#[test]
fn cobol_copybooks_are_generated_and_current() -> TestResult {
    let ok = Command::new("python3")
        .args(["-I", "cobol/tools/gen_uncertain.py", "--check"])
        .current_dir(root())
        .status()
        .map_or(true, |s| s.success());
    assert!(ok, "cobol/copybooks/ricemathunc*.cpy are not current");
    let proc = std::fs::read_to_string(root().join("cobol/copybooks/ricemathuncp.cpy"))?;
    assert_eq!(proc.matches("_propagate\" using").count(), 19);
    let page = std::fs::read_to_string(root().join("cobol/README.md"))?;
    let plain = page.find("## Plain calls").ok_or("plain section")?;
    let measured = page
        .find("## Uncertain inputs")
        .ok_or("uncertain section")?;
    assert!(plain < measured, "plain usage comes first");
    assert!(page.contains("Plain calls do not change"));
    Ok(())
}
