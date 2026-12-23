"""Insert the `_propagate` declarations into the optional uncertainty header.

The declarations are read from `capi/src/propagate.rs`, so header and exports agree.
Run from the repository root: `python3 tools/gen_propagate_header.py`. The edit is idempotent.
"""

import re
from pathlib import Path

ARGS = (
    "const double *value, const double *std_dev, const double *corr, double *out_value, "
    "double *out_std_dev, int32_t *out_note, double *out_grad, "
    "RmMaterialsopticalErrorDetail *detail"
)
BEGIN = "/* BEGIN propagate declarations */\n"
END = "/* END propagate declarations */\n"
INTRO = """/* Correlated propagation (lower-level interface), double precision only.
 * value[N] and std_dev[N] are the nominal inputs and their standard deviations in plain
 * argument order. corr is NULL (independent inputs) or a row-major N x N matrix (finite,
 * symmetric, positive semidefinite, unit diagonal). The outputs are out_value[K],
 * out_std_dev[K], out_note[K] and optional row-major out_grad[K * N] (NULL is accepted);
 * the error detail comes last and may be NULL. Outputs of a failed call are not changed.
 * An output with note 2 (unavailable) has NaN value, NaN std_dev and NaN gradient; the
 * other outputs of the call are still valid. Complex results have K = 2 (re, im);
 * conrady_derivatives has K = 3 (n, dn, d2n). A std_dev error names the field std_dev. */
"""


def main() -> None:
    """Rewrite the declaration block of the header."""
    source = Path("capi/src/propagate.rs").read_text(encoding="utf-8")
    lines = [INTRO]
    pattern = r'propagate_export!\(\s*"([^"]*)",\s*(\w+),'
    for match in re.finditer(pattern, source):
        doc, name = match.groups()
        lines.append(f"/* {doc} */\nint32_t {name}({ARGS});\n")
    lines.append(
        "/* Propagated uncertainty of refractive_index(material, lambda_um); "
        "the material comes first. */\n"
        "int32_t rm_materials_optical_refractive_index_propagate("
        f"const RmMaterialsopticalMaterial *material, {ARGS});\n"
    )
    block = BEGIN + "".join(lines) + END
    path = Path("capi/include/ricemath_materials_optical_uncertain.h")
    text = path.read_text(encoding="utf-8")
    if BEGIN in text:
        head, rest = text.split(BEGIN, 1)
        text = head + block + rest.split(END, 1)[1]
    else:
        anchor = "const char *rm_materials_optical_note_text(int32_t note);\n"
        text = text.replace(anchor, anchor + block)
    path.write_text(text, encoding="utf-8")


main()
