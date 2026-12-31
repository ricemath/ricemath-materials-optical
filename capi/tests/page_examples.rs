//! Given docs/c-api.md, when each example block is built and run, then its output is the text block
//! that follows it. A block marked `example` is the body of `main`; a block marked `program` is a
//! complete program. Every core function has an example.

use core::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

#[path = "../../tests/number_forms_support/mod.rs"]
mod number_forms_support;

type Checked<T = ()> = Result<T, Box<dyn Error>>;

const INCLUDES: &str = "#include \"ricemath_materialsoptical.h\"\n#include <stdint.h>\n#include <stdio.h>\n#include <string.h>\n";

struct Block {
    kind: String,
    name: String,
    code: String,
    expected: String,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// The lines of the first fenced block that starts with `fence` after `from`; the next index.
fn fenced(lines: &[&str], from: usize, fence: &str) -> Checked<(String, usize)> {
    let start = lines
        .iter()
        .enumerate()
        .skip(from)
        .find(|(_, l)| l.trim() == fence)
        .map(|(i, _)| i)
        .ok_or_else(|| format!("no {fence} block after line {from}"))?;
    let mut text = String::new();
    for (i, line) in lines.iter().enumerate().skip(start + 1) {
        if line.trim() == "```" {
            return Ok((text, i + 1));
        }
        text.push_str(line.strip_prefix("  ").unwrap_or(line));
        text.push('\n');
    }
    Err(format!("block of {fence} is not closed").into())
}

fn blocks(page: &str) -> Checked<Vec<Block>> {
    let lines: Vec<&str> = page.lines().collect();
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let marker = line.trim();
        let Some(rest) = marker
            .strip_prefix("<!-- ")
            .and_then(|m| m.strip_suffix(" -->"))
        else {
            continue;
        };
        let Some((kind, name)) = rest.split_once(": ") else {
            continue;
        };
        if kind != "example" && kind != "program" {
            continue;
        }
        let (code, next) = fenced(&lines, i + 1, "```c")?;
        let (expected, _) = fenced(&lines, next, "```text")?;
        out.push(Block {
            kind: kind.to_owned(),
            name: name.to_owned(),
            code,
            expected,
        });
    }
    Ok(out)
}

fn library() -> Checked<PathBuf> {
    let target =
        std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| root().join("target"), PathBuf::from);
    let lib = target
        .join("release")
        .join("libricemath_materials_optical_capi.a");
    if !lib.is_file() {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
        let status = Command::new(cargo)
            .args([
                "build",
                "--offline",
                "--locked",
                "--release",
                "-p",
                "ricemath-materials-optical-capi",
            ])
            .current_dir(root())
            .status()?;
        if !status.success() {
            return Err("cargo build of the C library failed".into());
        }
    }
    Ok(lib)
}

fn run_block(block: &Block, lib: &Path, dir: &Path) -> Checked<String> {
    let source = if block.kind == "program" {
        block.code.clone()
    } else {
        let mut body = String::new();
        for line in block.code.lines() {
            body.push_str("    ");
            body.push_str(line);
            body.push('\n');
        }
        format!("{INCLUDES}\nint main(void)\n{{\n{body}    return 0;\n}}\n")
    };
    let file = dir.join(format!("{}.c", block.name));
    let exe = dir.join(&block.name);
    fs::write(&file, source)?;
    let build = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("capi").join("include"))
        .arg(&file)
        .arg(lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()?;
    if !build.status.success() {
        return Err(format!("{}: {}", block.name, String::from_utf8_lossy(&build.stderr)).into());
    }
    let run = Command::new(&exe).env("LC_ALL", "C").output()?;
    Ok(String::from_utf8(run.stdout)?)
}

#[test]
fn every_page_example_prints_the_text_after_it() -> Checked {
    let page = fs::read_to_string(root().join("docs").join("c-api.md"))?;
    let all = blocks(&page)?;
    if !tool_present("cc", "--version") {
        return Ok(());
    }
    let lib = library()?;
    let dir = std::env::temp_dir().join(format!("rm_page_examples_{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    for block in &all {
        let printed = run_block(block, &lib, &dir)?;
        assert_eq!(printed, block.expected, "example {}", block.name);
    }
    fs::remove_dir_all(&dir)?;
    Ok(())
}

#[test]
fn every_core_function_has_a_section_with_an_example() -> Checked {
    let page = fs::read_to_string(root().join("docs").join("c-api.md"))?;
    let all = blocks(&page)?;
    let lib = fs::read_to_string(root().join("src").join("lib.rs"))?;
    let mut count = 0;
    for line in lib
        .split(';')
        .map(str::trim)
        .filter(|l| l.starts_with("pub use "))
    {
        let Some((_, items)) = line.split_once("::") else {
            continue;
        };
        for item in items.trim().trim_matches(['{', '}']).split(',') {
            let name = item.trim();
            let function = name.chars().next().is_some_and(char::is_lowercase)
                && name
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
            // Generated number forms inherit the plain function's documentation.
            if function
                && !number_forms_support::generated_in(&root().join("src/generated"), name)
            {
                count += 1;
                assert!(
                    page.contains(&format!("### `{name}`")),
                    "no section for {name}"
                );
                assert!(
                    all.iter().any(|b| b.kind == "example" && b.name == name),
                    "no example for {name}"
                );
            }
        }
    }
    assert!(count >= 30, "found only {count} core functions");
    Ok(())
}
