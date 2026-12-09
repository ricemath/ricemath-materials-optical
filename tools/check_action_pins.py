"""Gate check of GitHub Actions pins (standard library only): python3 -I tools/check_action_pins.py.

Checks every workflow file under .github/workflows/ and fails when:
  - a file pins pypa/gh-action-pypi-publish to the commit that does not exist upstream
    (aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b); the message names the file and line;
  - a `uses: owner/repo@<ref>` line has a ref that is not 40 lowercase hex characters.
Local actions (./path) and docker:// references are not pinned by sha and are skipped.
The gate has no network, so nothing here calls GitHub.

--self-test runs three cases: the bad pin, a short sha, and a correct file.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
WORKFLOWS = ROOT / ".github" / "workflows"

BAD_PYPI_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"^\s*(?:-\s*)?uses:\s*([^\s#]+)")
SHA = re.compile(r"^[0-9a-f]{40}$")


def problems_in(name: str, text: str) -> list[str]:
    """Return one message per bad pin, naming the file and the line number."""
    found = []
    for number, line in enumerate(text.splitlines(), start=1):
        if BAD_PYPI_PIN in line:
            found.append(
                f"{name}:{number}: pins the nonexistent commit of {BAD_PYPI_PIN}"
            )
        match = USES.match(line)
        if not match:
            continue
        target = match.group(1)
        if target.startswith(("./", "docker://")) or "@" not in target:
            continue
        ref = target.rsplit("@", 1)[1]
        if not SHA.match(ref):
            found.append(
                f"{name}:{number}: action ref {ref!r} is not a 40-character lowercase hex sha"
            )
    return found


def self_test() -> int:
    """Run the three self-test cases: bad pin, short sha, correct file."""
    bad = "    steps:\n      - uses: " + BAD_PYPI_PIN + " # v1.14.3\n"
    short = (
        "    steps:\n"
        "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1ab # v4\n"
    )
    good = (
        "    steps:\n"
        "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n"
        "      - uses: pypa/gh-action-pypi-publish"
        "@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n"
    )
    failures = []
    if not problems_in("bad.yml", bad):
        failures.append("bad pin was not reported")
    if not problems_in("short.yml", short):
        failures.append("short sha was not reported")
    if problems_in("good.yml", good):
        failures.append("correct file was reported")
    if failures:
        for failure in failures:
            print(f"self-test FAILED: {failure}", file=sys.stderr)
        return 1
    print("check_action_pins self-test: 3 cases passed")
    return 0


def main() -> int:
    """Check every workflow file in .github/workflows and report problems."""
    if "--self-test" in sys.argv[1:]:
        return self_test()
    problems = []
    files = sorted(WORKFLOWS.glob("*.yml"))
    for path in files:
        problems += problems_in(
            path.relative_to(ROOT).as_posix(), path.read_text(encoding="utf-8")
        )
    if problems:
        for problem in problems:
            print(problem, file=sys.stderr)
        return 1
    print(f"action pins: {len(files)} workflow files checked")
    return 0


if __name__ == "__main__":
    sys.exit(main())
