"""Check .github/workflows/npm.yml (standard library only).

The npm publish runs only for a tag npm-v<version>, from the environment npm.
A manual run (workflow_dispatch) must not publish.

Rules checked:
  tag-pattern  the tags trigger is exactly npm-v*
  dispatch     a step that runs npm publish without --dry-run sits in a job whose if:
               allows only a tag npm-v* (so it cannot run on workflow_dispatch)
  environment  a publish job has environment: npm
  publish      the file has at least one real publish (no vacuous pass)
  tag-version  the file compares the tag with the version in wasm/js/package.json
  pin          every uses: line pins the action by a 40-character commit sha

Usage: check_npm_workflow.py FILE
       check_npm_workflow.py --self-test
"""

import re
import sys
from pathlib import Path

TAG_PATTERN = "npm-v*"
PUBLISH_RE = re.compile(r"\bnpm\s+publish\b")
NAME_RE = re.compile(r"^\s*(?:-\s*)?name:")
USES_RE = re.compile(r"^\s*(?:-\s*)?uses:\s*(\S+)")
SHA_PIN_RE = re.compile(r"@[0-9a-f]{40}(?![0-9a-zA-Z])")
TAG_IF_RE = re.compile(r"github\.ref_type == 'tag'")
NPM_TAG_IF_RE = re.compile(r"startsWith\(github\.ref_name, 'npm-v'\)")
JOB_RE = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
JOB_IF_RE = re.compile(r"^    if:\s*(.*)$")
ENVIRONMENT_RE = re.compile(r"^    environment:\s*npm\s*$")
TAGS_RE = re.compile(r"^\s*tags:\s*\[")

Finding = tuple[int, str, str]


def is_comment(line: str) -> bool:
    """Return True when the line is a YAML comment."""
    return line.lstrip().startswith("#")


def job_blocks(lines: list[str]) -> dict[str, tuple[int, int]]:
    """Return {job name: (first line index, end index)} for the jobs: map."""
    blocks: dict[str, tuple[int, int]] = {}
    in_jobs = False
    name: str | None = None
    start = 0
    for index, line in enumerate(lines):
        if line.startswith("jobs:"):
            in_jobs = True
            continue
        if in_jobs and line and not line.startswith(" ") and not is_comment(line):
            if name is not None:
                blocks[name] = (start, index)
            name = None
            in_jobs = False
            continue
        if in_jobs:
            match = JOB_RE.match(line)
            if match:
                if name is not None:
                    blocks[name] = (start, index)
                name, start = match.group(1), index
    if name is not None:
        blocks[name] = (start, len(lines))
    return blocks


def job_of(blocks: dict[str, tuple[int, int]], index: int) -> str | None:
    """Return the name of the job that contains the line index, or None."""
    for name, (start, end) in blocks.items():
        if start <= index < end:
            return name
    return None


def tag_values(line: str) -> list[str]:
    """Return the items of a YAML flow list such as tags: ["npm-v*"]."""
    bracket = re.search(r"\[(.*)\]", line)
    items = bracket.group(1) if bracket else ""
    return [item.strip().strip("\"'") for item in items.split(",") if item.strip()]


def tag_findings(lines: list[str]) -> list[Finding]:
    """Check that every tags trigger is exactly npm-v*."""
    findings: list[Finding] = []
    tag_lines = [
        i for i, line in enumerate(lines) if not is_comment(line) and TAGS_RE.match(line)
    ]
    for i in tag_lines:
        values = tag_values(lines[i])
        if values != [TAG_PATTERN]:
            findings.append(
                (i + 1, "tag-pattern", f"tag trigger must be exactly npm-v* (found {values})")
            )
    if not tag_lines:
        findings.append((1, "tag-pattern", "no tags trigger; it must be npm-v*"))
    return findings


def is_publish_line(line: str) -> bool:
    """Return True for a line that runs npm publish without --dry-run."""
    if is_comment(line) or NAME_RE.match(line) or not PUBLISH_RE.search(line):
        return False
    return "--dry-run" not in line


def job_settings(lines: list[str], start: int, end: int) -> tuple[str, bool]:
    """Return the if: text and whether environment: npm is set, for lines[start:end]."""
    job_if = ""
    environment_ok = False
    for line in lines[start:end]:
        match = JOB_IF_RE.match(line)
        if match:
            job_if = match.group(1)
        if ENVIRONMENT_RE.match(line):
            environment_ok = True
    return job_if, environment_ok


def publish_line_findings(
    lines: list[str], blocks: dict[str, tuple[int, int]], index: int
) -> list[Finding]:
    """Check the job that holds one npm publish line without --dry-run."""
    job = job_of(blocks, index)
    start, end = blocks.get(job or "", (0, 0))
    job_if, environment_ok = job_settings(lines, start, end)
    findings: list[Finding] = []
    if not (TAG_IF_RE.search(job_if) and NPM_TAG_IF_RE.search(job_if)):
        findings.append(
            (
                index + 1,
                "dispatch",
                (
                    "npm publish without --dry-run can run on workflow_dispatch "
                    f"(job {job} has no if: limited to npm-v* tags)"
                ),
            )
        )
    if not environment_ok:
        findings.append((index + 1, "environment", f"publish job {job} has no environment: npm"))
    return findings


def publish_findings(lines: list[str], blocks: dict[str, tuple[int, int]]) -> list[Finding]:
    """Check every npm publish line that has no --dry-run."""
    findings: list[Finding] = []
    publish_seen = False
    for i, line in enumerate(lines):
        if not is_publish_line(line):
            continue
        publish_seen = True
        findings.extend(publish_line_findings(lines, blocks, i))
    if not publish_seen:
        findings.append((1, "publish", "no npm publish without --dry-run found"))
    return findings


def version_findings(lines: list[str]) -> list[Finding]:
    """Check that the file compares the tag with wasm/js/package.json and exits 1."""
    code = [line for line in lines if not is_comment(line)]
    package_ok = any("package.json" in line and "version" in line for line in code)
    tag_ref_ok = any("github.ref_name" in line for line in code)
    exit_ok = any(line.strip() == "exit 1" for line in code)
    if package_ok and tag_ref_ok and exit_ok:
        return []
    return [(1, "tag-version", "no tag/version check against wasm/js/package.json with exit 1")]


def pin_findings(lines: list[str]) -> list[Finding]:
    """Check that every uses: line pins the action by a 40-character commit sha."""
    findings: list[Finding] = []
    for i, line in enumerate(lines):
        if is_comment(line):
            continue
        match = USES_RE.match(line)
        if match and not SHA_PIN_RE.search(match.group(1)):
            findings.append(
                (
                    i + 1,
                    "pin",
                    f"action is not pinned by a 40-character commit sha: {match.group(1)}",
                )
            )
    return findings


def check_text(text: str) -> list[Finding]:
    """Return a list of (line number, rule, message); empty when the file passes."""
    lines = text.splitlines()
    blocks = job_blocks(lines)
    findings: list[Finding] = []
    findings.extend(tag_findings(lines))
    findings.extend(publish_findings(lines, blocks))
    findings.extend(version_findings(lines))
    findings.extend(pin_findings(lines))
    return findings


GOOD = """\
name: npm
on:
  push:
    tags: ["npm-v*"]
  workflow_dispatch:
permissions:
  contents: read

jobs:
  build-and-test:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check the tag against the package version
        if: github.ref_type == 'tag'
        env:
          TAG: ${{ github.ref_name }}
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          expected="npm-v${version}"
          if [ "$TAG" != "$expected" ]; then
            echo "::error::tag $TAG does not match $expected"
            exit 1
          fi
      - name: Dry run of the npm publish
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public

  publish-npm:
    needs: build-and-test
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: npm publish with provenance
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""


def self_test() -> int:
    """Run the built-in cases: one good file and one case per failure rule."""
    cases = [
        ("good file passes", GOOD, None),
        (
            "publish can run on workflow_dispatch",
            GOOD.replace(
                (
                    "    needs: build-and-test\n"
                    "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n"
                ),
                "    needs: build-and-test\n",
            ),
            "dispatch",
        ),
        (
            "publish job without environment: npm",
            GOOD.replace("    environment: npm\n", ""),
            "environment",
        ),
        (
            "tag pattern is not npm-v*",
            GOOD.replace('tags: ["npm-v*"]', 'tags: ["v*"]'),
            "tag-pattern",
        ),
        (
            "tag/version check missing",
            GOOD.replace("require('./wasm/js/package.json').version", "'1.0.0'"),
            "tag-version",
        ),
        (
            "action not pinned by a sha",
            GOOD.replace(
                "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683",
                "actions/checkout@v4",
            ),
            "pin",
        ),
    ]
    failures = 0
    for label, text, expected in cases:
        rules = [rule for _, rule, _ in check_text(text)]
        ok = (not rules) if expected is None else (expected in rules)
        if not ok:
            failures += 1
            print(f"self-test FAIL: {label} (rules found: {rules})")
    if failures:
        return 1
    print(f"self-test OK: {len(cases)} cases")
    return 0


def main(argv: list[str]) -> int:
    """Check the file named by argv, or run the self-test."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = argv[0]
    text = Path(path).read_text(encoding="utf-8")
    findings = check_text(text)
    for line, rule, message in findings:
        print(f"{path}:{line}: [{rule}] {message}")
    if findings:
        return 1
    print(f"{path}: npm workflow OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
