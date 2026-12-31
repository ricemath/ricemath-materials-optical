"""Check that every public function has Usage, Examples and See also rustdoc sections.

A function that returns a Result also needs an Errors section. Reads src/**/*.rs.
Prints file:line and the missing sections; exit 1 when any is missing.
Run: python3 -I tools/lint/check_fn_docs.py
"""

import pathlib
import re
import sys

FN_RE = re.compile(r"^\s*pub\s+(?:const\s+)?(?:unsafe\s+)?fn\s+(\w+)")
HEADING_RE = re.compile(r"^\s*///\s*#+\s*(.+?)\s*$")


def signature(lines: list[str], start: int) -> str:
    """Return the signature text from the fn line up to the body or the semicolon."""
    parts = []
    for line in lines[start:]:
        parts.append(line)
        if "{" in line or line.rstrip().endswith(";"):
            break
    return " ".join(parts)


def doc_headings(lines: list[str], start: int) -> set[str]:
    """Return the set of headings in the /// block above line index start."""
    found = set()
    i = start - 1
    while i >= 0:
        text = lines[i].strip()
        if text.startswith("#["):
            i -= 1
            continue
        if text.startswith("///"):
            m = HEADING_RE.match(lines[i])
            if m:
                found.add(m.group(1))
            i -= 1
            continue
        break
    return found


def check_file(path: pathlib.Path) -> list[str]:
    """Return a list of problem strings for one file."""
    lines = path.read_text(encoding="utf-8").splitlines()
    problems = []
    for idx, line in enumerate(lines):
        m = FN_RE.match(line)
        if not m:
            continue
        needed = ["Usage", "Examples", "See also"]
        sig = signature(lines, idx)
        if "->" in sig and "Result" in sig.split("->", 1)[1]:
            needed.append("Errors")
        have = doc_headings(lines, idx)
        missing = [n for n in needed if n not in have]
        if missing:
            problems.append(f"{path}:{idx + 1}: pub fn {m.group(1)} lacks: " + ", ".join(missing))
    return problems


def main() -> int:
    """Scan src and report."""
    root = pathlib.Path(__file__).resolve().parents[2] / "src"
    problems = []
    for path in sorted(root.rglob("*.rs")):
        # Generated number forms inherit their plain function's documentation.
        if path.is_relative_to(root / "generated"):
            continue
        problems.extend(check_file(path.relative_to(root.parent)))
    for p in problems:
        print(p)
    if problems:
        print(f"check_fn_docs: {len(problems)} public function(s) with missing doc sections")
        return 1
    print("check_fn_docs: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
