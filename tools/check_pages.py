"""Check functions.md and each user page (standard library). Run: check_pages.py [--self-test]."""
import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BASE = "https://github.com/ricemath/ricemath-materials-optical/blob/main/"
_LANGS = [
    ("Rust", BASE + "README.md"), ("Go", BASE + "go/README.md"),
    ("Python", BASE + "python/README.md"),
    ("JavaScript and TypeScript", BASE + "wasm/js/README.md"),
    ("C", BASE + "docs/c-api.md"), ("R", BASE + "r/README.md"),
    ("Perl", BASE + "docs/perl.md"), ("Java", BASE + "java/README.md"),
    ("Ada", BASE + "docs/ada.md"), ("Kotlin", BASE + "kotlin/README.md"),
    ("Fortran", BASE + "fortran/README.md"), ("COBOL", BASE + "cobol/README.md"),
    ("MATLAB and Octave", BASE + "docs/matlab.md"),
    ("C# and .NET", BASE + "csharp/README.md"), ("Excel", BASE + "docs/excel.md"),
    ("PHP", BASE + "php/README.md"), ("Swift", BASE + "swift/README.md"),
    ("Visual Basic", BASE + "vb/README.md"),
]
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({u})" for n, u in _LANGS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]("
    + BASE + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + BASE + "LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
PREP = "<!-- package: in preparation -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "r/README.md",
         "fortran/README.md", "cobol/README.md", "java/README.md", "csharp/README.md",
         "kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md"]
STRICT_PAGES = ["r/README.md", "fortran/README.md"]
TECH = "## Technical notes"
MD = re.MULTILINE | re.DOTALL
PLAIN = r"\*\*In plain words:\*\*[ \t]*(.*?)(?:\n\s*\n|\Z)"


def norm(name: str) -> str:
    """Fold a name for comparison."""
    return name.replace("_", "").lower()


def crate_functions(root: str | Path) -> list[str]:
    """List the public function names that src/lib.rs re-exports."""
    text = Path(root, "src", "lib.rs").read_text(encoding="utf-8")
    # Generated number forms inherit the plain function's user documentation.
    generated = {
        name for path in Path(root, "src", "generated").rglob("*.rs")
        for name in re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE)
        if name.endswith(("_f32", "_ratio"))
    }
    names = []
    for block in re.findall(r"^pub use [a-z_]+::(?:\{([^}]*)\}|(\w+));", text, re.MULTILINE):
        items = [i.strip() for i in (block[0] or block[1]).split(",")]
        names.extend(i for i in items if re.fullmatch(r"[a-z][a-z0-9_]*", i) and i not in generated)
    return names


def parse_functions(text: str) -> dict[str, str]:
    """Map each ### name to its In plain words paragraph ('' when missing)."""
    out = {}
    for m in re.finditer(r"^### (\S+)\n(.*?)(?=^#{1,3} |\Z)", text, MD):
        p = re.search(PLAIN, m.group(2), re.DOTALL)
        out[m.group(1)] = " ".join(p.group(1).split()) if p else ""
    return out


def check_functions(
    text: str, names: list[str], label: str = "docs/pages/functions.md",
) -> list[str]:
    """Check each function has a header and plain words."""
    errors = []
    found = parse_functions(text)
    for name in names:
        if name not in found:
            errors.append(f"{label}: no ### header for {name}")
        elif not found[name]:
            errors.append(f"{label}: {name} has no In plain words paragraph")
    gone = [n for n in (LANGUAGES, FOOTER) if n not in text]
    errors += [f"{label}: Languages line or footer is missing"] * len(gone)
    return errors


def is_special(label: str) -> bool:
    """Tell if the page is functions.md or under-construction.md."""
    return label.endswith(
        ("functions.md", "under-construction.md", "numbers-with-an-uncertainty.md"),
    )


def check_frame(label: str, text: str) -> list[str]:
    """Check the Languages line, footer, release notes and banned text."""
    errors = []
    if LANGUAGES not in text:
        errors.append(f"{label}: the Languages line is missing")
    if FOOTER not in text:
        errors.append(f"{label}: the footer is missing")
    if not is_special(label) and "## Release notes" not in text:
        errors.append(f"{label}: ## Release notes is missing")
    body = text.split(TECH, maxsplit=1)[0]
    errors += [f"{label}: banned text {w!r} outside {TECH}" for w in BANNED if w in body]
    return errors


def documented(text: str, ref: dict[str, str]) -> dict[str, tuple[str, str]]:
    """Map each documented function of a page to its plain words."""
    docs = {}
    for m in re.finditer(r"^#{2,4} `?([A-Za-z_]\w*)`?[ \t]*\n(.*?)(?=^#{1,4} |\Z)", text, MD):
        p = re.search(PLAIN, m.group(2), re.DOTALL)
        if p:
            key = norm(m.group(1))
            if key not in ref and key.startswith("new") and key[3:] in ref:
                key = key[3:]
            docs[key] = (m.group(1), " ".join(p.group(1).split()))
    return docs


def check_page(label: str, text: str, funcs: dict[str, str], names: list[str]) -> list[str]:
    """Check one page that has the user-page line."""
    if MARK not in text:
        return []
    errors = check_frame(label, text)
    if is_special(label) or PREP in text:
        return errors
    omitted = set()
    for m in re.finditer(r"^Not in this language:\s*(.*)$", text, re.MULTILINE):
        omitted |= {norm(x.strip(" `.")) for x in m.group(1).split(",")}
    ref = {norm(n): funcs[n] for n in names if funcs.get(n)}
    docs = documented(text, ref)
    for key, (shown, para) in docs.items():
        if key in ref and para != ref[key]:
            errors.append(f"{label}: plain words of {shown} differ from functions.md")
    for name in names:
        if norm(name) not in docs and norm(name) not in omitted:
            errors.append(f"{label}: function {name} is not documented")
    return errors


def page_functions(funcs: dict[str, str], names: list[str]) -> list[str]:
    """List the crate names, then each other ### name of functions.md that is one identifier."""
    extra = [n for n in funcs if re.fullmatch(r"[a-z][a-z0-9_]*", n) and n not in names]
    return names + extra


def run(root: str | Path) -> list[str]:
    """Check functions.md and all user pages under root."""
    text = Path(root, "docs", "pages", "functions.md").read_text(encoding="utf-8")
    names = crate_functions(root)
    errors = check_functions(text, names)
    funcs = parse_functions(text)
    pages = PAGES + [p.relative_to(root).as_posix()
                     for d in ("docs", "docs/pages", "docs/guide")
                     for p in sorted(Path(root, d).glob("*.md"))]
    for rel in pages:
        full = Path(root, rel)
        if full.is_file():
            wanted = page_functions(funcs, names) if rel in STRICT_PAGES else names
            errors += check_page(rel, full.read_text(encoding="utf-8"), funcs, wanted)
    return errors


def self_test() -> None:
    """Run the checks on small examples."""
    names = ["rafter_length", "slope"]
    plain = "**In plain words:** Tells you the length.\n\n"
    good = ("# t\n\n" + LANGUAGES + "\n\n### rafter_length\n\n" + plain +
            "### slope\n\n**In plain words:** Tells you the slope.\n\n" + FOOTER + "\n")
    funcs = parse_functions(good)
    assert not check_functions(good, names)
    nohead = check_functions(good.replace("### slope", "#### slope"), names)
    nowords = check_functions(good.replace("Tells you the slope.", ""), names)
    assert any("no ### header" in e for e in nohead)
    assert any("no In plain words" in e for e in nowords)
    page = ("# P\n\n" + LANGUAGES + "\n\n### RafterLength\n\n" + plain +
            "Not in this language: slope\n\n## Release notes\n\nNone.\n\n" + FOOTER + "\n")
    assert not check_page("p.md", page, funcs, names)
    cases = {
        "the Languages line is missing": page.replace(LANGUAGES, "x"),
        "the footer is missing": page.replace("Kevin J. Rice, who", "K, who"),
        "## Release notes is missing": page.replace("## Release notes", "## Other"),
        "banned text": page.replace("None.", "See PLAN.md"),
        "differ from functions.md": page.replace("the length", "the size"),
        "slope is not documented": page.replace("Not in this language: slope", ""),
    }
    for want, bad in cases.items():
        assert any(want in e for e in check_page("p.md", bad, funcs, names)), want
    tech = page.replace("\n" + FOOTER, "\n## Technical notes\n\nSee PLAN.md\n\n" + FOOTER)
    new = page.replace("RafterLength", "NewRafterLength")
    assert not check_page("p.md", tech, funcs, names) + check_page("p.md", new, funcs, names)
    bare = (page.replace("### RafterLength", PREP + "\n\n### RafterLength")
            .replace(plain, "").replace("Not in this language: slope", ""))
    assert not check_page("p.md", bare, funcs, names)
    assert any("not documented" in e for e in check_page("p.md", page.replace(
        "Not in this language: slope", ""), funcs, names))
    assert any("not documented" in e for e in check_page("p.md", page.replace(
        "Not in this language: slope", "").replace(PREP, ""), funcs, names))
    both = page_functions(funcs, ["rafter_length"])
    assert both == ["rafter_length", "slope"]
    strict = check_page("p.md", page.replace("Not in this language: slope", ""), funcs, both)
    assert any("function slope is not documented" in e for e in strict)
    assert not check_page("p.md", page, funcs, both)
    with tempfile.TemporaryDirectory() as tmp:
        Path(tmp, "src").mkdir(parents=True)
        Path(tmp, "src", "lib.rs").write_text(
            "pub use a::{b, C, d_e};\npub use f::g;\npub use h::Z;\n", encoding="utf-8")
        assert crate_functions(tmp) == ["b", "d_e", "g"]
    print("check_pages self-test: ok")


def main(argv: list[str]) -> int:
    """Run the check or the self-test."""
    if "--self-test" in argv:
        self_test()
        return 0
    errors = run(ROOT)
    for e in errors:
        print("check_pages: " + e, file=sys.stderr)
    if not errors:
        print("check_pages: ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
