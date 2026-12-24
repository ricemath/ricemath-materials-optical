"""Write the MEX gateway table and the MATLAB wrappers from the C header.

Usage: python3 -I tools/matlab/gen_mex.py [--check | --list | --list-skipped]
No option: write matlab/generated/. --check regenerates in memory and fails with a diff.
A slice is a real vector (pointer and length). A caller buffer is sized by the gateway.
A helper with no detail argument is not a wrapper.
"""

import difflib
import re
import sys
from pathlib import Path
from typing import Any

Entry = dict[str, Any]
ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "matlab/generated"
WRAP = OUT / "+ricemath/+materialsoptical"
PREFIX = "rm_materialsoptical_"
CPLX = "RmMaterialsopticalComplex"
DETAIL = "RmMaterialsopticalErrorDetail *detail"
UNITS = {"_um": "um", "_ev": "eV", "_thz": "THz", "_per_cm": "1/cm"}
ROW = re.compile(r"^const (?:double|float) \(\*(\w+)\)\[(\d+)\]$")
FLAT = re.compile(r"^const (?:double|float) \*(\w+)$")
REAL = re.compile(r"^(?:double|float) (\w+)$")
CMPX = re.compile(rf"^{CPLX}(?:_f32)? (\w+)$")
TEXT = re.compile(r"^const uint8_t \*(\w+)$")
BYTE = re.compile(r"^uint8_t (\w+)$")
INDEX = re.compile(r"^size_t (\w+)$")
MAT = re.compile(r"^const RmMaterialsopticalMaterial \*(\w+)$")
DECL = re.compile(rf"^int32_t ({PREFIX}\w+)\((.*)\);$")
HELPERS = """
static void *rm_copy(const void *v, size_t n, size_t width, int single)
{
    const size_t size = single != 0 ? sizeof(float) : sizeof(double);
    if (width == 0U || n > (SIZE_MAX / size - 1U) / width) { return NULL; }
    void *buf = calloc(n * width + 1U, size);
    if (buf == NULL || n == 0U) { return buf; }
    if (single != 0) {
        const double *src = (const double *)v;
        for (size_t i = 0; i < n * width; i++) { ((float *)buf)[i] = (float)src[i]; }
    } else { (void)memcpy(buf, v, n * width * size); }
    return buf;
}
"""


def _output(params: list[str]) -> tuple[list[str], int, int, int] | str:
    """Drop the result parameters and return form, nout and complex flag."""
    last = params[-1] if params else ""
    if last == "size_t *written":
        return params[:-3], 1, 3, 0
    if last.startswith("RmMaterialsopticalFormulaEntry"):
        return params[:-1], 2, 1, 0
    if last.startswith("RmMaterialsopticalOptionalMaterial"):
        return params[:-1], 3, 1, 0
    if last.startswith(CPLX):
        return params[:-1], 0, 1, 1
    wide = re.match(r"^(?:double|float) \(\*out\)\[(\d+)\]$", last)
    if wide or re.match(r"^(?:double|float) \*out$", last):
        return params[:-1], 0, int(wide.group(1)) if wide else 1, 0
    return "record or buffer output"


def _one(text: str, nxt: str) -> tuple[str, str, int, bool] | None:
    """Classify one parameter. The bool is true when nxt is its length."""
    rules: tuple[tuple[str, re.Pattern[str], bool], ...] = (
        ("r", REAL, False),
        ("u", BYTE, False),
        ("z", INDEX, False),
        ("c", CMPX, False),
        ("m", MAT, False),
        ("t", TEXT, True),
        ("p", FLAT, True),
        ("a", ROW, True),
    )
    for original, rx, paired in rules:
        kind = original
        if match := rx.match(text):
            name = "epsilon" if match.group(1) == "eps" else match.group(1)
            takes = paired and bool(re.match(rf"^size_t {re.escape(name)}_len$", nxt))
            width = 0
            if kind == "a":
                kind = "s" if takes else "v"
                width = int(match.group(2))
            elif kind == "p" and takes:
                kind, width = "s", 1
            elif paired and not takes:
                return None
            return kind, name, width, takes
    return None


def _inputs(params: list[str]) -> tuple[list[str], str, int] | str:
    """MATLAB argument names, kind string and row width or fixed length."""
    ins, kinds, width, i = [], "", 0, 0
    while i < len(params):
        nxt = params[i + 1] if i + 1 < len(params) else ""
        got = _one(params[i], nxt)
        if got is None:
            return "slice, text, buffer or record argument"
        kind, name, wide, takes = got
        ins.append(name)
        kinds += kind
        width = wide or width
        i += 2 if takes else 1
    return ins, kinds, width


def classify(name: str, doc: str, params: list[str]) -> Entry | str:
    """Return an entry dict, or a reason text when the function is skipped."""
    if not params or params[-1] != DETAIL:
        return "helper"
    got = _output(params[:-1])
    if isinstance(got, str):
        return got
    params, form, nout, cplx = got
    bound = _inputs(params)
    if isinstance(bound, str):
        return bound
    ins, kinds, width = bound
    return {
        "name": name,
        "doc": doc,
        "ins": ins,
        "kinds": kinds,
        "veclen": width,
        "nout": nout,
        "cplx": bool(cplx),
        "form": form,
    }


def _voids(e: Entry) -> list[str]:
    """Cast unused adapter parameters away."""
    kinds, form = e["kinds"], e["form"]
    lines = []
    if not any(k in kinds for k in "rcuz"):
        lines.append("(void)s;")
    if not any(k in kinds for k in "vstm"):
        lines.append("(void)v;")
    if not any(k in kinds for k in "st"):
        lines.append("(void)n;")
    if form != 1:
        lines += ["(void)cap;", "(void)wrote;"]
    return lines


def _arguments(e: Entry, ct: str, sx: str, cast: str, lines: list[str]) -> list[str]:
    """Build C arguments and complex temporaries."""
    kinds, w = e["kinds"], e["veclen"]
    args, si, ci = [], 0, 0
    for kind in kinds:
        if kind == "c":
            lines.append(f"{CPLX + sx} z{ci} = {{{cast}s[{si}], {cast}s[{si + 1}]}};")
        piece = {
            "r": f"{cast}s[{si}]",
            "u": f"(uint8_t)s[{si}]",
            "z": f"(size_t)s[{si}]",
            "c": f"z{ci}",
            "v": f"(const {ct} (*)[{w}])cv",
            "m": "(const RmMaterialsopticalMaterial *)v",
            "t": "(const uint8_t *)v",
        }.get(kind)
        if kind == "s":
            piece = f"(const {ct} *)sv" if w == 1 else f"(const {ct} (*)[{w}])sv"
            args += [piece, "n"]
        elif kind == "t":
            args += [piece or "", "n"]
        else:
            args.append(piece or "")
        si += {"r": 1, "u": 1, "z": 1, "c": 2}.get(kind, 0)
        ci += kind == "c"
    return args


def _result(e: Entry, ct: str, sx: str, args: list[str], lines: list[str]) -> None:
    """Append result storage and output arguments."""
    if e["form"] == 1:
        args += [f"({ct} (*)[3])out", "cap", "wrote"]
    elif e["form"] == 2:
        args.append(f"(RmMaterialsopticalFormulaEntry{sx} *)out")
    elif e["form"] == 3:
        args.append("(RmMaterialsopticalOptionalMaterial *)out")
    elif e["cplx"]:
        lines.append(f"{CPLX + sx} r = {{0}};")
        args.append("&r")
    else:
        lines.append(f"{ct} r[{e['nout']}] = {{0}};")
        args.append("&r[0]" if e["nout"] == 1 else f"({ct} (*)[{e['nout']}])r")


def _call(e: Entry, *, single: bool) -> list[str]:
    """Lines that call one precision of one function."""
    ct = "float" if single else "double"
    sx = "_f32" if single else ""
    cast = f"({ct})" if single else ""
    kinds, w = e["kinds"], e["veclen"]
    lines: list[str] = []
    if "v" in kinds:
        lines += [
            f"{ct} cv[{w}] = {{0}};",
            f"for (size_t i = 0; i < {w}U; i++) {{ cv[i] = {cast}((const double *)v)[i]; }}",
        ]
    if "s" in kinds:
        lines += [
            f"void *sv = rm_copy(v, n, {w}U, {int(single)});",
            "if (sv == NULL) { return RM_MATERIALSOPTICAL_PANIC; }",
        ]
    args = _arguments(e, ct, sx, cast, lines)
    _result(e, ct, sx, args, lines)
    lines.append(f"const int32_t k = {PREFIX}{e['name']}{sx}({', '.join(args)}, d);")
    if "s" in kinds:
        lines.append("free(sv);")
    promote = "(double)" if single else ""
    if e["form"] == 0 and e["cplx"]:
        lines.append(f"((double *)out)[0] = {promote}r.re; ((double *)out)[1] = {promote}r.im;")
    elif e["form"] == 0:
        n = e["nout"]
        lines.append(f"for (size_t j = 0; j < {n}U; j++) {{ ((double *)out)[j] = {promote}r[j]; }}")
    lines.append("return k;")
    return lines


def _adapter(e: Entry) -> list[str]:
    """C text of one gateway adapter."""
    head = [
        f"static int32_t rm_call_{e['name']}(int f32, const double *s, const void *v, size_t n,",
        "    void *out, size_t cap, size_t *wrote, RmMaterialsopticalErrorDetail *d)",
        "{",
    ]
    body = ["    " + line for line in _voids(e)]
    if e["form"] == 0:
        body += [
            "    if (f32 != 0) {",
            *["        " + line for line in _call(e, single=True)],
            "    }",
            "    {",
            *["        " + line for line in _call(e, single=False)],
            "    }",
        ]
    else:
        body += ["    (void)f32;", *["    " + line for line in _call(e, single=False)]]
    return [*head, *body, "}"]


def table(bound: list[Entry]) -> str:
    """Text of the gateway table header."""
    out = [
        "/* Generated by python3 -I tools/matlab/gen_mex.py. Do not edit by hand. */",
        "#ifndef RICEMATH_MATERIALSOPTICAL_MEX_TABLE_H",
        "#define RICEMATH_MATERIALSOPTICAL_MEX_TABLE_H",
        '#include "ricemath_materialsoptical.h"', "#include <stdlib.h>", "#include <string.h>",
        "typedef int32_t (*RmAdapter)(int f32, const double *s, const void *v, size_t n,",
        "                             void *out, size_t cap, size_t *wrote,",
        "                             RmMaterialsopticalErrorDetail *d);",
        "typedef struct { const char *name; RmAdapter fn; const char *kinds; size_t veclen;",
        "                 size_t nout; int cplx; int form; } RmEntry;", HELPERS.strip(),
    ]
    for e in bound:
        out += _adapter(e)
    out.append("static const RmEntry rm_table[] = {")
    out += [f'    {{"{e["name"]}", rm_call_{e["name"]}, "{e["kinds"]}", {e["veclen"]}U, '
            f'{e["nout"]}U, {int(e["cplx"])}, {e["form"]}}},' for e in bound]
    out += ["};", "#define RM_TABLE_LEN (sizeof(rm_table) / sizeof(rm_table[0]))", "#endif", ""]
    return "\n".join(out)


UNC = re.compile(r"^int32_t rm_materials_optical_(\w+)_propagate\(")


def _uncertain_names() -> list[str]:
    """Names of the `_propagate` functions in the optional uncertainty header."""
    text = (ROOT / "capi/include/ricemath_materials_optical_uncertain.h").read_text()
    return [m.group(1) for line in text.splitlines() if (m := UNC.match(line))]


def _output_names(e: Entry) -> str:
    """Comma separated output names of an uncertain call."""
    if e["cplx"]:
        return "re,im"
    return {1: "value", 3: "n,dn,d2n"}[e["nout"]]


def uncertain_table(bound: list[Entry]) -> str:
    """Text of the uncertain adapters and table, included by the gateway."""
    by_name = {e["name"]: e for e in bound}
    out = [
        "/* Generated by python3 -I tools/matlab/gen_mex.py. Do not edit by hand. */",
        "#ifndef RICEMATH_MATERIALSOPTICAL_MEX_UNCERTAIN_H",
        "#define RICEMATH_MATERIALSOPTICAL_MEX_UNCERTAIN_H",
        '#include "ricemath_materials_optical_uncertain.h"',
        "typedef int32_t (*RmUncAdapter)(const RmMaterialsopticalMaterial *m, const double *v,",
        "                                const double *sd, double *ov, double *os, int32_t *on,",
        "                                double *og, RmMaterialsopticalErrorDetail *d);",
        "typedef struct { const char *name; RmUncAdapter fn; size_t nin; size_t nout; int mat;",
        "                 const char *ins; const char *outs; } RmUncEntry;",
    ]
    rows = []
    for name in _uncertain_names():
        e = by_name[name]
        mat = e["kinds"].startswith("m")
        rest = e["kinds"][int(mat) :]
        ins = e["ins"][int(mat) :]
        if rest == "c":
            # A complex plain argument is two measured reals in the uncertain call.
            rest, ins = "rr", [f"{ins[0]}_re", f"{ins[0]}_im"]
        if rest != "r" * len(rest):
            message = f"{name}: unsupported argument kinds for an uncertain call"
            raise SystemExit(message)
        out += [
            f"static int32_t rm_unc_{name}(const RmMaterialsopticalMaterial *m, const double *v,",
            "    const double *sd, double *ov, double *os, int32_t *on, double *og,",
            "    RmMaterialsopticalErrorDetail *d)",
            "{",
        ]
        if not mat:
            out.append("    (void)m;")
        lead = "m, " if mat else ""
        out += [
            (
                f"    return rm_materials_optical_{name}_propagate("
                f"{lead}v, sd, NULL, ov, os, on, og, d);"
            ),
            "}",
        ]
        outs = _output_names(e)
        rows.append(
            f'    {{"{name}", rm_unc_{name}, {len(rest)}U, {outs.count(",") + 1}U, {int(mat)}, '
            f'"{",".join(ins)}", "{outs}"}},'
        )
    out += ["static const RmUncEntry rm_unc_table[] = {", *rows, "};"]
    out += ["#define RM_UNC_LEN (sizeof(rm_unc_table) / sizeof(rm_unc_table[0]))", "#endif", ""]
    return "\n".join(out)


def _what(e: Entry, kind: str) -> str:
    """One-line description of a MATLAB argument."""
    if kind == "v":
        return f"real vector of {e['veclen']} coefficients"
    if kind == "s" and e["veclen"] > 1:
        return f"real vector of rows of {e['veclen']}; an empty vector is allowed"
    if kind == "s":
        return "real vector; an empty vector is allowed"
    return {
        "r": "real array, scalar or the common size",
        "c": "complex array",
        "u": "real formula number",
        "z": "real index",
        "t": "character vector",
        "m": "struct: name, formula, coefficients, range_um, references",
    }[kind]


def _shape(e: Entry) -> list[str]:
    """Output comment lines."""
    form = e["form"]
    if form == 1:
        text = "real column of the written rows"
    elif form == 2:
        text = "struct: formula, range_um, coefficients, count, references"
    elif form == 3:
        text = "material struct, or [] when the record is absent"
    elif e["cplx"]:
        text = "complex array"
    elif not e["ins"]:
        text = "character vector"
    else:
        text = "real array" + (f" with a last dimension of {e['nout']}" if e["nout"] > 1 else "")
    if form == 0:
        return [
            f"%   out - {text}, in the input shape; a single input gives",
            "%   a single result and calls the _f32 export.",
        ]
    return [f"%   out - {text}."]


def wrapper(e: Entry, notice: str) -> str:
    """Text of one wrapper function file."""
    ins, name = ", ".join(e["ins"]), e["name"]
    tail = e["form"] == 1 or e["kinds"] == "c"
    if tail:
        ins += ", varargin"
    call = f"ricemath_materialsoptical_call('{name}'{', ' * bool(ins)}{ins})"
    if tail:
        call = call.replace("varargin)", "varargin{:})")
    lines = [
        f"function [out, err] = {name}({ins})",
        f"% {name.upper()} {e['doc']}",
        "%",
        f"%   out = ricemath.materialsoptical.{name}({ins})",
        f"%   [out, err] = ricemath.materialsoptical.{name}({ins})",
        "%",
        "% Inputs:",
    ]
    lines += ["%   none"] * (not ins)
    for arg, kind in zip(e["ins"], e["kinds"], strict=True):
        unit = next((u for s, u in UNITS.items() if arg.endswith(s)), "see the summary above")
        lines.append(f"%   {arg} - {_what(e, kind)}; unit: {unit}")
    if e["form"] == 1:
        lines.append("%   varargin - optional row capacity; default is the UTF-8 byte count.")
    if e["kinds"] == "c":
        lines.append("%   varargin - measured call only: eps_re and eps_im as numbers or structs.")
    lines += [
        "%",
        "% Outputs:",
        *_shape(e),
        "%   err - [] on success; on a C status, out is [] and err holds status,",
        "%   kind_name, message and the set fields of the detail.",
        "%",
        "% Errors:",
        "%   One output throws ricemath:materialsoptical:<kind name>.",
        "%   The message uses the Rust display words. Two outputs do not throw.",
        "%",
        f"% {notice}",
        "if nargout > 1",
        f"    [out, err] = {call};",
        "else",
        f"    out = {call};",
        "end",
        "end",
        "",
    ]
    return "\n".join(lines)


def _read() -> tuple[list[Entry], list[tuple[str, str]]]:
    """Parse the C header into bound entries and skipped names."""
    bound, skipped, doc = [], [], ""
    for line in (ROOT / "capi/include/ricemath_materialsoptical.h").read_text().splitlines():
        doc = line[3:-3] if line.startswith("/* ") and line.endswith(" */") else doc
        match = DECL.match(line)
        if match and not match.group(1).endswith("_f32"):
            name = match.group(1)[len(PREFIX) :]
            e = classify(name, doc, [p.strip() for p in match.group(2).split(",")])
            if e == "helper":
                continue
            if isinstance(e, str):
                skipped.append((name, e))
            else:
                bound.append(e)
    return bound, skipped


def main(argv: list[str]) -> int:
    """Entry point: list, check or write the generated files."""
    bound, skipped = _read()
    notice = next(x for x in (ROOT / "LICENSE-MIT").read_text().splitlines() if "Copyright" in x)
    version: Entry = {
        "name": "version",
        "doc": "Crate version of the C library.",
        "ins": [],
        "kinds": "",
        "veclen": 0,
        "nout": 1,
        "cplx": False,
        "form": 0,
    }
    files = {
        OUT / "ricemath_materialsoptical_mex_table.h": table(bound),
        OUT / "ricemath_materialsoptical_mex_uncertain.h": uncertain_table(bound),
        OUT / "miss_hit.cfg": "enable: false\n",
        WRAP / "version.m": wrapper(version, notice),
    }
    files.update({WRAP / f"{e['name']}.m": wrapper(e, notice) for e in bound})
    if "--list" in argv or "--list-skipped" in argv:
        print(
            "\n".join(e["name"] for e in bound)
            if "--list" in argv
            else "\n".join(f"{n}: {r}" for n, r in skipped)
        )
    elif "--check" in argv:
        old = {p: p.read_text() if p.is_file() else "" for p in files}
        old |= {p: p.read_text() for p in OUT.rglob("*") if p.is_file() and p not in files}
        for p in sorted(old):
            sys.stdout.writelines(
                difflib.unified_diff(
                    old[p].splitlines(keepends=True),
                    files.get(p, "").splitlines(keepends=True),
                    f"{p} (disk)",
                    f"{p} (generated)",
                )
            )
        return int(any(old[p] != files.get(p) for p in old))
    else:
        for path, text in files.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
