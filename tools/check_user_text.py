"""Gate check of the text that a user reads: python3 -I tools/check_user_text.py.

The check reads README.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields (source, via, read, locator, note) of spec/*.yaml and the
doc comments (lines that start with //! or ///) of src/. It fails, with file and line, on:

  - `plan row` and `plan rows`;
  - a task name: MATOPT- and at least three more words in capitals with - between them;
  - `Row ` or `task ` before a word in capitals that starts with MATOPT-.

Code blocks of Markdown are not read. The COBOL folder, PROVENANCE.md, PLAN.md, docs/planning/,
docs/expansion/ and docs/sources/ are not read: their names are real COBOL names. The key
`row:` of a spec file is not read: no page shows it.

WORK_NOTES lists the work notes in docs/ that no page links to, each with a reason; the check
does not read them.
Usage: python3 -I tools/check_user_text.py [--self-test]
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent

WORK_NOTES: dict[str, str] = {
    "docs/worker-notes/demand-df7f7c8f1e4a42fcb8ef42c624cd0e99.md":
        "worker notes of one run: a record of what the run did, not a page",
}

PATTERNS: list[tuple[re.Pattern[str], str]] = [
    (re.compile(r"\bplan rows?\b", re.IGNORECASE), "`plan row` is internal work-list wording"),
    (re.compile(r"MATOPT-[A-Z0-9]+(?:-[A-Z0-9]+){2,}"), "task name of the work list"),
    (
        re.compile(r"\b(?:Row|row|Task|task) `?MATOPT-[A-Z0-9-]+"),
        "task name of the work list after Row or task",
    ),
    (
        re.compile(
            r"\bnot\s+(?:yet\s+)?(?:on|in|published\s+(?:to|on|in))\s+"
            r"(?:nuget|maven\s+central|npm|cpan|pypi|crates\.io|packagist)\b",
            re.IGNORECASE,
        ),
        "registry availability claim must use the install and source-build instructions",
    ),
]

CITATION = re.compile(r"^\s*-?\s*(?:source|via|read|locator|note):\s*(.*)$")
FOLDERS = ["docs/pages", "docs/guide", "docs/validation"]


def markdown_lines(text: str) -> list[tuple[int, str]]:
    """Return (line number, line) pairs that are outside fenced code blocks."""
    kept: list[tuple[int, str]] = []
    fenced = False
    for number, line in enumerate(text.splitlines(), start=1):
        if line.lstrip().startswith("```"):
            fenced = not fenced
        elif not fenced:
            kept.append((number, line))
    return kept


def check_lines(name: str, lines: list[tuple[int, str]]) -> list[str]:
    """Return one 'name:line: message' entry for each bad line."""
    found: list[str] = []
    for number, line in lines:
        if line.lstrip().startswith("|") and "not on PyPI yet" in line:
            continue
        for pattern, message in PATTERNS:
            if pattern.search(line):
                found.append(f"{name}:{number}: {message}: {line.strip()}")
    return found


def markdown_files(root: pathlib.Path) -> list[pathlib.Path]:
    """Return the Markdown files that a user reads, minus WORK_NOTES."""
    # Release notes describe historical states; they are not current install guidance.
    files = [root / "README.md"]
    files += sorted(root.glob("*/README.md"))
    files += sorted(root.glob("docs/*.md"))
    for folder in FOLDERS:
        if (root / folder).is_dir():
            files += sorted((root / folder).rglob("*.md"))
    result: list[pathlib.Path] = []
    for path in files:
        rel = path.relative_to(root).as_posix()
        if path.is_file() and rel not in WORK_NOTES and path not in result:
            result.append(path)
    return result


def citation_lines(path: pathlib.Path) -> list[tuple[int, str]]:
    """Return the citation field values of a spec file, with their line numbers."""
    lines: list[tuple[int, str]] = []
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
        match = CITATION.match(line)
        if match:
            lines.append((number, match.group(1)))
    return lines


def comment_lines(path: pathlib.Path) -> list[tuple[int, str]]:
    """Return the doc comment lines of a Rust file, with their line numbers."""
    lines: list[tuple[int, str]] = []
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
        stripped = line.lstrip()
        if stripped.startswith(("//!", "///")):
            lines.append((number, stripped))
    return lines


def run(root: pathlib.Path) -> list[str]:
    """Return every failure in the repository at root."""
    failures: list[str] = []
    for path in markdown_files(root):
        text = path.read_text(encoding="utf-8")
        failures += check_lines(path.relative_to(root).as_posix(), markdown_lines(text))
    for path in sorted((root / "spec").glob("*.yaml")):
        failures += check_lines(path.relative_to(root).as_posix(), citation_lines(path))
    for path in sorted((root / "src").rglob("*.rs")):
        failures += check_lines(path.relative_to(root).as_posix(), comment_lines(path))
    return failures


def self_test() -> int:
    """Check that the patterns fail on the bad examples and pass on a COBOL name."""
    cases: list[tuple[list[tuple[int, str]], bool]] = [
        ([(1, "the plan row is done")], True),
        ([(1, "see plan rows")], True),
        ([(1, "MATOPT-KRAMERS-KRONIG-EPS1-FROM-TABLE")], True),
        ([(1, "the task Row `MATOPT-SIMD-1`")], True),
        ([(1, "Row MATOPT-SIMD-1-BATCH")], True),
        ([(1, "The package is not on NuGet yet.")], True),
        ([(1, "| platform | package | not on PyPI yet |")], False),
        ([(1, "COBOL name RM-ABC-DEF-OK is real")], False),
        ([(1, "the MATOPT-SVERIF text")], False),
        ([(1, "the plan is clear")], False),
        ([(1, "Install RiceMath.MaterialsOptical with NuGet.")], False),
    ]
    bad: list[str] = [
        str(lines)
        for lines, expect_fail in cases
        if bool(check_lines("self-test", lines)) != expect_fail
    ]
    named = check_lines("csharp/README.md", [(1, "The package is not on NuGet yet.")])
    if not named or not named[0].startswith("csharp/README.md:1:"):
        bad.append("registry failure does not name the user page")
    root = pathlib.Path(__file__).resolve().parent.parent
    if root / "CHANGELOG.md" in markdown_files(root):
        bad.append("historical CHANGELOG.md must not be checked as current user guidance")
    if bad:
        print(f"self-test FAILED: {bad}")
        return 1
    print("self-test OK")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test with --self-test, else check the repository."""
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
