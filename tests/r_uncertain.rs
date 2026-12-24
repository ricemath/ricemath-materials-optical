//! The R package accepts caller-owned S3 uncertain numbers under the plain function names.
//! The R checks run when Rscript, R CMD and the built C library are present; the source checks
//! always run. Scenarios: plain compatibility, mixed measured inputs, correlation, warnings and
//! errors, batch boundary.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SCOPED: [&str; 18] = [
    "absorption_coefficient",
    "extinction_coefficient",
    "photon_energy_ev",
    "wavelength_um",
    "wavenumber_per_cm",
    "wavelength_from_wavenumber_um",
    "frequency_thz",
    "wavelength_from_frequency_um",
    "permittivity_from_nk",
    "nk_from_permittivity",
    "drude",
    "tauc_lorentz",
    "conrady",
    "conrady_derivatives",
    "group_index",
    "group_velocity_dispersion",
    "dispersion_parameter",
    "abbe_number",
];

#[test]
fn every_scoped_r_function_has_an_uncertain_path_and_a_c_entry() {
    let r = fs::read_to_string("r/R/ricemath.R").unwrap();
    let c = fs::read_to_string("r/src/ricemath.c").unwrap();
    for name in SCOPED {
        assert!(r.contains(&format!("return(.rm_u(\"{name}\"")), "{name}");
        assert!(c.contains(&format!("PE({name},")), "{name}");
    }
    assert!(r.contains("return(.rm_u(\"refractive_index\""));
    assert!(c.contains("rm_materials_optical_refractive_index_propagate"));
}

#[test]
fn r_package_adds_no_imports() {
    let desc = fs::read_to_string("r/DESCRIPTION").unwrap();
    assert!(!desc.lines().any(|l| l.starts_with("Imports")));
    let uncertain = fs::read_to_string("r/R/uncertain.R").unwrap();
    assert!(!uncertain.contains("library("));
    assert!(!uncertain.contains("requireNamespace"));
}

fn tool(name: &str) -> bool {
    Command::new(name)
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            if entry.file_name() != "tests" {
                copy_dir(&entry.path(), &target);
            }
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

#[test]
fn r_uncertain_scenarios_pass_offline() {
    let root = std::env::current_dir().unwrap();
    let lib = root.join("target/release/libricemath_materials_optical_capi.a");
    if !tool("Rscript") || !tool("R") || !lib.exists() {
        eprintln!("skipped: Rscript or the built C library is missing");
        return;
    }
    let work: PathBuf = root.join("target/r-uncertain");
    let _ = fs::remove_dir_all(&work);
    copy_dir(&root.join("r"), &work.join("src-pkg"));
    let rlib = work.join("lib");
    fs::create_dir_all(&rlib).unwrap();
    let install = Command::new("R")
        .args(["CMD", "INSTALL", "--no-docs", "--no-test-load", "-l"])
        .arg(&rlib)
        .arg(work.join("src-pkg"))
        .env("RICEMATH_CAPI_INCLUDE", root.join("capi/include"))
        .env("RICEMATH_CAPI_LIB", root.join("target/release"))
        .output()
        .unwrap();
    assert!(
        install.status.success(),
        "{}",
        String::from_utf8_lossy(&install.stderr)
    );
    let run = Command::new("Rscript")
        .arg("tests/r/uncertain_checks.R")
        .arg(root.join("tests/data"))
        .env("R_LIBS", &rlib)
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&run.stdout);
    assert!(
        run.status.success(),
        "{out}\n{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(out.contains("DONE"), "{out}");
    for scenario in [
        "no Imports entry",
        "std_dev conrady 1",
        "same input reused cancels",
        "near_limit warning names input",
        "wholly unavailable result is an error",
        "batch array rejects measured numbers",
    ] {
        assert!(
            out.contains(&format!("PASS {scenario}")),
            "{scenario}\n{out}"
        );
    }
}
