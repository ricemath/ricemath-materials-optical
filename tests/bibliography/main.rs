//! Tests of `tools/bibliography.py` on a small sample repository: each failure of `--check` is
//! proved with one change to a good sample. Each test builds its own sample in a temporary folder.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

const SOURCE: &str = "/// Alpha.\npub fn alpha() {}\n\npub struct Foo;\n\nimpl Foo {\n    /// Make.\n    pub fn make() {}\n}\n";
const WORKS: &str = "[smith2000]\nkind = \"paper\"\nauthors = [\"Smith, A.\"]\ntitle = \"A title\"\nyear = 2000\nchecked = \"no\"\n";
const FUNCS: &str = "[\"alpha\"]\nkind = \"definition\"\nmethod = \"docs/methods/a.md#alpha\"\n\n[\"Foo::*\"]\nkind = \"definition\"\nmethod = \"docs/methods/a.md#foo\"\n";
const METHODS: &str = "# Methods\n\n## alpha\n\nText.\n\n## Foo\n\nText.\n";
const README: &str = "# Sample\n\n- 13 built-in material records. Text.\n";

fn put(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn run(dir: &Path, flag: &str) -> (bool, String) {
    let tool = Path::new(ROOT).join("tools/bibliography.py");
    let out = Command::new("python3")
        .arg("-I")
        .arg(tool)
        .args([flag, "--root"])
        .arg(dir)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// Build a good sample, with the derived files written, in a folder of this test.
fn sample(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("bib_{}_{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    put(&dir, "src/a.rs", SOURCE);
    put(&dir, "docs/bibliography/works.toml", WORKS);
    put(&dir, "docs/bibliography/functions.toml", FUNCS);
    put(&dir, "docs/bibliography/first-gaps.txt", "");
    put(&dir, "docs/missing-citations.txt", "");
    put(&dir, "docs/methods/a.md", METHODS);
    put(&dir, "README.md", README);
    let (ok, text) = run(&dir, "--write");
    assert!(ok, "write failed: {text}");
    dir
}

/// Change the sample, then require that the check fails with `needle` in its output.
fn fails_with(name: &str, change: impl Fn(&Path), needle: &str) {
    let dir = sample(name);
    change(&dir);
    let (ok, text) = run(&dir, "--check");
    let _ = fs::remove_dir_all(&dir);
    assert!(!ok, "the check passed: {text}");
    assert!(text.contains(needle), "missing {needle:?} in: {text}");
}

// Given a good sample, when the check runs, then it passes.
#[test]
fn good_sample_passes() {
    let dir = sample("good");
    let (ok, text) = run(&dir, "--check");
    let _ = fs::remove_dir_all(&dir);
    assert!(ok, "{text}");
}

// Given a new public function with no entry, when the check runs, then it fails and names it.
#[test]
fn new_function_without_entry_fails() {
    let more = format!("{SOURCE}\n/// Beta.\npub fn beta() {{}}\n");
    fails_with(
        "noentry",
        |d| put(d, "src/a.rs", &more),
        "beta: public function has no entry",
    );
}

// Given a function with only a ref of read none, when it is not in the gap list, then it fails.
#[test]
fn unread_ref_outside_gap_list_fails() {
    let funcs = format!(
        "{FUNCS}\n[\"beta\"]\nkind = \"published\"\nmethod = \"docs/methods/a.md#alpha\"\nrefs = [{{ work = \"smith2000\", locator = \"missing\", read = \"none\", role = \"formula\" }}]\n"
    );
    let more = format!("{SOURCE}\n/// Beta.\npub fn beta() {{}}\n");
    fails_with(
        "unread",
        |d| {
            put(d, "src/a.rs", &more);
            put(d, "docs/bibliography/functions.toml", &funcs);
        },
        "beta: is not complete",
    );
}

// Given a gap name that is not in first-gaps.txt, when the check runs, then it fails.
#[test]
fn gap_name_not_in_first_gaps_fails() {
    let more = format!("{SOURCE}\n/// Beta.\npub fn beta() {{}}\n");
    fails_with(
        "newgap",
        |d| {
            put(d, "src/a.rs", &more);
            put(d, "docs/missing-citations.txt", "beta\tno source\n");
        },
        "beta: not in docs/bibliography/first-gaps.txt",
    );
}

// Given a complete function in the gap list, when the check runs, then it fails.
#[test]
fn complete_function_in_gap_list_fails() {
    fails_with(
        "complete",
        |d| {
            put(d, "docs/missing-citations.txt", "alpha\tno source\n");
            put(d, "docs/bibliography/first-gaps.txt", "alpha\n");
        },
        "alpha: is complete",
    );
}

// Given an entry for a name that is not in src/, when the check runs, then it fails.
#[test]
fn entry_for_missing_function_fails() {
    let funcs = format!(
        "{FUNCS}\n[\"gone\"]\nkind = \"definition\"\nmethod = \"docs/methods/a.md#alpha\"\n"
    );
    fails_with(
        "gone",
        |d| put(d, "docs/bibliography/functions.toml", &funcs),
        "gone: not a public function",
    );
}

fn read_ref(extra: &str) -> String {
    format!(
        "{FUNCS}\n[\"beta\"]\nkind = \"published\"\nmethod = \"docs/methods/a.md#alpha\"\nrefs = [{{ work = {extra} }}]\n"
    )
}

fn with_beta(d: &Path, funcs: &str) {
    put(
        d,
        "src/a.rs",
        &format!("{SOURCE}\n/// Beta.\npub fn beta() {{}}\n"),
    );
    put(d, "docs/bibliography/functions.toml", funcs);
    put(d, "docs/missing-citations.txt", "beta\twip\n");
    put(d, "docs/bibliography/first-gaps.txt", "beta\n");
}

// Given a ref that names no work, when the check runs, then it fails.
#[test]
fn ref_without_work_fails() {
    let funcs = read_ref("\"nobody\", locator = \"p. 1\", read = \"direct\", role = \"formula\"");
    fails_with(
        "nowork",
        |d| with_beta(d, &funcs),
        "ref names no work: `nobody`",
    );
}

// Given a via ref with no via key, when the check runs, then it fails.
#[test]
fn via_without_key_fails() {
    let funcs = read_ref("\"smith2000\", locator = \"p. 1\", read = \"via\", role = \"formula\"");
    fails_with("novia", |d| with_beta(d, &funcs), "has read = via");
}

// Given a direct ref with no locator, when the check runs, then it fails.
#[test]
fn direct_ref_without_locator_fails() {
    let funcs =
        read_ref("\"smith2000\", locator = \"missing\", read = \"direct\", role = \"formula\"");
    fails_with(
        "noloc",
        |d| with_beta(d, &funcs),
        "is read but has no locator",
    );
}

// Given an entry whose method heading is missing, when the check runs, then it fails.
#[test]
fn missing_method_heading_fails() {
    fails_with(
        "nohead",
        |d| put(d, "docs/methods/a.md", "# Methods\n\n## Foo\n"),
        "alpha: method heading missing",
    );
}

// Given a derived page that differs from `--write`, when the check runs, then it fails.
#[test]
fn stale_derived_file_fails() {
    fails_with(
        "stale",
        |d| put(d, "docs/pages/functions.md", "### alpha\n\nText.\n"),
        "functions.md: differs from `--write`",
    );
}

// Given an old works.bib and bibliography.md, when the check runs, then it passes and writes them.
#[test]
fn check_writes_the_files_that_git_does_not_hold() {
    let dir = sample("made");
    put(&dir, "docs/bibliography/works.bib", "old\n");
    fs::remove_file(dir.join("docs/pages/bibliography.md")).unwrap();
    let (ok, text) = run(&dir, "--check");
    let bib = fs::read_to_string(dir.join("docs/bibliography/works.bib")).unwrap();
    let page = dir.join("docs/pages/bibliography.md").is_file();
    let _ = fs::remove_dir_all(&dir);
    assert!(ok, "{text}");
    assert!(bib.contains("@article{smith2000") && page);
}

// Given a spec citation that reads more than the register, when the check runs, then it fails.
#[test]
fn spec_read_above_register_fails() {
    let spec = "citations:\n  - source: \"S\"\n    locator: \"p. 1\"\n    read: direct\n    work: smith2000\nvalidation:\n";
    fails_with(
        "spec",
        |d| put(d, "spec/a.yaml", spec),
        "says more than the register",
    );
}

// Given the supplied formula places and derivations, when the register is read,
// then each requested base function and its same-as forms are complete.
#[test]
fn dispersion_and_optical_citations_are_complete() {
    let script = r"
import sys
from pathlib import Path
sys.path.insert(0, str(Path.cwd() / 'tools'))
from bibliography import Register
import subprocess, tempfile
tmp = Path(tempfile.mkdtemp())
(tmp / 'docs/bibliography').mkdir(parents=True)
for link in ('src', 'spec', 'docs/methods', 'docs/bibliography/first-gaps.txt'):
    (tmp / link).symlink_to(Path.cwd() / link)
for joined in ('docs/bibliography/works.toml', 'docs/bibliography/functions.toml', 'docs/missing-citations.txt'):
    shown = subprocess.run(['python3', '-I', 'tools/parts.py', '--show', joined], capture_output=True, text=True, check=True)
    (tmp / joined).write_text(shown.stdout, encoding='utf-8')
reg = Register(tmp)
names = '''sellmeier sellmeier2 sellmeier_derivatives polynomial polynomial_derivatives
formula4 formula4_derivatives cauchy cauchy_derivatives conrady conrady_derivatives
gas gas_derivatives herzberger herzberger_derivatives retro retro_derivatives
exotic exotic_derivatives evaluate frequency_thz wavelength_from_frequency_um
photon_energy_ev wavelength_um dispersion_parameter group_velocity_dispersion
drude lorentz drude_lorentz kk_eps1'''.split()
for name in names:
    assert reg.complete(name), name
    table = reg.funcs[name]
    if table['kind'] == 'derived':
        path, anchor = table['method'].split('#')
        section = (Path.cwd() / path).read_text().split('## ' + anchor + '\n', 1)[1].split('\n## ', 1)[0]
        assert 'Derivation:' in section, name
    else:
        assert any(r['read'] == 'via' and r['via'] == 'riidocs' and 'page 1' in r['locator'] for r in table['refs']), name
for name, entry in reg.funcs.items():
    if entry.get('of') in names:
        assert reg.complete(name), name
assert not (set(names) & reg.gaps.keys())
";
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(ROOT)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

// Given generated forms, when citations are checked, then the plain function supplies them.
#[test]
fn generated_forms_use_plain_citations() {
    let dir = sample("generated_forms");
    put(
        &dir,
        "src/generated/a.rs",
        "pub fn alpha_f32() {}\npub fn alpha_ratio() {}\n",
    );
    let (ok, text) = run(&dir, "--check");
    let _ = fs::remove_dir_all(&dir);
    assert!(ok, "{text}");
}

// Given a handwritten form, when its citation is missing, then checking still fails.
#[test]
fn handwritten_forms_still_need_citations() {
    fails_with(
        "handwritten_form",
        |d| {
            put(
                d,
                "src/a.rs",
                &format!("{SOURCE}\npub fn alpha_ratio() {{}}\n"),
            );
        },
        "alpha_ratio: public function has no entry",
    );
}
