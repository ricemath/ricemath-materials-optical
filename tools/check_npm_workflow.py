#!/usr/bin/env python3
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


def is_comment(line):
    return line.lstrip().startswith("#")


def job_blocks(lines):
    """Return {job name: (first line index, end index)} for the jobs: map."""
    blocks = {}
    in_jobs = False
    name = None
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


def job_of(blocks, index):
    for name, (start, end) in blocks.items():
        if start <= index < end:
            return name
    return None


def check_text(text):
    """Return a list of (line number, rule, message); empty when the file passes."""
    lines = text.splitlines()
    findings = []
    blocks = job_blocks(lines)

    tag_lines = [i for i, line in enumerate(lines)
                 if not is_comment(line) and re.match(r"^\s*tags:\s*\[", line)]
    tag_ok = False
    for i in tag_lines:
        bracket = re.search(r"\[(.*)\]", lines[i])
        items = bracket.group(1) if bracket else ""
        values = [item.strip().strip("\"'") for item in items.split(",") if item.strip()]
        if values == [TAG_PATTERN]:
            tag_ok = True
        else:
            findings.append((i + 1, "tag-pattern",
                             "tag trigger must be exactly npm-v* (found %s)" % values))
    if not tag_ok and not tag_lines:
        findings.append((1, "tag-pattern", "no tags trigger; it must be npm-v*"))

    publish_seen = False
    for i, line in enumerate(lines):
        if is_comment(line) or NAME_RE.match(line) or not PUBLISH_RE.search(line):
            continue
        if "--dry-run" in line:
            continue
        publish_seen = True
        job = job_of(blocks, i)
        start, end = blocks.get(job, (0, 0))
        job_if = ""
        environment_ok = False
        for j in range(start, end):
            match = JOB_IF_RE.match(lines[j])
            if match:
                job_if = match.group(1)
            if ENVIRONMENT_RE.match(lines[j]):
                environment_ok = True
        if not (TAG_IF_RE.search(job_if) and NPM_TAG_IF_RE.search(job_if)):
            findings.append((i + 1, "dispatch",
                             "npm publish without --dry-run can run on workflow_dispatch "
                             "(job %s has no if: limited to npm-v* tags)" % job))
        if not environment_ok:
            findings.append((i + 1, "environment",
                             "publish job %s has no environment: npm" % job))
    if not publish_seen:
        findings.append((1, "publish", "no npm publish without --dry-run found"))

    code = [line for line in lines if not is_comment(line)]
    package_ok = any("package.json" in line and "version" in line for line in code)
    tag_ref_ok = any("github.ref_name" in line for line in code)
    exit_ok = any(line.strip() == "exit 1" for line in code)
    if not (package_ok and tag_ref_ok and exit_ok):
        findings.append((1, "tag-version",
                         "no tag/version check against wasm/js/package.json with exit 1"))

    for i, line in enumerate(lines):
        if is_comment(line):
            continue
        match = USES_RE.match(line)
        if match and not SHA_PIN_RE.search(match.group(1)):
            findings.append((i + 1, "pin",
                             "action is not pinned by a 40-character commit sha: %s"
                             % match.group(1)))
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


def self_test():
    cases = [
        ("good file passes", GOOD, None),
        ("publish can run on workflow_dispatch",
         GOOD.replace("    needs: build-and-test\n"
                      "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n",
                      "    needs: build-and-test\n"), "dispatch"),
        ("publish job without environment: npm",
         GOOD.replace("    environment: npm\n", ""), "environment"),
        ("tag pattern is not npm-v*",
         GOOD.replace('tags: ["npm-v*"]', 'tags: ["v*"]'), "tag-pattern"),
        ("tag/version check missing",
         GOOD.replace("require('./wasm/js/package.json').version", "'1.0.0'"), "tag-version"),
        ("action not pinned by a sha",
         GOOD.replace("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683",
                      "actions/checkout@v4"), "pin"),
    ]
    failures = 0
    for label, text, expected in cases:
        rules = [rule for _, rule, _ in check_text(text)]
        if expected is None:
            ok = not rules
        else:
            ok = expected in rules
        if not ok:
            failures += 1
            print("self-test FAIL: %s (rules found: %s)" % (label, rules))
    if failures:
        return 1
    print("self-test OK: %d cases" % len(cases))
    return 0


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = argv[0]
    with open(path, encoding="utf-8") as handle:
        text = handle.read()
    findings = check_text(text)
    for line, rule, message in findings:
        print("%s:%d: [%s] %s" % (path, line, rule, message))
    if findings:
        return 1
    print("%s: npm workflow OK" % path)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
