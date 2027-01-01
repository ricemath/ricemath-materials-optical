"""Make the PHP declarations, the wrapper class and the function table (standard library only).

Run: python3 -I tools/gen_php.py [--check]. With --check, nothing is written.
"""
import re
import sys
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parent.parent
HEADERS = (
    ROOT / "capi" / "include" / "ricemath_materialsoptical.h",
    ROOT / "capi" / "include" / "ricemath_materials_optical_uncertain.h",
)
DECLARATIONS = ROOT / "php" / "src" / "declarations.h"
WRAPPER = ROOT / "php" / "src" / "MaterialsOptical.php"
README = ROOT / "php" / "README.md"
NOT_IN_THIS_PACKAGE = ROOT / "php" / "not-in-this-package.tsv"
FUNCTIONS_MD = ROOT / "docs" / "pages" / "functions.md"
LIB_RS = ROOT / "src" / "lib.rs"
BEGIN = "<!-- BEGIN generated: functions -->"
END = "<!-- END generated: functions -->"
PREFIXES = ("rm_materialsoptical_", "rm_materials_optical_")
OUTPUTS = {"conrady_derivatives": 3, "permittivity_from_nk": 2, "nk_from_permittivity": 2,
           "drude": 2, "tauc_lorentz": 2}
EXTRA_DOC = {
    "error_kind": ("code: the number that a failed call returned", "The kind, a number."),
    "error_kind_name": ("code: the number that a failed call returned", "The name of the kind."),
    "version": ("none", "The version text of the C library."),
    "note_text": ("note: the note of a measured result", "The text of the note."),
}
NOT_IN_C = "The C library has no export for this function. It is not in this package."


class Func(NamedTuple):
    """One function of a C header."""

    name: str
    ret: str
    params: list[tuple[str, str]]
    comment: str


class Piece(NamedTuple):
    """The PHP code for one input or output."""

    decl: str
    setup: list[str]
    args: list[str]
    ret: str = ""
    expr: str = ""


def camel(name: str) -> str:
    """Turn a snake_case name into lowerCamelCase."""
    head, *rest = name.split("_")
    return head + "".join(part[:1].upper() + part[1:] for part in rest)


def split_param(text: str) -> tuple[str, str]:
    """Split one C parameter into its type and its name."""
    pointer = re.fullmatch(r"(.*?)\(\*(\w+)\)(\[\d+\])", text)
    if pointer:
        return pointer.group(1) + "(*)" + pointer.group(3), pointer.group(2)
    plain = re.fullmatch(r"(.*?)(\w+)", text)
    if plain is None:
        message = f"cannot read the parameter: {text}"
        raise ValueError(message)
    return plain.group(1).strip(), plain.group(2)


LATER = "The forms of this language come with its own task."
LATER_NAME = re.compile(r"\w+_(ratio|i64)$")


def parse_header(text: str) -> list[Func]:
    """List the functions of one header with the comment line before each."""
    found = []
    comment = ""
    for line in text.splitlines():
        single = re.fullmatch(r"/\* (.*) \*/", line)
        if single:
            comment = single.group(1)
            continue
        m = re.fullmatch(r"(int32_t|const char \*) ?(\w+)\((.*)\);", line)
        if m and LATER_NAME.fullmatch(m.group(2)):
            continue
        if m:
            raw = [] if m.group(3) == "void" else m.group(3).split(", ")
            params = [split_param(p) for p in raw]
            found.append(Func(m.group(2), m.group(1).strip(), params, comment))
    return found


def all_functions() -> list[Func]:
    """List the functions of both headers, in header order."""
    result = []
    for header in HEADERS:
        result += parse_header(header.read_text(encoding="utf-8"))
    return result


def declarations_text() -> str:
    """Make the text of declarations.h: each typedef one time, then the functions."""
    seen: list[str] = []
    functions = []
    for header in HEADERS:
        for line in header.read_text(encoding="utf-8").splitlines():
            if line.startswith("typedef") and line not in seen:
                seen.append(line)
            elif re.match(r"(int32_t|const char \*) ?\w+\(", line) and not LATER_NAME.match(
                re.sub(r"^[^(]*?(\w+)\(.*$", r"\1", line)
            ):
                functions.append(line)
    head = "/* Made by tools/gen_php.py from the C headers. DO NOT EDIT. */\n"
    return head + "\n".join(seen) + "\n" + "\n".join(functions) + "\n"


def split_name(name: str) -> tuple[str, str]:
    """Return the base name and the form of a C function: plain, f32, measured or propagate."""
    base = name
    for prefix in PREFIXES:
        base = base.removeprefix(prefix)
    for suffix, form in (("_propagate", "propagate"), ("_u", "measured")):
        if base.endswith(suffix):
            return base.removesuffix(suffix), form
    return base, "plain"


def method_name(name: str) -> str:
    """Return the PHP method name of a C function."""
    base, form = split_name(name)
    tail = {"plain": "", "measured": "Measured", "propagate": "Propagate"}[form]
    text = camel(base)
    return text + tail


def var(name: str) -> str:
    """Return the PHP variable of a C parameter."""
    return "$" + camel(name)


def input_piece(params: list[tuple[str, str]], index: int, ftype: str) -> tuple[Piece, int]:
    """Make the PHP code of the input at index; also return how many parameters it used."""
    ctype, name = params[index]
    v = var(name)
    nxt = params[index + 1][1] if index + 1 < len(params) else ""
    has_len = nxt == name + "_len"
    row = re.fullmatch(r"const (double|float) \(\*\)\[(\d+)\]", ctype)
    if ctype in ("double", "float"):
        return Piece("float " + v, [], [v]), 1
    if ctype in ("uint8_t", "size_t", "int32_t"):
        return Piece("int " + v, [], [v]), 1
    if row and has_len:
        buffer = f"{v}C"
        setup = [f"{buffer} = Internal::rows($ffi, '{ftype}', {v}, {row.group(2)});"]
        cast = f"$ffi->cast('const {ftype} (*)[{row.group(2)}]', {buffer})"
        return Piece("array " + v, setup, [cast, f"count({v})"]), 2
    if row:
        buffer = f"{v}C"
        setup = [f"{buffer} = Internal::fixed($ffi, '{ftype}', {v}, {row.group(2)});"]
        cast = f"$ffi->cast('const {ftype} (*)[{row.group(2)}]', FFI::addr({buffer}))"
        return Piece("array " + v, setup, [cast]), 1
    return special_input(ctype, name, ftype, nxt)


def special_input(ctype: str, name: str, ftype: str, nxt: str) -> tuple[Piece, int]:
    """Make the PHP code of an input that is a slice, text or record."""
    v = var(name)
    buffer = f"{v}C"
    has_len = nxt == name + "_len"
    if re.fullmatch(r"const (double|float) \*", ctype) and has_len:
        setup = [f"{buffer} = Internal::values($ffi, '{ftype}', {v});"]
        return Piece("array " + v, setup, [buffer, f"count({v})"]), 2
    if ctype == "const uint8_t *" and has_len:
        setup = [f"{buffer} = Internal::bytes($ffi, {v});"]
        return Piece("string " + v, setup, [buffer, f"strlen({v})"]), 2
    kinds = {
        r"RmMaterialsopticalComplex(_f32)?": ("Complex", "complexIn"),
        r"RmMeasured(_f32)?": ("Measured", "measured"),
    }
    for pattern, (php, helper) in kinds.items():
        if re.fullmatch(pattern, ctype):
            setup = [f"{buffer} = Internal::{helper}($ffi, '{ctype}', {v});"]
            return Piece(f"{php} {v}", setup, [buffer]), 1
    if ctype == "const RmMaterialsopticalMaterial *":
        setup = [f"[{buffer}, {v}Keep] = Internal::materialIn($ffi, {v});"]
        return Piece("Material " + v, setup, [f"FFI::addr({buffer})"]), 1
    message = f"unknown input type: {ctype} {name}"
    raise ValueError(message)


def output_piece(ctype: str, ftype: str) -> Piece:
    """Make the PHP code of the output `out` of a call."""
    base = ctype.removesuffix(" *").strip()
    out = "$out"
    simple = {
        "double": ("float", "$out->cdata"),
        "float": ("float", "$out->cdata"),
        "RmMaterialsopticalComplex": ("Complex", "new Complex($out->re, $out->im)"),
        "RmMaterialsopticalComplex_f32": ("Complex", "new Complex($out->re, $out->im)"),
        "RmMaterialsopticalFormulaEntry": ("FormulaEntry", "Internal::formulaEntry($out)"),
        "RmMaterialsopticalFormulaEntry_f32": ("FormulaEntry", "Internal::formulaEntry($out)"),
        "RmMeasuredOut": ("MeasuredOut", "MeasuredOut::fromC($out)"),
        "RmMeasuredOut_f32": ("MeasuredOut", "MeasuredOut::fromC($out)"),
        "RmMeasuredComplexOut": ("MeasuredComplexOut", "MeasuredComplexOut::fromC($out)"),
        "RmMeasuredComplexOut_f32": ("MeasuredComplexOut", "MeasuredComplexOut::fromC($out)"),
        "RmMeasuredDerivativesOut": (
            "MeasuredDerivativesOut", "MeasuredDerivativesOut::fromC($out)"),
        "RmMeasuredDerivativesOut_f32": (
            "MeasuredDerivativesOut", "MeasuredDerivativesOut::fromC($out)"),
    }
    if base in simple:
        php, expr = simple[base]
        return Piece("", [f"{out} = $ffi->new('{base}');"], [f"FFI::addr({out})"], php, expr)
    if base == "RmMaterialsopticalOptionalMaterial":
        expr = f"{out}->present === 0 ? null : Internal::material({out}->value)"
        setup = [f"{out} = $ffi->new('{base}');"]
        return Piece("", setup, [f"FFI::addr({out})"], "?Material", expr)
    if re.fullmatch(r"(double|float) \(\*\)\[3\]", base):
        setup = [f"{out} = $ffi->new('{ftype}[3]');"]
        return Piece("", setup, [f"FFI::addr({out})"], "array", "[$out[0], $out[1], $out[2]]")
    message = f"unknown output type: {ctype}"
    raise ValueError(message)


def tabulated_piece(ftype: str) -> Piece:
    """Make the PHP code of the table outputs of parse_tabulated."""
    setup = [
        '$capacity = substr_count($text, "\\n") + 1;',
        f"$out = $ffi->new('{ftype}[' . $capacity . '][3]');",
        "$written = $ffi->new('size_t');",
    ]
    args = [f"$ffi->cast('{ftype} (*)[3]', $out)", "$capacity", "FFI::addr($written)"]
    expr = "Internal::tableRows($out, $written->cdata)"
    return Piece("", setup, args, "array", expr)


def render_propagate(func: Func) -> str:
    """Render a propagate method."""
    base, _ = split_name(func.name)
    count = OUTPUTS.get(base, 1)
    has_material = func.params[0][1] == "material"
    decl = "Material $material, " if has_material else ""
    decl += "array $values, array $stdDevs, ?array $corr = null, bool $gradient = false"
    options = f"['outputs' => {count}, 'gradient' => $gradient"
    options += ", 'material' => $material]" if has_material else "]"
    body = f"return Internal::propagate('{func.name}', $values, $stdDevs, $corr, {options});"
    return method_text(func, decl, [body], "Propagation")


def method_text(func: Func, decl: str, body: list[str], ret: str) -> str:
    """Render the text of one method with its comment."""
    lines = [
        "    /**",
        f"     * {func.comment or func.name} C function: {func.name}.",
        "     */",
        f"    public static function {method_name(func.name)}({decl}): {ret}",
        "    {",
    ]
    lines += ["        " + line for line in body]
    return "\n".join([*lines, "    }"]) + "\n"


def render_method(func: Func) -> str:
    """Render one wrapper method."""
    base, form = split_name(func.name)
    if form == "propagate":
        return render_propagate(func)
    ftype = "float" if base.endswith("_f32") else "double"
    inputs: list[Piece] = []
    index = 0
    names = [name for _, name in func.params]
    stop = len(func.params) - (1 if "detail" in names else 0)
    while index < stop and func.params[index][1] not in ("out", "written"):
        piece, used = input_piece(func.params, index, ftype)
        inputs.append(piece)
        index += used
    decl = ", ".join(p.decl for p in inputs)
    setup = [line for p in inputs for line in p.setup]
    args = [a for p in inputs for a in p.args]
    if "detail" not in names:
        ret = "int" if func.ret == "int32_t" else "string"
        call = f"return $ffi->{func.name}({', '.join(args)});"
        return method_text(func, decl, ["$ffi = Internal::ffi();", call], ret)
    if "written" in names:
        out = tabulated_piece(ftype)
    else:
        out = output_piece(func.params[index][0], ftype)
    call = ", ".join([*args, *out.args, "FFI::addr($detail)"])
    body = ["$ffi = Internal::ffi();", "$detail = Internal::detail($ffi);", *setup, *out.setup]
    body += [f"Internal::check($ffi->{func.name}({call}), $detail);", f"return {out.expr};"]
    return method_text(func, decl, body, out.ret)


def wrapper_text(functions: list[Func]) -> str:
    """Make the text of MaterialsOptical.php."""
    head = (
        "<?php\n\n// Made by tools/gen_php.py from the C headers. DO NOT EDIT.\n\n"
        "declare(strict_types=1);\n\nnamespace RiceMath\\MaterialsOptical;\n\nuse FFI;\n\n"
        "/** One static method for each function of the C library. */\n"
        "final class MaterialsOptical\n{\n"
    )
    return head + "\n".join(render_method(f) for f in functions) + "}\n"


def plain_words(text: str, name: str) -> dict[str, str]:
    """Read the part of one function of functions.md: plain words, inputs and result."""
    pattern = rf"^### {re.escape(name)}\n(.*?)(?=^#{{1,3}} |\Z)"
    m = re.search(pattern, text, re.MULTILINE | re.DOTALL)
    if m is None:
        return {}
    section = m.group(1)
    words = re.search(r"\*\*In plain words:\*\*[ \t]*(.*?)(?:\n\s*\n|\Z)", section, re.DOTALL)
    shape = r"\*\*Inputs:\*\*(?:\n\n(- .*?)|[ \t]+(.*?))(?: The C signature.*)?\n\n"
    inputs = re.search(shape, section, re.DOTALL)
    result = re.search(r"\*\*Result:\*\*[ \t]*(.*?)\n", section)
    return {
        "words": " ".join(words.group(1).split()) if words else "",
        "inputs": (inputs.group(1) or inputs.group(2)) if inputs else "",
        "result": result.group(1).replace("`out` is ", "") if result else "",
    }


def crate_names() -> list[str]:
    """List the function names that src/lib.rs re-exports."""
    text = LIB_RS.read_text(encoding="utf-8")
    # Generated number forms inherit the plain function's documentation.
    generated = {
        name
        for path in (ROOT / "src/generated").glob("*.rs")
        for name in re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE)
        if name.endswith(("_f32", "_ratio"))
    }
    names: list[str] = []
    for block in re.findall(r"^pub use [a-z_]+::(?:\{([^}]*)\}|(\w+));", text, re.MULTILINE):
        items = [i.strip() for i in (block[0] or block[1]).split(",")]
        names += [i for i in items if re.fullmatch(r"[a-z][a-z0-9_]*", i) and i not in generated]
    return names


def short_inputs(block: str) -> str:
    """Shorten the input bullets to the first sentence of each."""
    if not block.startswith("- "):
        return block.split(". ", maxsplit=1)[0].rstrip(".")
    cells = [line[2:].split(". ", maxsplit=1)[0].rstrip(".") for line in block.splitlines() if line]
    return "; ".join(cells) or "none"


def cell(text: str) -> str:
    """Make text safe for a table cell."""
    return text.replace("|", "/").replace("\n", " ")


def table_rows(functions: list[Func], md: str) -> list[str]:
    """Make one table line for each function; the forms share the line."""
    groups: dict[str, list[str]] = {}
    for func in functions:
        groups.setdefault(split_name(func.name)[0].removesuffix("_f32"), []).append(
            "`" + method_name(func.name) + "`")
    rows = []
    for base, methods in groups.items():
        doc = plain_words(md, base)
        extra = EXTRA_DOC.get(base, ("", ""))
        inputs = short_inputs(doc.get("inputs", "")) if doc else extra[0]
        result = doc.get("result") or extra[1] or "see the page of the function"
        rows.append(f"| `{camel(base)}` | {' '.join(methods)} | {cell(inputs)} | {cell(result)} |")
    missing = [n for n in crate_names() if n not in groups]
    rows += [f"| `{n}` | not in this package | see functions.md | {NOT_IN_C} |" for n in missing]
    rows += [
        f"| `{name}` | not in this package | see the C number forms | {LATER} |"
        for name in deferred_names()
    ]
    return rows


def section_text(md: str, functions: list[Func]) -> str:
    """Make the function table and the plain words of each function."""
    head = "| Function | Methods | Inputs and units | Result and unit |\n"
    head += "| --- | --- | --- | --- |\n"
    text = head + "\n".join(table_rows(functions, md)) + "\n"
    bases = {split_name(f.name)[0].removesuffix("_f32") for f in functions}
    omitted = [n for n in crate_names() if n not in bases]
    for name in crate_names():
        doc = plain_words(md, name)
        if name in bases and doc.get("words"):
            text += f"\n### {name}\n**In plain words:** {doc['words']}\n\n"
            text += f"PHP: `MaterialsOptical::{camel(name)}`; the `F32` form uses `float`.\n"
    if omitted:
        text += "\nNot in this language: " + ", ".join(omitted) + ".\n"
    return text


def readme_text(functions: list[Func]) -> str:
    """Return the page with the generated part between the two markers replaced."""
    page = README.read_text(encoding="utf-8")
    start = page.index(BEGIN) + len(BEGIN)
    stop = page.index(END)
    md = FUNCTIONS_MD.read_text(encoding="utf-8")
    return page[:start] + "\n" + section_text(md, functions) + page[stop:]


def not_in_package(functions: list[Func]) -> list[str]:
    """List the crate functions that have no C export."""
    bases = {split_name(f.name)[0].removesuffix("_f32") for f in functions}
    return [n for n in crate_names() if n not in bases]


def deferred_names() -> list[str]:
    """List the C number forms deferred to the PHP number-form task."""
    later = re.compile(r"(?m)^int32_t (\w+_(?:ratio|i64))\(")
    return [
        name
        for header in HEADERS
        for name in later.findall(header.read_text(encoding="utf-8"))
    ]


def outputs(functions: list[Func]) -> dict[Path, str]:
    """Return each generated file with its text."""
    result = {DECLARATIONS: declarations_text(), WRAPPER: wrapper_text(functions)}
    lines = [f"{name}\t{NOT_IN_C}\n" for name in not_in_package(functions)]
    lines.extend(f"{name}\t{LATER}\n" for name in deferred_names())
    result[NOT_IN_THIS_PACKAGE] = "".join(lines)
    if README.exists() and BEGIN in README.read_text(encoding="utf-8"):
        result[README] = readme_text(functions)
    return result


def main(argv: list[str]) -> int:
    """Write the generated files, or with --check compare them."""
    check = "--check" in argv
    stale = 0
    for path, text in outputs(all_functions()).items():
        if path.exists() and path.read_text(encoding="utf-8") == text:
            continue
        if check:
            sys.stderr.write(f"gen_php: {path.relative_to(ROOT)} is not current\n")
            stale += 1
        else:
            path.write_text(text, encoding="utf-8")
    return 1 if stale else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
