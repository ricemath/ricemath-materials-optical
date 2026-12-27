//! On Linux the shared library has the SONAME `lib<name>.so`, and a program linked with its full path
//! needs only that short name at run time.
#![cfg(target_os = "linux")]

use core::error::Error;
use std::path::{Path, PathBuf};
use std::process::Command;

type Checked<T = ()> = Result<T, Box<dyn Error>>;

const SHORT_NAME: &str = "libricemath_materials_optical_capi.so";

/// The built shared library, in the folder of the profile that holds this test binary, or else in
/// `target/release/`. The test binary lives in `target/<profile>/build/.../out/` or `target/<profile>/deps/`.
fn shared_library() -> Checked<PathBuf> {
    let exe = std::env::current_exe()?;
    let profile = exe
        .ancestors()
        .find(|dir| {
            matches!(
                dir.file_name().and_then(|n| n.to_str()),
                Some("debug" | "release")
            )
        })
        .ok_or("no target profile folder above the test binary")?;
    let here = profile.join(SHORT_NAME);
    if here.exists() {
        return Ok(here);
    }
    let release = profile
        .parent()
        .ok_or("no target folder")?
        .join("release")
        .join(SHORT_NAME);
    if release.exists() {
        return Ok(release);
    }
    Err(format!(
        "{SHORT_NAME} is not built; run cargo build --release -p ricemath-materials-optical-capi"
    )
    .into())
}

/// The `readelf -d` lines of a file, split into (tag, bracketed value) pairs.
fn dynamic_entries(path: &Path) -> Checked<Vec<(String, String)>> {
    let out = Command::new("readelf").arg("-d").arg(path).output()?;
    if !out.status.success() {
        return Err(format!("readelf failed on {}", path.display()).into());
    }
    let text = String::from_utf8(out.stdout)?;
    let mut entries = Vec::new();
    for line in text.lines() {
        if let (Some(open), Some(close)) = (line.find('['), line.rfind(']')) {
            if open < close {
                let tag = if line.contains("(SONAME)") {
                    "SONAME"
                } else if line.contains("(NEEDED)") {
                    "NEEDED"
                } else {
                    continue;
                };
                entries.push((tag.to_owned(), line[open + 1..close].to_owned()));
            }
        }
    }
    Ok(entries)
}

#[test]
fn shared_library_has_the_short_soname() -> Checked {
    let library = shared_library()?;
    let entries = dynamic_entries(&library)?;
    let soname: Vec<&str> = entries
        .iter()
        .filter(|(tag, _)| tag == "SONAME")
        .map(|(_, value)| value.as_str())
        .collect();
    assert_eq!(soname, [SHORT_NAME], "SONAME of {}", library.display());
    Ok(())
}

#[test]
fn program_linked_by_full_path_needs_only_the_short_name() -> Checked {
    let library = shared_library()?;
    let folder = library.parent().ok_or("no target folder")?;
    let program = folder.join("capi-soname-smoke");
    let include = Path::new(env!("CARGO_MANIFEST_DIR")).join("include");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/smoke.c");
    let status = Command::new("cc")
        .args(["-std=c99", "-I"])
        .arg(&include)
        .arg(&source)
        .arg(&library)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&program)
        .status()?;
    assert!(status.success(), "linking with the full path failed");
    let needed: Vec<String> = dynamic_entries(&program)?
        .into_iter()
        .filter(|(tag, _)| tag == "NEEDED")
        .map(|(_, value)| value)
        .filter(|value| value.contains("ricemath_materials_optical"))
        .collect();
    assert_eq!(needed, [SHORT_NAME], "NEEDED entries of the program");
    Ok(())
}
