"""Check the user pages: docs/pages/functions.md and each page with the user-page line.

Standard library only. Run from anywhere: python3 -I tools/check_pages.py [--self-test]
"""
import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BASE = "https://github.com/ricemath/ricemath-materials-optical/blob/main/"
UC = BASE + "docs/pages/under-construction.md#"
_LANGS = [
    ("Rust", BASE + "README.md"), ("Go", BASE + "go/README.md"),
    ("Python", BASE + "python/README.md"),
    ("JavaScript and TypeScript", BASE + "wasm/js/README.md"),
    ("C", BASE + "docs/c-api.md"), ("R (under construction)", UC + "r"),
    ("Perl", BASE + "docs/perl.md"), ("Java (under construction)", UC + "java"),
    ("Ada (under construction)", UC + "ada"), ("Kotlin (under construction)", UC + "kotlin"),
    ("Fortran (under construction)", UC + "fortran"), ("MATLAB and Octave", BASE + "docs/matlab.md"),
    ("C# and .NET (under construction)", UC + "csharp"), ("Excel", BASE + "docs/excel.md"),
    ("PHP (under construction)", UC + "php"), ("Swift (under construction)", UC + "swift"),
    ("Visual Basic (under construction)", UC + "vb"),
]
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({u})" for n, u in _LANGS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](" + BASE + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + BASE + "LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
TECH = "## Technical notes"
MD = re.MULTILINE | re.DOTALL
PLAIN = r"\*\*In plain words:\*\*[ \t]*(.*?)(?:\n\s*\n|\Z)"


def norm(name):
    return name.replace("_", "").lower()


def crate_functions(root):
    text = Path(root, "src", "lib.rs").read_text(encoding="utf-8")
    names = []
    for block in re.findall(r"^pub use [a-z_]+::(?:\{([^}]*)\}|(\w+));", text, re.MULTILINE):
        for item in (block[0] or block[1]).split(","):
            item = item.strip()
            if re.fullmatch(r"[a-z][a-z0-9_]*", item):
                names.append(item)
    return names


def parse_functions(text):
    """Map each ### name to its In plain words paragraph ('' when missing)."""
    out = {}
    for m in re.finditer(r"^### (\S+)\n(.*?)(?=^#{1,3} |\Z)", text, MD):
        p = re.search(PLAIN, m.group(2), re.DOTALL)
        out[m.group(1)] = " ".join(p.group(1).split()) if p else ""
    return out


def check_functions(text, names, label="docs/pages/functions.md"):
    errors = []
    found = parse_functions(text)
    for name in names:
        if name not in found:
            errors.append(f"{label}: no ### header for {name}")
        elif not found[name]:
            errors.append(f"{label}: {name} has no In plain words paragraph")
    for need in (LANGUAGES, FOOTER):
        if need not in text:
            errors.append(f"{label}: Languages line or footer is missing")
    return errors


def is_special(label):
    return label.endswith(("functions.md", "under-construction.md"))


def check_frame(label, text):
    errors = []
    if LANGUAGES not in text:
        errors.append(f"{label}: the Languages line is missing")
    if FOOTER not in text:
        errors.append(f"{label}: the footer is missing")
    if not is_special(label) and "## Release notes" not in text:
        errors.append(f"{label}: ## Release notes is missing")
    body = text.split(TECH)[0]
    errors += [f"{label}: banned text {w!r} outside {TECH}" for w in BANNED if w in body]
    return errors


def documented(text, ref):
    docs = {}
    for m in re.finditer(r"^#{2,4} `?([A-Za-z_]\w*)`?[ \t]*\n(.*?)(?=^#{1,4} |\Z)", text, MD):
        p = re.search(PLAIN, m.group(2), re.DOTALL)
        if p:
            key = norm(m.group(1))
            if key not in ref and key.startswith("new") and key[3:] in ref:
                key = key[3:]
            docs[key] = (m.group(1), " ".join(p.group(1).split()))
    return docs


def check_page(label, text, funcs, names):
    if MARK not in text:
        return []
    errors = check_frame(label, text)
    if is_special(label):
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
            errors.append(f"{label}: function {name} is not documented and not in Not in this language")
    return errors


def run(root):
    text = Path(root, "docs", "pages", "functions.md").read_text(encoding="utf-8")
    names = crate_functions(root)
    errors = check_functions(text, names)
    funcs = parse_functions(text)
    pages = PAGES.copy()
    for d in ("docs", "docs/pages"):
        pages += sorted(p.relative_to(root).as_posix() for p in Path(root, d).glob("*.md"))
    for rel in pages:
        full = Path(root, rel)
        if full.is_file():
            errors += check_page(rel, full.read_text(encoding="utf-8"), funcs, names)
    return errors


def self_test():
    names = ["rafter_length", "slope"]
    good = ("# t\n\n" + LANGUAGES + "\n\n### rafter_length\n\n**In plain words:** Tells you the length.\n\n"
            "### slope\n\n**In plain words:** Tells you the slope.\n\n" + FOOTER + "\n")
    funcs = parse_functions(good)
    assert check_functions(good, names) == []
    assert any("no ### header" in e for e in check_functions(good.replace("### slope", "#### slope"), names))
    nowords = good.replace("**In plain words:** Tells you the slope.", "")
    assert any("no In plain words" in e for e in check_functions(nowords, names))
    page = ("# P\n\n" + LANGUAGES + "\n\n### RafterLength\n\n**In plain words:** Tells you the length.\n\n"
            "Not in this language: slope\n\n## Release notes\n\nNone.\n\n" + FOOTER + "\n")
    assert check_page("p.md", page, funcs, names) == []
    assert check_page("p.md", "# no mark\n", funcs, names) == []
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
    assert check_page("p.md", tech, funcs, names) == []
    assert check_page("p.md", page.replace("RafterLength", "NewRafterLength"), funcs, names) == []
    with tempfile.TemporaryDirectory() as tmp:
        Path(tmp, "src").mkdir(parents=True)
        Path(tmp, "src", "lib.rs").write_text(
            "pub use a::{b, C, d_e};\npub use f::g;\npub use h::Z;\n", encoding="utf-8")
        assert crate_functions(tmp) == ["b", "d_e", "g"]
    print("check_pages self-test: ok")


def main(argv):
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
