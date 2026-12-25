//! Optional uncertainty header: layouts, coexistence, notes and shipping.

use core::error::Error;
use ricemath_materials_optical_capi::rm_materials_optical_note_text;
use std::ffi::CStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

type Checked<T = ()> = Result<T, Box<dyn Error>>;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(path: &str) -> Checked<String> {
    Ok(fs::read_to_string(root().join(path))?)
}

fn scratch(tag: &str) -> Checked<PathBuf> {
    let dir = std::env::temp_dir().join(format!("rm_uncertain_abi_{tag}_{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn compile(compiler: &str, std: &str, tag: &str, source: &str) -> Checked {
    if !tool_present(compiler, "--version") {
        return Ok(());
    }
    let dir = scratch(tag)?;
    let file = dir.join("t.c");
    fs::write(&file, source)?;
    let mut command = Command::new(compiler);
    if compiler == "c++" {
        command.args(["-x", "c++"]);
    }
    let out = command
        .args([
            std,
            "-Wall",
            "-Wextra",
            "-Werror",
            "-pedantic",
            "-fsyntax-only",
            "-I",
        ])
        .arg(root().join("capi/include"))
        .arg(&file)
        .output()?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned().into());
    }
    Ok(())
}

fn text(note: i32) -> Checked<String> {
    let pointer = rm_materials_optical_note_text(note);
    if pointer.is_null() {
        return Err("null note text".into());
    }
    // SAFETY: the function returns a static nul-terminated string.
    Ok(unsafe { CStr::from_ptr(pointer) }.to_str()?.to_owned())
}

const OTHER: &str = concat!(
    "#include <stdint.h>\n",
    "#ifndef RM_MEASURED_F64_DEFINED\n#define RM_MEASURED_F64_DEFINED\n",
    "typedef struct { double value; double std_dev; } RmMeasured;\n",
    "typedef struct { double value; double std_dev; int32_t note; } RmMeasuredOut;\n#endif\n",
    "#ifndef RM_MEASURED_F32_DEFINED\n#define RM_MEASURED_F32_DEFINED\n",
    "typedef struct { float value; float std_dev; } RmMeasured_f32;\n",
    "typedef struct { float value; float std_dev; int32_t note; } RmMeasuredOut_f32;\n#endif\n",
);

#[test]
fn plain_header_has_no_uncertainty_types() -> Checked {
    let plain = read("capi/include/ricemath_materialsoptical.h")?;
    assert!(!plain.contains("Measured") && !plain.contains("note_text"));
    let optional = read("capi/include/ricemath_materials_optical_uncertain.h")?;
    assert!(optional.contains("#include \"ricemath_materialsoptical.h\""));
    compile(
        "cc",
        "-std=c99",
        "plain",
        "#include \"ricemath_materialsoptical.h\"\nint main(void){return 0;}\n",
    )
}

#[test]
fn shared_measured_types_coexist() -> Checked {
    let dir = scratch("other")?;
    fs::write(dir.join("other.h"), OTHER)?;
    let own = "ricemath_materials_optical_uncertain.h".to_owned();
    let other = format!("{}/other.h", dir.display());
    let body = "void f(RmMeasuredOut *o, RmMeasured m, RmMeasuredOut_f32 *p) { o->value = m.value; (void)p; }\n";
    for (compiler, std) in [("cc", "-std=c99"), ("c++", "-std=c++11")] {
        for order in [[&own, &other], [&other, &own]] {
            let src = format!(
                "#include \"{}\"\n#include \"{}\"\n{body}",
                order[0], order[1]
            );
            compile(compiler, std, "both", &src)?;
        }
    }
    Ok(())
}

#[test]
fn frozen_layouts() -> Checked {
    let conds = [
        "sizeof(RmMeasured) == 16",
        "offsetof(RmMeasured, value) == 0",
        "offsetof(RmMeasured, std_dev) == 8",
        "sizeof(RmMeasuredOut) == 24",
        "offsetof(RmMeasuredOut, value) == 0",
        "offsetof(RmMeasuredOut, std_dev) == 8",
        "offsetof(RmMeasuredOut, note) == 16",
        "sizeof(RmMeasured_f32) == 8",
        "offsetof(RmMeasured_f32, std_dev) == 4",
        "sizeof(RmMeasuredOut_f32) == 12",
        "offsetof(RmMeasuredOut_f32, std_dev) == 4",
        "offsetof(RmMeasuredOut_f32, note) == 8",
        "sizeof(((RmMeasuredOut *)0)->note) == 4",
    ];
    let mut src =
        String::from("#include <stddef.h>\n#include \"ricemath_materials_optical_uncertain.h\"\n");
    src.extend(
        conds
            .iter()
            .enumerate()
            .map(|(n, cond)| format!("typedef char rm_check_{n}[({cond}) ? 1 : -1];\n")),
    );
    compile("cc", "-std=c99", "layout", &src)
}

#[test]
fn notes_and_errors() -> Checked {
    assert!(text(0)?.contains("no warning"));
    assert!(text(1 + 256)?.starts_with("near_limit"));
    assert!(text(1 + 256 * 5)?.starts_with("near_limit"));
    assert!(text(2 + 256 * 2)?.starts_with("unavailable"));
    assert_eq!(text(-1)?, "unknown note");
    assert_eq!(text(3 + 256)?, "unknown note");
    assert_eq!(text(1)?, "unknown note");
    let plain = read("capi/include/ricemath_materialsoptical.h")?;
    for line in [
        "#define RM_MATERIALSOPTICAL_OK 0",
        "#define RM_MATERIALSOPTICAL_INVALID_INPUT 1",
        "#define RM_MATERIALSOPTICAL_NO_VALUE 2",
        "#define RM_MATERIALSOPTICAL_NULL_POINTER 3",
        "#define RM_MATERIALSOPTICAL_PANIC 4",
        "#define RM_MATERIALSOPTICAL_UNKNOWN_ERROR 5",
    ] {
        assert!(plain.contains(line), "{line}");
    }
    Ok(())
}

#[test]
fn optional_header_ships_and_is_checked() -> Checked {
    let workflow = read(".github/workflows/c-release.yml")?;
    assert!(workflow.contains("LIB_HEADER_UNCERTAIN: ricemath_materials_optical_uncertain.h"));
    assert!(workflow.contains("cp capi/include/\"$LIB_HEADER_UNCERTAIN\""));
    assert!(workflow.contains("grep -q \"include/$LIB_HEADER_UNCERTAIN\" listing.txt"));
    let gate = read("tools/gate.sh")?;
    assert!(
        gate.contains("ricemath_materials_optical_uncertain.h | sort > target/capi/declared.txt")
    );
    let optional = read("capi/include/ricemath_materials_optical_uncertain.h")?;
    assert!(optional.contains("const char *rm_materials_optical_note_text(int32_t note);"));
    Ok(())
}
