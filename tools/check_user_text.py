"""Gate check of the text that a user reads: python3 -I tools/check_user_text.py.

The check reads README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields (source, via, read, locator, note) of spec/*.yaml and the
doc comments (lines that start with //! or ///) of src/. It fails, with file and line, on:

  - `plan row` and `plan rows`;
  - a task name: MATOPT- and at least three more words in capitals with - between them;
  - `Row ` or `task ` before a word in capitals that starts with MATOPT-.

Code blocks of Markdown are not read. The COBOL folder, PROVENANCE.md, PLAN.md, docs/planning/,
docs/expansion/ and docs/sources/ are not read: their names are real COBOL names. The key
`row:` of a spec file is not read: no page shows it.

Work notes in docs/ that no page links to are listed in WORK_NOTES, each with a reason.
Usage: python3 -I tools/check_user_text.py [--self-test]
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent

# Work notes in docs/ that no page links to. Each entry: path relative to the repository, reason.
WORK_NOTES = {
    "docs/worker-notes/demand-df7f7c8f1e4a42fcb8ef42c624cd0e99.md":
        "worker notes of one run: a record of what the run did, not a page",
}

PATTERNS = [
    (re.compile(r"\bplan rows?\b", re.IGNORECASE), "`plan row` is internal work-list wording"),
    (re.compile(r"MATOPT-[A-Z0-9]+(?:-[A-Z0-9]+){2,}"), "task name of the work list"),
    (re.compile(r"\b(?:Row|row|Task|task) `?MATOPT-[A-Z0-9-]+"), "task name of the work list after Row or task"),
]

CITATION = re.compile(r"^\s*-?\s*(source|via|read|locator|note):\s*(.*)$")


def markdown_lines(text):
    """Yield (line_number, line) outside fenced code blocks."""
    fenced = False
    for number, line in enumerate(text.splitlines(), start=1):
        if line.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if not fenced:
            yield number, line


def check_lines(name, lines):
    """Return a list of 'name:line: message' for each bad line."""
    found = []
    for number, line in lines:
        for pattern, message in PATTERNS:
            if pattern.search(line):
                found.append(f"{name}:{number}: {message}: {line.strip()}")
    return found


def collect(root):
    """Return (name, [(line, text)]) for each file that the check reads."""
    files = []
    for name in ["README.md", "CHANGELOG.md"]:
        path = root / name
        if path.exists():
            files.append(path)
    files += sorted(root.glob("*/README.md"))
    files += sorted(root.glob("docs/*.md"))
    for folder in ["docs/pages", "docs/guide", "docs/validation"]:
        files += sorted((root / folder).rglob("*.md")) if (root / folder).is_dir() else []
    linked = set()
    for path in files:
        if path.is_file():
            rel = path.relative_to(root).as_posix()
            if rel in WORK_NOTES:
                continue
            linked.add(path)
    results = []
    for path in sorted(linked):
        text = path.read_text(encoding="utf-8")
        results.append((path.relative_to(root).as_posix(), list(markdown_lines(text))))
    for path in sorted((root / "spec").glob("*.yaml")):
        lines = []
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
            match = CITATION.match(line)
            if match:
                lines.append((number, match.group(2)))
        results.append((path.relative_to(root).as_posix(), lines))
    for path in sorted((root / "src").rglob("*.rs")):
        lines = []
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
            stripped = line.lstrip()
            if stripped.startswith("//!") or stripped.startswith("///"):
                lines.append((number, stripped))
        results.append((path.relative_to(root).as_posix(), lines))
    return results


def run(root):
    failures = []
    for name, lines in collect(root):
        failures += check_lines(name, lines)
    return failures


def self_test():
    cases = [
        ("a.md", [(1, "the plan row is done")], True),
        ("a.md", [(1, "see plan rows")], True),
        ("a.md", [(1, "MATOPT-KRAMERS-KRONIG-EPS1-FROM-TABLE")], True),
        ("a.md", [(1, "the task Row `MATOPT-SIMD-1`")], True),
        ("a.md", [(1, "Row MATOPT-SIMD-1-BATCH")], True),
        ("a.md", [(1, "COBOL name RM-ABC-DEF-OK is real")], False),
        ("a.md", [(1, "the MATOPT-SVERIF text")], False),
        ("a.md", [(1, "the plan is clear")], False),
    ]
    bad = []
    for name, lines, expect_fail in cases:
        got = bool(check_lines(name, lines))
        if got != expect_fail:
            bad.append(lines)
    if bad:
        print(f"self-test FAILED: {bad}")
        return 1
    print("self-test OK")
    return 0


def main(argv):
    if "--self-test" in argv:
        return self_test()
    failures = run(ROOT)
    for line in failures:
        print(line)
    if failures:
        print(f"check_user_text: {len(failures)} failure(s)")
        return 1
    print("check_user_text: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
