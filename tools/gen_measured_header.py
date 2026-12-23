"""Write the measured (`_u`) declarations of the optional uncertainty header.

The declarations are read from `capi/src/measured.rs`, so header and exports agree.
Run from the repository root: `python3 -I tools/gen_measured_header.py`; check without writing
with `--check`. The edit is idempotent.
"""

import re
import sys
from pathlib import Path

BEGIN = "/* BEGIN measured declarations */\n"
END = "/* END measured declarations */\n"
INTRO = """/* Measured calls: plain parameter order, each real input a measured pair, one measured
 * output or a result struct of measured fields, error detail last (may be NULL). Required
 * pointers (out,
 * material) are checked first. A bad std_dev names the field std_dev; a nominal error is the plain
 * error. A failed call leaves *out unchanged. Complex results have fields re and im;
 * conrady_derivatives has n, dn and d2n. An output with note kind 2 has NaN value and std_dev; the
 * other fields are still valid. A call whose only output is unavailable reports an error. */
"""
OUT = {
    "one": "RmMeasuredOut",
    "two": "RmMeasuredComplexOut",
    "three": "RmMeasuredDerivativesOut",
}
DETAIL = "RmMaterialsopticalErrorDetail *detail"


def block(source: str) -> str:
    """Build the declaration block from the export macro calls."""
    lines = [INTRO]
    pattern = (
        r'measured_pair!\(\s*"([^"]*)",\s*(\w+),\s*(\w+),\s*\[([^\]]*)\],'
        r"\s*[\w:]+,\s*(\w+)\s*\)"
    )
    for doc, wide, narrow, params, shape in re.findall(pattern, source):
        names = [p.strip() for p in params.split(",")]
        for name, suffix in ((wide, ""), (narrow, "_f32")):
            args = ", ".join(f"RmMeasured{suffix} {n}" for n in names)
            lines.append(f"/* {doc} */\n")
            out = f"{OUT[shape]}{suffix} *out"
            lines.append(f"int32_t {name}({args}, {out}, {DETAIL});\n")
    note = "/* Measured `refractive_index(material, lambda_um)`; the material comes first. */\n"
    for suffix in ("", "_f32"):
        decl = (
            f"int32_t rm_materials_optical_refractive_index{suffix}_u("
            f"const RmMaterialsopticalMaterial *material, RmMeasured{suffix} lambda_um, "
            f"RmMeasuredOut{suffix} *out, {DETAIL});\n"
        )
        lines.append(note)
        lines.append(decl)
    return BEGIN + "".join(lines) + END


def main() -> int:
    """Rewrite or check the header block."""
    source = Path("capi/src/measured.rs").read_text(encoding="utf-8")
    path = Path("capi/include/ricemath_materials_optical_uncertain.h")
    text = path.read_text(encoding="utf-8")
    head, rest = text.split(BEGIN, 1)
    new = head + block(source) + rest.split(END, 1)[1]
    if "--check" in sys.argv:
        return 0 if new == text else 1
    path.write_text(new, encoding="utf-8")
    return 0


sys.exit(main())
