"""Check that cobol/copybooks/ricematherr.cpy holds the status and detail codes of the C header.

Standard library only. Run from the repository root: python3 -I cobol/tools/check_copybooks.py
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_materialsoptical.h"
COPYBOOK = ROOT / "cobol" / "copybooks" / "ricematherr.cpy"
NAMES = {
    "OK": "RM-OK",
    "INVALID_INPUT": "RM-INVALID-INPUT",
    "NO_VALUE": "RM-NO-VALUE",
    "NULL_POINTER": "RM-NULL-POINTER",
    "PANIC": "RM-PANIC",
    "UNKNOWN_ERROR": "RM-UNKNOWN-ERROR",
    "DETAIL_EXPECTED": "RM-DETAIL-EXPECTED",
    "DETAIL_INDEX": "RM-DETAIL-INDEX",
    "DETAIL_FOUND": "RM-DETAIL-FOUND",
    "DETAIL_EXPECTED_VALUE": "RM-DETAIL-EXPECTED-VAL",
    "DETAIL_FOUND_VALUE": "RM-DETAIL-FOUND-VAL",
}


def main() -> int:
    """Compare each code of the header with the copybook; return the exit status."""
    header = HEADER.read_text(encoding="utf-8")
    book = COPYBOOK.read_text(encoding="utf-8")
    codes = dict(re.findall(r"^#define RM_MATERIALSOPTICAL_(\w+) (\d+)$", header, re.MULTILINE))
    seen = dict(re.findall(r"^\s*78 (RM-[A-Z-]+)\s+VALUE (\d+)\.", book, re.MULTILINE))
    bad = []
    for c_name, cobol_name in NAMES.items():
        if c_name not in codes:
            bad.append(f"header has no {c_name}")
        elif seen.get(cobol_name) != codes[c_name]:
            bad.append(f"{cobol_name}: copybook {seen.get(cobol_name)}, header {codes[c_name]}")
    if bad:
        sys.stderr.write("\n".join(bad) + "\n")
        return 1
    sys.stdout.write(f"copybook codes match the header ({len(NAMES)} checked)\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
