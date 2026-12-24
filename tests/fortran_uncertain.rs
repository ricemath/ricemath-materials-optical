//! Fortran binding of the measured generics: the Fortran programs of `fortran/test/` are built
//! with gfortran against the C library and run here. A machine without gfortran skips the build.
//! Criteria: plain Fortran compatibility (`replay`, `rejects`), reference agreement,
//! covariance and exact inputs, invalid inputs, limit warning and corner propagation (`uncertain`).
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

type TestResult = Result<(), Box<dyn core::error::Error>>;

const FLAGS: [&str; 9] = [
    "-std=f2018",
    "-Wall",
    "-Wextra",
    "-Werror",
    "-Wno-compare-reals",
    "-Wno-unused-dummy-argument",
    "-Wno-uninitialized",
    "-Wno-maybe-uninitialized",
    "-ffree-line-length-none",
];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn has_gfortran() -> bool {
    Command::new("gfortran")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

/// The folder of the C library built by the same cargo profile family, if it exists.
fn library_dir() -> Option<PathBuf> {
    ["release", "debug"]
        .iter()
        .map(|p| root().join("target").join(p))
        .find(|d| d.join("libricemath_materials_optical_capi.so").exists())
}

/// Compile the module and one program once per test process; return the program path.
fn build(program: &str) -> Result<Option<PathBuf>, Box<dyn core::error::Error>> {
    static LOCK: OnceLock<std::sync::Mutex<()>> = OnceLock::new();
    let guard = LOCK.get_or_init(|| std::sync::Mutex::new(())).lock();
    let Some(lib) = library_dir() else {
        return Ok(None);
    };
    if !has_gfortran() {
        return Ok(None);
    }
    let work = root()
        .join("target")
        .join("fortran-uncertain")
        .join(program);
    std::fs::create_dir_all(&work)?;
    let exe = work.join(program);
    let status = Command::new("gfortran")
        .args(FLAGS)
        .arg("-fcheck=all")
        .arg(format!("-J{}", work.display()))
        .arg(format!("-I{}", root().join("fortran/test").display()))
        .arg(root().join("fortran/src/ricemath_materialsoptical.f90"))
        .arg(root().join(format!("fortran/test/{program}.f90")))
        .arg(format!("-L{}", lib.display()))
        .arg(format!("-Wl,-rpath,{}", lib.display()))
        .args([
            "-lricemath_materials_optical_capi",
            "-ldl",
            "-lpthread",
            "-lm",
            "-o",
        ])
        .arg(&exe)
        .status()?;
    drop(guard);
    assert!(status.success(), "gfortran failed for {program}");
    Ok(Some(exe))
}

fn run(program: &str, args: &[&Path]) -> Result<String, Box<dyn core::error::Error>> {
    let Some(exe) = build(program)? else {
        return Ok(String::new());
    };
    let out = Command::new(exe)
        .args(args)
        .current_dir(root().join("fortran"))
        .output()?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        out.status.success(),
        "{program} failed:\n{text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(text)
}

#[test]
fn fortran_plain_compatibility() -> TestResult {
    // The plain specific procedures are unchanged: the fixture replay and the rejects program
    // run through the same generic names without edits.
    let replay = run("replay", &[])?;
    let rejects = run("rejects", &[])?;
    if library_dir().is_some() && has_gfortran() {
        assert!(replay.contains("failures=0"), "{replay}");
        assert!(rejects.contains("rejects: ok"), "{rejects}");
    }
    Ok(())
}

#[test]
fn fortran_reference_covariance_invalid_limit_and_corner() -> TestResult {
    let text = run("uncertain", &[&root()])?;
    if library_dir().is_some() && has_gfortran() {
        assert!(text.contains("failures=0"), "{text}");
        assert!(text.contains("uncertain: rows="), "{text}");
    }
    Ok(())
}

#[test]
fn fortran_generics_are_generated_and_current() -> TestResult {
    let generated =
        std::fs::read_to_string(root().join("fortran/src/ricemath_materialsoptical.f90"))?;
    assert_eq!(
        generated
            .matches("module procedure rm_materialsoptical_")
            .count(),
        18
    );
    assert!(generated.contains("interface rm_materialsoptical_abbe_number"));
    assert!(generated.contains("rm_materials_optical_abbe_number_propagate"));
    assert!(generated.contains("function rm_note_text"));
    let page = std::fs::read_to_string(root().join("fortran/README.md"))?;
    let plain = page
        .find("## Refractive index from")
        .ok_or("plain section")?;
    let measured = page
        .find("## Uncertain inputs")
        .ok_or("uncertain section")?;
    assert!(plain < measured, "plain usage comes first");
    assert!(page.contains("Plain calls do not change"));
    Ok(())
}
