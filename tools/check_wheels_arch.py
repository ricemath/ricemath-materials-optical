"""Check the matrix arch values of the wheels workflow.

Every `arch` value must be one that maturin accepts as a target name.

Usage:
    python3 -I tools/check_wheels_arch.py [PATH]
    python3 -I tools/check_wheels_arch.py --self-test
"""

import re
import sys
from pathlib import Path

ALLOWED = frozenset({"x86_64", "aarch64", "x64"})
ARCH_LINE = re.compile(r"^\s*(?:-\s+)?arch:\s*(\S+)\s*$", re.MULTILINE)
DEFAULT_PATH = ".github/workflows/wheels.yml"


def _arch_values(text: str) -> list[str]:
    """Return every arch value of the workflow text, in order."""
    return ARCH_LINE.findall(text)


def _bad_arches(text: str) -> list[str]:
    """Return the arch values that are not allowed."""
    return [value for value in _arch_values(text) if value not in ALLOWED]


def _self_test() -> None:
    """Check that a head-style entry passes and an arm64 entry fails."""
    head = "matrix:\n  include:\n    - os: macos-15\n      arch: aarch64\n"
    base = head.replace("arch: aarch64", "arch: arm64")
    assert _bad_arches(head) == [], "head must pass"
    assert _bad_arches(base) == ["arm64"], "arm64 must fail"
    print("check_wheels_arch self-test passed")


def main(argv: list[str]) -> int:
    """Run the self-test or check the workflow file named by the argument."""
    if argv[1:] == ["--self-test"]:
        _self_test()
        return 0
    path = Path(argv[1] if len(argv) > 1 else DEFAULT_PATH)
    text = path.read_text(encoding="utf-8")
    found = _arch_values(text)
    if not found:
        sys.exit(f"check_wheels_arch: ERROR: {path} has no matrix arch values")
    bad = _bad_arches(text)
    if bad:
        sys.exit(
            f"check_wheels_arch: ERROR: {path} has arch values {sorted(set(bad))}; "
            "use x86_64, aarch64 or x64"
        )
    print(f"wheels arch values {sorted(set(found))} are allowed")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
