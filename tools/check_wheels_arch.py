"""Check that every matrix `arch` value of .github/workflows/wheels.yml is a value the maturin target accepts.

Usage: python3 -I tools/check_wheels_arch.py [PATH]      (PATH defaults to .github/workflows/wheels.yml)
       python3 -I tools/check_wheels_arch.py --self-test
"""

import re
import sys
from pathlib import Path

ALLOWED = {"x86_64", "aarch64", "x64"}
ARCH_LINE = re.compile(r"^\s*(?:-\s+)?arch:\s*(\S+)\s*$", re.MULTILINE)


def arch_values(text):
    return ARCH_LINE.findall(text)


def bad_arches(text):
    return [value for value in arch_values(text) if value not in ALLOWED]


def self_test():
    head = "matrix:\n  include:\n    - os: macos-15\n      arch: aarch64\n"
    base = head.replace("arch: aarch64", "arch: arm64")
    assert bad_arches(head) == [], "head must pass"
    assert bad_arches(base) == ["arm64"], "arm64 must fail"
    print("check_wheels_arch self-test passed")


def main(argv):
    if argv[1:] == ["--self-test"]:
        self_test()
        return 0
    path = Path(argv[1] if len(argv) > 1 else ".github/workflows/wheels.yml")
    text = path.read_text(encoding="utf-8")
    found = arch_values(text)
    if not found:
        sys.exit(f"check_wheels_arch: ERROR: {path} has no matrix arch values")
    bad = bad_arches(text)
    if bad:
        sys.exit(f"check_wheels_arch: ERROR: {path} has arch values {sorted(set(bad))}; use x86_64, aarch64 or x64")
    print(f"wheels arch values {sorted(set(found))} are allowed")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
