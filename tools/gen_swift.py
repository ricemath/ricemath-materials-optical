"""Write the Swift wrappers and the function table from the C headers.

Run from the repository root: python3 -I tools/gen_swift.py
Check: python3 -I tools/gen_swift.py --check
"""
from __future__ import annotations

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PLAIN = ROOT / "capi" / "include" / "ricemath_materialsoptical.h"
UNCERTAIN = ROOT / "capi" / "include" / "ricemath_materials_optical_uncertain.h"
LIB = ROOT / "src" / "lib.rs"
FUNCS = ROOT / "docs" / "pages" / "functions.md"
SWIFT = ROOT / "swift" / "Sources" / "RiceMathMaterialsOptical"
README = ROOT / "swift" / "README.md"
START = "<!-- swift-functions: start -->"
END = "<!-- swift-functions: end -->"
FUNC_RE = re.compile(
    r"^(int32_t|const char \*)\s*(rm_[A-Za-z0-9_]+)\((.*)\);\s*$",
    re.MULTILINE,
)
CRATE_RE = re.compile(
    r"^pub use [a-z_]+::(?:\{([^}]*)\}|(\w+));",
    re.MULTILINE,
)
HEAD_RE = re.compile(r"^### (\S+)\n(.*?)(?=^#{1,3} |\Z)", re.MULTILINE | re.DOTALL)
PLAIN_RE = re.compile(
    r"\*\*In plain words:\*\*[ \t]*(.*?)(?:\n\s*\n|\Z)",
    re.DOTALL,
)
IDENT_RE = re.compile(r"[a-z][a-z0-9_]*")


@dataclass(frozen=True)
class Arg:
    """One C parameter."""

    kind: str
    name: str
    base: str
    width: int


@dataclass(frozen=True)
class Func:
    """One C function."""

    c_name: str
    ret: str
    args: tuple[Arg, ...]


@dataclass
class Body:
    """Pieces of one generated Swift function."""

    params: list[str] = field(default_factory=list)
    checks: list[str] = field(default_factory=list)
    setup: list[str] = field(default_factory=list)
    opens: list[str] = field(default_factory=list)
    pre_call: list[str] = field(default_factory=list)
    call_args: list[str] = field(default_factory=list)
    tail: list[str] = field(default_factory=list)
    ret: str = "Void"
    throws: bool = True


def camel(name: str) -> str:
    """Return the camelCase form of a snake_case name."""
    parts = name.split("_")
    head = parts[0]
    tail = "".join(part[:1].upper() + part[1:] for part in parts[1:])
    return head + tail


def stem_of(c_name: str) -> str:
    """Return the name without the rm_ prefix."""
    for prefix in ("rm_materialsoptical_", "rm_materials_optical_"):
        if c_name.startswith(prefix):
            return c_name[len(prefix):]
    return c_name


def split_form(stem: str) -> tuple[str, str]:
    """Return the base name and the form tag."""
    if stem.endswith("_f32_u"):
        return stem[:-6], "f32_u"
    if stem.endswith("_propagate"):
        return stem[:-10], "propagate"
    if stem.endswith("_f32"):
        return stem[:-4], "f32"
    if stem.endswith("_u"):
        return stem[:-2], "u"
    return stem, "plain"


def swift_type(base: str) -> str:
    """Return Double or Float for a C float base."""
    if base == "float":
        return "Float"
    return "Double"


def row_alias(width: int, form: str) -> str:
    """Return the tuple alias for a fixed row."""
    if form == "f32":
        return f"FRow{width}"
    return f"Row{width}"


def c_complex(form: str) -> str:
    """Return the C complex struct name."""
    if form == "f32":
        return "RmMaterialsopticalComplex_f32"
    return "RmMaterialsopticalComplex"


def c_formula(form: str) -> str:
    """Return the C formula struct name."""
    if form == "f32":
        return "RmMaterialsopticalFormulaEntry_f32"
    return "RmMaterialsopticalFormulaEntry"


def _match(pattern: str, text: str) -> re.Match[str] | None:
    """Match a whole argument declaration."""
    return re.fullmatch(pattern, text)


def _detail(text: str) -> Arg | None:
    """Classify an error-detail pointer."""
    found = _match(r"RmMaterialsopticalErrorDetail \*(\w+)", text)
    if found is None:
        return None
    return Arg("detail", found.group(1), "", 0)


def _measured_out(text: str) -> Arg | None:
    """Classify a measured scalar output."""
    found = _match(r"RmMeasuredOut(_f32)? \*(\w+)", text)
    if found is None:
        return None
    base = "float" if found.group(1) else "double"
    return Arg("measured_out", found.group(2), base, 0)


def _measured_complex(text: str) -> Arg | None:
    """Classify a measured complex output."""
    found = _match(r"RmMeasuredComplexOut(_f32)? \*(\w+)", text)
    if found is None:
        return None
    base = "float" if found.group(1) else "double"
    return Arg("measured_complex", found.group(2), base, 0)


def _measured_deriv(text: str) -> Arg | None:
    """Classify a measured derivative output."""
    found = _match(r"RmMeasuredDerivativesOut(_f32)? \*(\w+)", text)
    if found is None:
        return None
    base = "float" if found.group(1) else "double"
    return Arg("measured_deriv", found.group(2), base, 0)


def _measured(text: str) -> Arg | None:
    """Classify a measured input passed by value."""
    found = _match(r"RmMeasured(_f32)? (\w+)", text)
    if found is None:
        return None
    base = "float" if found.group(1) else "double"
    return Arg("measured", found.group(2), base, 0)


def _material(text: str) -> Arg | None:
    """Classify a borrowed material pointer."""
    found = _match(r"const RmMaterialsopticalMaterial \*(\w+)", text)
    if found is None:
        return None
    return Arg("material", found.group(1), "", 0)


def _optional_material(text: str) -> Arg | None:
    """Classify an optional-material output."""
    found = _match(r"RmMaterialsopticalOptionalMaterial \*(\w+)", text)
    if found is None:
        return None
    return Arg("optional_material", found.group(1), "", 0)


def _formula(text: str) -> Arg | None:
    """Classify a formula-entry output."""
    found = _match(r"RmMaterialsopticalFormulaEntry(_f32)? \*(\w+)", text)
    if found is None:
        return None
    base = "float" if found.group(1) else "double"
    return Arg("formula", found.group(2), base, 0)


def _complex(text: str) -> Arg | None:
    """Classify a complex input or output."""
    found = _match(r"RmMaterialsopticalComplex(_f32)? (\*?)(\w+)", text)
    if found is None:
        return None
    base = "float" if found.group(1) else "double"
    kind = "complex_out" if found.group(2) else "complex_in"
    return Arg(kind, found.group(3), base, 0)


def _rows(text: str) -> Arg | None:
    """Classify a pointer to a fixed-width row or rows."""
    found = _match(r"(const )?(double|float) \(\*(\w+)\)\[(\d+)\]", text)
    if found is None:
        return None
    kind = "rows_in" if found.group(1) else "rows_out"
    return Arg(kind, found.group(3), found.group(2), int(found.group(4)))


def _ptr(text: str) -> Arg | None:
    """Classify a float pointer."""
    found = _match(r"(const )?(double|float) \*(\w+)", text)
    if found is None:
        return None
    kind = "ptr_in" if found.group(1) else "ptr_out"
    return Arg(kind, found.group(3), found.group(2), 0)


def _bytes(text: str) -> Arg | None:
    """Classify a UTF-8 byte pointer."""
    found = _match(r"const uint8_t \*(\w+)", text)
    if found is None:
        return None
    return Arg("bytes", found.group(1), "", 0)


def _size_out(text: str) -> Arg | None:
    """Classify a size_t output pointer."""
    found = _match(r"size_t \*(\w+)", text)
    if found is None:
        return None
    return Arg("size_out", found.group(1), "", 0)


def _size(text: str) -> Arg | None:
    """Classify a size_t value."""
    found = _match(r"size_t (\w+)", text)
    if found is None:
        return None
    return Arg("size", found.group(1), "", 0)


def _byte(text: str) -> Arg | None:
    """Classify a uint8_t value."""
    found = _match(r"uint8_t (\w+)", text)
    if found is None:
        return None
    return Arg("byte", found.group(1), "", 0)


def _i32_out(text: str) -> Arg | None:
    """Classify an int32_t output pointer."""
    found = _match(r"int32_t \*(\w+)", text)
    if found is None:
        return None
    return Arg("i32_out", found.group(1), "", 0)


def _i32(text: str) -> Arg | None:
    """Classify an int32_t value."""
    found = _match(r"int32_t (\w+)", text)
    if found is None:
        return None
    return Arg("i32", found.group(1), "", 0)


def _scalar(text: str) -> Arg | None:
    """Classify a float or double value."""
    found = _match(r"(double|float) (\w+)", text)
    if found is None:
        return None
    return Arg("scalar", found.group(2), found.group(1), 0)


CLASSIFIERS = (
    _detail, _measured_out, _measured_complex, _measured_deriv, _measured,
    _material, _optional_material, _formula, _complex, _rows, _ptr, _bytes,
    _size_out, _size, _byte, _i32_out, _i32, _scalar,
)


def classify(text: str) -> Arg:
    """Classify one C argument declaration."""
    for classifier in CLASSIFIERS:
        found = classifier(text)
        if found is not None:
            return found
    message = "unknown argument: " + text
    raise ValueError(message)


def parse_header(path: Path) -> list[Func]:
    """Return the functions declared in one header."""
    text = path.read_text(encoding="utf-8")
    found: list[Func] = []
    for match in FUNC_RE.finditer(text):
        raw = match.group(3).strip()
        if raw in {"void", ""}:
            args: tuple[Arg, ...] = ()
        else:
            args = tuple(classify(part.strip()) for part in raw.split(","))
        found.append(Func(match.group(2), match.group(1), args))
    return found


def parse_headers() -> list[Func]:
    """Return every function of the two C headers, in header order."""
    return parse_header(PLAIN) + parse_header(UNCERTAIN)


def crate_names(text: str) -> list[str]:
    """Return the public function names re-exported by src/lib.rs."""
    names: list[str] = []
    for block in CRATE_RE.findall(text):
        items = [item.strip() for item in (block[0] or block[1]).split(",")]
        names.extend(item for item in items if IDENT_RE.fullmatch(item))
    return names


def plain_words(text: str) -> dict[str, str]:
    """Map each ### name to its plain-words paragraph."""
    out: dict[str, str] = {}
    for match in HEAD_RE.finditer(text):
        para = PLAIN_RE.search(match.group(2))
        if para is not None:
            out[match.group(1)] = " ".join(para.group(1).split())
    return out


def section_body(text: str, name: str) -> str:
    """Return the body of one ### section, or ''."""
    match = re.search(
        rf"^### {re.escape(name)}\n(.*?)(?=^#{{1,3}} |\Z)",
        text,
        re.MULTILINE | re.DOTALL,
    )
    if match is None:
        return ""
    return match.group(1)


def until_label(body: str, start: str, ends: tuple[str, ...]) -> str:
    """Return the text between one label and the next label."""
    start_at = body.find(start)
    if start_at < 0:
        return ""
    rest = body[start_at + len(start):]
    cut = len(rest)
    for label in ends:
        found = rest.find(label)
        if found >= 0:
            cut = min(cut, found)
    return " ".join(rest[:cut].split())


def batch_cells(name: str) -> tuple[str, str] | None:
    """Return inputs and the result for a Rust batch call."""
    cells = {
        "absorption_coefficient_batch": (
            (
                "`k` and `lambda`, two lists of the same length. "
                "`k` is the extinction coefficient. `lambda` is the wavelength."
            ),
            "the absorption per unit of length, one value for each pair",
        ),
        "photon_energy_ev_batch": (
            "a list of vacuum wavelengths in micrometres (um)",
            "the photon energy in eV, one value for each wavelength",
        ),
        "batch_kernel": (
            "none",
            "which code runs the batch functions: scalar, avx2 or neon",
        ),
    }
    return cells.get(name)


def table_cells(text: str, name: str) -> tuple[str, str]:
    """Return the inputs cell and the result cell for one function."""
    batch = batch_cells(name)
    if batch is not None:
        return batch
    body = section_body(text, name)
    if not body:
        return special_cells(name)
    inputs = until_label(body, "**Inputs:**", ("**Result:**", "**It fails"))
    result = until_label(
        body, "**Result:**",
        ("**It fails", "**Method:**", "**Example:**", "**More detail:**"),
    )
    if not inputs and not result:
        words = plain_words_one(body)
        return words, "see the description above"
    return inputs or "see the description", result or "see the description"


def plain_words_one(body: str) -> str:
    """Return the plain-words line of a section body."""
    para = PLAIN_RE.search(body)
    if para is None:
        return "see the description"
    return " ".join(para.group(1).split())


def special_cells(name: str) -> tuple[str, str]:
    """Return table cells for a C helper that has no functions.md section."""
    cells = {
        "error_kind": ("`code`, the C status number", "the kind in the low byte"),
        "error_kind_name": ("`code`, the C status number", "the name of the kind"),
        "version": ("none", "the library version text"),
        "note_text": ("`note`, the uncertainty note", "the note text"),
    }
    return cells.get(name, ("see the C header", "see the C header"))


def cell(text: str) -> str:
    """Make one Markdown table cell."""
    return text.replace("|", "/")


def has_len(func: Func, name: str) -> bool:
    """Tell whether a `<name>_len` parameter follows an array."""
    token = name + "_len"
    return any(arg.kind == "size" and arg.name == token for arg in func.args)


def alloc(name: str, ctype: str) -> list[str]:
    """Return Swift lines that allocate one zeroed output."""
    return [
        f"let {name} = UnsafeMutablePointer<{ctype}>.allocate(capacity: 1)",
        f"{name}.initialize(to: zeroed())",
        "defer {",
        f"    {name}.deinitialize(count: 1)",
        f"    {name}.deallocate()",
        "}",
    ]


def add_rows_in(body: Body, func: Func, arg: Arg, form: str) -> None:
    """Add one input-row parameter and its binder."""
    tname = swift_type(arg.base)
    pname = camel(arg.name)
    body.params.append(f"_ {pname}: [{tname}]")
    counted = has_len(func, arg.name)
    if counted:
        body.checks.append(f"if {pname}.count % {arg.width} != 0 {{")
        body.checks.append(
            f'    throw shapeError("{arg.name}", {arg.width}, {pname}.count)',
        )
    else:
        body.checks.append(f"if {pname}.count != {arg.width} {{")
        body.checks.append(
            f'    throw shapeError("{arg.name}", {arg.width}, {pname}.count)',
        )
    body.checks.append("}")
    alias = row_alias(arg.width, form)
    body.opens.append(
        f"bindRows({pname}, width: {arg.width}) {{ ptr_{arg.name}, n_{arg.name} in",
    )
    cast = (
        f"UnsafeRawPointer(ptr_{arg.name}).bindMemory(to: {alias}.self, "
        f"capacity: max(n_{arg.name}, 1))"
    )
    body.call_args.append(cast)


def _add_detail(body: Body, _func: Func, _arg: Arg, _form: str) -> None:
    """Pass the error-detail pointer."""
    body.call_args.append("detail")


def _add_scalar(body: Body, _func: Func, arg: Arg, _form: str) -> None:
    """Pass one float value."""
    pname = camel(arg.name)
    body.params.append(f"_ {pname}: {swift_type(arg.base)}")
    body.call_args.append(pname)


def _add_byte(body: Body, _func: Func, arg: Arg, _form: str) -> None:
    """Pass one byte value."""
    pname = camel(arg.name)
    body.params.append(f"_ {pname}: UInt8")
    body.call_args.append(pname)


def _add_i32(body: Body, _func: Func, arg: Arg, _form: str) -> None:
    """Pass one int32 value."""
    pname = camel(arg.name)
    body.params.append(f"_ {pname}: Int32")
    body.call_args.append(pname)


def _add_size(body: Body, func: Func, arg: Arg, _form: str) -> None:
    """Pass a length or an index."""
    if arg.name.endswith("_len") and _len_target(func, arg):
        _add_computed_len(body, func, arg.name[:-4])
        return
    pname = camel(arg.name)
    body.params.append(f"_ {pname}: Int")
    body.call_args.append(pname)


def _add_computed_len(body: Body, func: Func, target: str) -> None:
    """Pass the length of an earlier array."""
    owner = _arg_named(func, target)
    if owner is not None and owner.kind == "rows_out":
        body.call_args.append("capacity")
    elif owner is not None and owner.kind == "bytes":
        body.call_args.append(f"len_{target}")
    else:
        body.call_args.append(f"n_{target}")


def _add_ptr_in(body: Body, _func: Func, arg: Arg, _form: str) -> None:
    """Pass a flat float buffer."""
    pname = camel(arg.name)
    tname = swift_type(arg.base)
    body.params.append(f"_ {pname}: [{tname}]")
    body.opens.append(
        f"bindRows({pname}, width: 1) {{ ptr_{arg.name}, n_{arg.name} in",
    )
    body.call_args.append(f"ptr_{arg.name}")


def _add_bytes(body: Body, _func: Func, arg: Arg, _form: str) -> None:
    """Pass a text buffer."""
    pname = camel(arg.name)
    body.params.append(f"_ {pname}: String")
    body.opens.append(f"bindText({pname}) {{ ptr_{arg.name}, len_{arg.name} in")
    body.call_args.append(f"ptr_{arg.name}")


def _add_complex_in(body: Body, _func: Func, arg: Arg, form: str) -> None:
    """Pass one complex value."""
    pname = camel(arg.name)
    tname = swift_type(arg.base)
    body.params.append(f"_ {pname}: ComplexValue<{tname}>")
    body.call_args.append(f"{c_complex(form)}(re: {pname}.re, im: {pname}.im)")


def _add_ptr_out(body: Body, _func: Func, arg: Arg, _form: str) -> None:
    """Receive one float output."""
    tname = swift_type(arg.base)
    body.setup.extend(alloc("outPtr", tname))
    body.call_args.append("outPtr")
    body.ret = tname
    body.tail.append("return outPtr.pointee")


def _add_complex_out(body: Body, _func: Func, arg: Arg, form: str) -> None:
    """Receive one complex output."""
    tname = swift_type(arg.base)
    body.setup.extend(alloc("outPtr", c_complex(form)))
    body.call_args.append("outPtr")
    body.ret = f"ComplexValue<{tname}>"
    body.tail.append("return ComplexValue(re: outPtr.pointee.re, im: outPtr.pointee.im)")


def _add_material_in(body: Body, _func: Func, _arg: Arg, _form: str) -> None:
    """Pass a material record."""
    body.params.append("_ material: Material")
    body.opens.append("withMaterial(material) { mat in")
    body.call_args.append("mat")


def _add_size_out(body: Body, _func: Func, _arg: Arg, _form: str) -> None:
    """Receive a written-count output."""
    body.setup.extend(alloc("writtenPtr", "Int"))
    body.call_args.append("writtenPtr")


def _add_rows_out_arg(body: Body, func: Func, arg: Arg, form: str) -> None:
    """Receive a row output."""
    _add_rows_out(body, func, arg, form)


def _add_formula_arg(body: Body, _func: Func, _arg: Arg, form: str) -> None:
    """Receive a formula entry."""
    _add_formula(body, form)


def _add_optional_arg(body: Body, _func: Func, _arg: Arg, _form: str) -> None:
    """Receive an optional material."""
    _add_optional(body)


PLAIN_ARGS = {
    "detail": _add_detail,
    "scalar": _add_scalar,
    "byte": _add_byte,
    "i32": _add_i32,
    "size": _add_size,
    "rows_in": add_rows_in,
    "ptr_in": _add_ptr_in,
    "bytes": _add_bytes,
    "complex_in": _add_complex_in,
    "ptr_out": _add_ptr_out,
    "complex_out": _add_complex_out,
    "rows_out": _add_rows_out_arg,
    "formula": _add_formula_arg,
    "optional_material": _add_optional_arg,
    "material": _add_material_in,
    "size_out": _add_size_out,
}


def add_plain_arg(body: Body, func: Func, arg: Arg, form: str) -> None:
    """Add one plain-function argument to the body."""
    handler = PLAIN_ARGS.get(arg.kind)
    if handler is None:
        message = "plain form cannot take " + arg.kind
        raise ValueError(message)
    handler(body, func, arg, form)


def _len_target(func: Func, arg: Arg) -> bool:
    """Tell whether a length names an earlier argument."""
    return _arg_named(func, arg.name[:-4]) is not None


def _arg_named(func: Func, name: str) -> Arg | None:
    """Return the argument with this name."""
    for arg in func.args:
        if arg.name == name:
            return arg
    return None


def _add_rows_out(body: Body, func: Func, arg: Arg, form: str) -> None:
    """Add a derivative output or a caller buffer of rows."""
    tname = swift_type(arg.base)
    alias = row_alias(arg.width, form)
    if has_len(func, arg.name):
        body.params.append("_ capacity: Int")
        body.checks.append("if capacity < 0 {")
        body.checks.append('    throw shapeError("capacity", 0, capacity)')
        body.checks.append("}")
        body.setup.append(
            f"var rowStore = [{tname}](repeating: 0, count: max(capacity, 1) * {arg.width})",
        )
        body.opens.append("rowStore.withUnsafeMutableBytes { rawRows in")
        body.call_args.append(
            f"rawRows.bindMemory(to: {alias}.self).baseAddress!",
        )
        body.ret = f"[{tname}]"
        body.tail.append("if capacity == 0 { return [] }")
        body.tail.append(
            f"return Array(rowStore.prefix(writtenPtr.pointee * {arg.width}))",
        )
        return
    body.setup.extend(alloc("outPtr", alias))
    body.call_args.append("outPtr")
    body.ret = f"Derivatives<{tname}>"
    body.tail.extend([
        "let deriv = outPtr.pointee",
        "return Derivatives(n: deriv.0, dn: deriv.1, d2n: deriv.2)",
    ])


def _add_formula(body: Body, form: str) -> None:
    """Add a formula-entry output that copies borrowed text."""
    tname = "Float" if form == "f32" else "Double"
    ctype = c_formula(form)
    copier = "copyFormula32" if form == "f32" else "copyFormula64"
    body.setup.extend(alloc("outPtr", ctype))
    body.setup.append(f"var copied: FormulaEntry<{tname}>? = nil")
    body.call_args.append("outPtr")
    body.pre_call.append("let code = " + "PLACE")
    body.ret = f"FormulaEntry<{tname}>"
    body.tail.append('guard let copied else { throw shapeError("formula", 1, 0) }')
    body.tail.append("return copied")
    body.setup.append(f"// copier {copier}")


def _add_optional(body: Body) -> None:
    """Add an optional material output."""
    body.setup.extend(alloc("outPtr", "RmMaterialsopticalOptionalMaterial"))
    body.call_args.append("outPtr")
    body.ret = "Material?"
    body.tail.append("if outPtr.pointee.present == 0 { return nil }")
    body.tail.append("return copyMaterial(outPtr.pointee.value)")


def signature(name: str, body: Body) -> list[str]:
    """Return the Swift signature lines."""
    throws = " throws" if body.throws else ""
    if not body.params:
        return [f"public static func {name}(){throws} -> {body.ret} {{"]
    lines = [f"public static func {name}("]
    for index, param in enumerate(body.params):
        comma = "," if index + 1 < len(body.params) else ""
        lines.append(f"    {param}{comma}")
    lines.append(f"){throws} -> {body.ret} {{")
    return lines


def assemble(name: str, c_name: str, body: Body) -> list[str]:
    """Return one complete Swift function."""
    lines = signature(name, body)
    lines.extend(f"    {line}" for line in body.checks)
    lines.extend(f"    {line}" for line in body.setup)
    lines.append("    try checked { detail in")
    pad = "        "
    for open_line in body.opens:
        lines.append(pad + open_line)
        pad += "    "
    call = c_name + "(" + ", ".join(body.call_args) + ")"
    if any(line.startswith("let code = ") for line in body.pre_call):
        lines.append(pad + f"let code = {call}")
        lines.append(pad + "if code == 0 {")
        copier = "copyFormula32" if "copyFormula32" in "\n".join(body.setup) else "copyFormula64"
        lines.append(pad + f"    copied = {copier}(outPtr.pointee)")
        lines.append(pad + "}")
        lines.append(pad + "return code")
    else:
        lines.append(pad + f"return {call}")
    for _open in body.opens:
        pad = pad[:-4]
        lines.append(pad + "}")
    lines.append("    }")
    lines.extend(f"    {line}" for line in body.tail)
    lines.append("}")
    lines.append("")
    return lines


def render_plain(func: Func, form: str, swift_name: str) -> list[str]:
    """Return the Swift wrapper of one plain C function."""
    body = Body()
    for arg in func.args:
        add_plain_arg(body, func, arg, form)
    if not body.tail and body.ret == "Void":
        body.tail.append("return")
    return assemble(swift_name, func.c_name, body)


def render_text_func(func: Func, swift_name: str) -> list[str]:
    """Return a wrapper that reads a static C string."""
    if not func.args:
        return [
            f"public static func {swift_name}() -> String {{",
            f"    String(cString: {func.c_name}())",
            "}",
            "",
        ]
    arg = func.args[0]
    pname = camel(arg.name)
    return [
        f"public static func {swift_name}(_ {pname}: Int32) -> String {{",
        f"    String(cString: {func.c_name}({pname}))",
        "}",
        "",
    ]


def render_kind(func: Func) -> list[str]:
    """Return the wrapper of error_kind."""
    return [
        "public static func errorKind(_ code: Int32) -> OpticalErrorKind {",
        f"    let raw = {func.c_name}(code)",
        "    return OpticalErrorKind(rawValue: raw) ?? .unknownError",
        "}",
        "",
    ]


def measured_type(kind: str, tname: str) -> str:
    """Return the Swift result type of a measured call."""
    if kind == "measured_complex":
        return f"MeasuredComplex<{tname}>"
    if kind == "measured_deriv":
        return f"MeasuredDerivatives<{tname}>"
    return f"MeasuredValue<{tname}>"


def c_measured_in(form: str) -> str:
    """Return the C measured-input struct name."""
    if form == "f32_u":
        return "RmMeasured_f32"
    return "RmMeasured"


def c_measured_out(kind: str, form: str) -> str:
    """Return the C measured-output struct name."""
    suffix = "_f32" if form == "f32_u" else ""
    if kind == "measured_complex":
        return "RmMeasuredComplexOut" + suffix
    if kind == "measured_deriv":
        return "RmMeasuredDerivativesOut" + suffix
    return "RmMeasuredOut" + suffix


def measured_return(kind: str, form: str) -> list[str]:
    """Return the Swift lines that read a measured output."""
    value = "measuredValue32" if form == "f32_u" else "measuredValue64"
    if kind == "measured_complex":
        line = (
            f"return MeasuredComplex(re: {value}(outPtr.pointee.re), "
            f"im: {value}(outPtr.pointee.im))"
        )
        return [line]
    if kind == "measured_deriv":
        return [
            "return MeasuredDerivatives(",
            f"    n: {value}(outPtr.pointee.n),",
            f"    dn: {value}(outPtr.pointee.dn),",
            f"    d2n: {value}(outPtr.pointee.d2n))",
        ]
    return [f"return {value}(outPtr.pointee)"]


def render_measured(func: Func, form: str, swift_name: str) -> list[str]:
    """Return the Swift wrapper of one measured `_u` function."""
    tname = "Float" if form == "f32_u" else "Double"
    cin = c_measured_in(form)
    params: list[str] = []
    call: list[str] = []
    out_kind = "measured_out"
    for arg in func.args:
        pname = camel(arg.name)
        if arg.kind == "measured":
            params.append(f"_ {pname}: Measured<{tname}>")
            call.append(f"{cin}(value: {pname}.value, std_dev: {pname}.stdDev)")
        elif arg.kind == "material":
            params.append("_ material: Material")
        elif arg.kind in {"measured_out", "measured_complex", "measured_deriv"}:
            out_kind = arg.kind
            call.append("outPtr")
        elif arg.kind == "detail":
            call.append("detail")
    body = Body()
    body.params = params
    body.ret = measured_type(out_kind, tname)
    lines = signature(swift_name, body)
    cout = c_measured_out(out_kind, form)
    lines.extend(f"    {line}" for line in alloc("outPtr", cout))
    opens = "withMaterial(material) { mat in" if any(
        arg.kind == "material" for arg in func.args
    ) else ""
    if opens:
        call.insert(0, "mat")
        lines.append("    try checked { detail in")
        lines.append(f"        {opens}")
        lines.append(f"            return {func.c_name}({', '.join(call)})")
        lines.append("        }")
        lines.append("    }")
    else:
        lines.append("    try checked { detail in")
        lines.append(f"        return {func.c_name}({', '.join(call)})")
        lines.append("    }")
    lines.extend(f"    {line}" for line in measured_return(out_kind, form))
    lines.append("}")
    lines.append("")
    return lines


def render_propagate(func: Func, stem: str, counts: tuple[int, int]) -> list[str]:
    """Return the Swift wrapper of one propagate function."""
    inputs, outputs = counts
    name = camel(stem) + "Propagate"
    material = any(arg.kind == "material" for arg in func.args)
    params = []
    if material:
        params.append("_ material: Material")
    params.extend([
        "_ value: [Double]",
        "_ stdDev: [Double]",
        "_ correlation: [Double]?",
    ])
    body = Body()
    body.params = params
    body.ret = "PropagationResult"
    lines = signature(name, body)
    lines.append(
        f"    let spec = PropagateSpec(inputs: {inputs}, outputs: {outputs}, "
        "value: value, stdDev: stdDev, correlation: correlation)",
    )
    lines.append("    return try propagate(spec) { ptrs in")
    call = (
        f"{func.c_name}(ptrs.value, ptrs.stdDev, ptrs.correlation, "
        "ptrs.outValue, ptrs.outStd, ptrs.outNote, ptrs.outGrad, ptrs.detail)"
    )
    if material:
        lines.append("        withMaterial(material) { mat in")
        lines.append(
            f"            {func.c_name}(mat, ptrs.value, ptrs.stdDev, ptrs.correlation, "
            "ptrs.outValue, ptrs.outStd, ptrs.outNote, ptrs.outGrad, ptrs.detail)",
        )
        lines.append("        }")
    else:
        lines.append(f"        {call}")
    lines.append("    }")
    lines.append("}")
    lines.append("")
    return lines


def convenience(stem: str, ufunc: Func) -> list[str]:
    """Return the Measured overload that calls propagate, as Java does."""
    name = camel(stem)
    prop = name + "Propagate"
    measured = [arg for arg in ufunc.args if arg.kind == "measured"]
    material = any(arg.kind == "material" for arg in ufunc.args)
    params: list[str] = []
    values: list[str] = []
    devs: list[str] = []
    if material:
        params.append("_ material: Material")
    for arg in measured:
        pname = camel(arg.name)
        params.append(f"_ {pname}: Measured<Double>")
        values.append(f"{pname}.value")
        devs.append(f"{pname}.stdDev")
    body = Body()
    body.params = params
    body.ret = "PropagationResult"
    lines = signature(name, body)
    value_list = ", ".join(values)
    dev_list = ", ".join(devs)
    head = "try " + prop + "("
    if material:
        head += "material, "
    lines.append(f"    {head}[{value_list}], [{dev_list}], nil)")
    lines.append("}")
    lines.append("")
    return lines


def param_key(lines: list[str]) -> str:
    """Return the parameter list of a generated function, for overload checks."""
    if not lines:
        return ""
    chunk: list[str] = []
    seen = False
    for line in lines:
        if line.startswith("public static func "):
            seen = True
        if seen:
            chunk.append(line)
            if ") throws" in line or ") ->" in line:
                break
    text = " ".join(chunk)
    start = text.find("(")
    end = text.find(") throws")
    if end < 0:
        end = text.find(") ->")
    return text[start:end]


def swift_names(funcs: list[Func]) -> dict[str, str]:
    """Map each C name to its Swift method name."""
    grouped: dict[str, list[Func]] = {}
    for func in funcs:
        base, _form = split_form(stem_of(func.c_name))
        grouped.setdefault(base, []).append(func)
    names: dict[str, str] = {}
    for base, group in grouped.items():
        plain = [item for item in group if split_form(stem_of(item.c_name))[1] == "plain"]
        plain_key = ""
        if plain:
            plain_key = param_key(render_plain(plain[0], "plain", camel(base)))
        for item in group:
            _base, form = split_form(stem_of(item.c_name))
            label = camel(base)
            if form == "f32":
                key = param_key(render_plain(item, form, label))
                if key == plain_key:
                    label += "F32"
            elif form in {"u", "f32_u"}:
                label += "Measured"
            elif form == "propagate":
                label += "Propagate"
            names[item.c_name] = label
    return names


def render_replay(pairs: list[tuple[str, Func]]) -> list[str]:
    """Return replayRow, which runs one independent Java replay row."""
    lines = [
        "public static func replayRow(",
        "    _ function: String,",
        "    _ materialIndex: Int,",
        "    _ values: [Double],",
        "    _ stdDevs: [Double]",
        ") throws -> PropagationResult? {",
        "    switch function {",
    ]
    for stem, ufunc in pairs:
        prop = camel(stem) + "Propagate"
        material = any(arg.kind == "material" for arg in ufunc.args)
        lines.append(f'    case "{stem}_u":')
        if material:
            lines.append(
                "        guard let record = try material(materialIndex) else { return nil }",
            )
            lines.append(
                f"        return try {prop}(record, values, stdDevs, nil)",
            )
        else:
            lines.append(f"        return try {prop}(values, stdDevs, nil)")
    lines.extend([
        "    default:",
        "        return nil",
        "    }",
        "}",
        "",
    ])
    return lines


def one_chunk(func: Func, names: dict[str, str], u_by_base: dict[str, Func]) -> list[str]:
    """Return the Swift lines of one C function."""
    base, form = split_form(stem_of(func.c_name))
    label = names[func.c_name]
    if func.ret == "const char *":
        return render_text_func(func, label)
    if base == "error_kind" and form == "plain":
        return render_kind(func)
    if form == "propagate":
        return render_propagate(func, base, measured_counts(u_by_base[base]))
    if form in {"u", "f32_u"}:
        return render_measured(func, form, label)
    return render_plain(func, form, label)


def indent_chunk(chunk: list[str]) -> list[str]:
    """Indent one Swift function into the enum."""
    return [f"    {line}" if line else "" for line in chunk]


def render_functions(funcs: list[Func]) -> str:
    """Return Functions.swift."""
    by_stem = {split_form(stem_of(func.c_name)): func for func in funcs}
    names = swift_names(funcs)
    u_by_base = {
        split_form(stem_of(func.c_name))[0]: func
        for func in funcs
        if split_form(stem_of(func.c_name))[1] == "u"
    }
    emitted: list[str] = []
    for func in funcs:
        emitted.extend(indent_chunk(one_chunk(func, names, u_by_base)))
    pairs = []
    for base, ufunc in u_by_base.items():
        if (base, "propagate") in by_stem:
            emitted.extend(indent_chunk(convenience(base, ufunc)))
            pairs.append((base, ufunc))
    emitted.extend(indent_chunk(render_replay(pairs)))
    lines = [
        "// DO NOT EDIT. Generated by python3 -I tools/gen_swift.py.",
        "// Wrappers for the C functions of the materials optical library.",
        "import CRiceMathMaterialsOptical",
        "",
        "public enum RiceMathMaterialsOptical {",
        *emitted,
        "}",
        "",
    ]
    return "\n".join(lines)


def measured_counts(func: Func) -> tuple[int, int]:
    """Return the input count and the output count of a measured function."""
    inputs = sum(1 for arg in func.args if arg.kind == "measured")
    outputs = 1
    for arg in func.args:
        if arg.kind == "measured_complex":
            outputs = 2
        elif arg.kind == "measured_deriv":
            outputs = 3
    return inputs, outputs


def support_text() -> str:
    """Return Support.swift."""
    lines = support_lines()
    return "\n".join(lines) + "\n"


def support_lines() -> list[str]:
    """Return the lines of Support.swift."""
    rows = []
    for width, count in ((2, 2), (3, 3), (4, 4), (6, 6), (17, 17)):
        doubles = ", ".join(["Double"] * count)
        floats = ", ".join(["Float"] * count)
        rows.append(f"typealias Row{width} = ({doubles})")
        rows.append(f"typealias FRow{width} = ({floats})")
    head = [
        "// DO NOT EDIT. Generated by python3 -I tools/gen_swift.py.",
        "// Shared types and call helpers for the Swift wrappers.",
        "import CRiceMathMaterialsOptical",
        "",
        *rows,
        "",
    ]
    head.extend(SUPPORT_REST)
    return head


def _remember(order: list[str], seen: set[str], name: str) -> None:
    """Append a table name once."""
    if name not in seen:
        seen.add(name)
        order.append(name)


def table_order(funcs: list[Func], words: dict[str, str], crate: list[str]) -> list[str]:
    """Return the function names of the page table, in a stable order."""
    seen: set[str] = set()
    order: list[str] = []
    for func in funcs:
        _remember(order, seen, split_form(stem_of(func.c_name))[0])
    for name in [*crate, *words]:
        if "batch" in name or "bulk" in name:
            _remember(order, seen, name)
    return order


def heading_order(order: list[str], words: dict[str, str], crate: list[str]) -> list[str]:
    """Return the names that need a plain-words heading."""
    names = list(crate)
    for name in order:
        if name not in names and name in words:
            names.append(name)
    return names


def banner_page(funcs: list[Func], words: dict[str, str], doc: str, crate: list[str]) -> str:
    """Return the Markdown between the function-table markers."""
    order = table_order(funcs, words, crate)
    swift = {split_form(stem_of(func.c_name))[0]: camel(split_form(stem_of(func.c_name))[0])
             for func in funcs}
    lines = ["", "| Function | Inputs | Result |", "| --- | --- | --- |"]
    for name in order:
        inputs, result = table_cells(doc, name)
        shown = f"`{name}` (`{swift.get(name, camel(name))}`)"
        lines.append(f"| {cell(shown)} | {cell(inputs)} | {cell(result)} |")
    lines.append("")
    for name in heading_order(order, words, crate):
        para = words.get(name, "")
        if not para:
            message = "no plain words for " + name
            raise ValueError(message)
        lines.extend([f"### {name}", "", f"**In plain words:** {para}", ""])
    return "\n".join(lines)


def splice(page: str, block: str) -> str:
    """Replace the marked function table in the page."""
    start = page.find(START)
    end = page.find(END)
    if start < 0 or end < 0 or end < start:
        message = "swift/README.md has no function-table markers"
        raise ValueError(message)
    end = end + len(END)
    return page[:start] + START + "\n" + block + END + page[end:]


def outputs(funcs: list[Func]) -> dict[Path, str]:
    """Return the generated file contents."""
    doc = FUNCS.read_text(encoding="utf-8")
    words = plain_words(doc)
    crate = crate_names(LIB.read_text(encoding="utf-8"))
    page = README.read_text(encoding="utf-8")
    block = banner_page(funcs, words, doc, crate)
    return {
        SWIFT / "Support.swift": support_text(),
        SWIFT / "Functions.swift": render_functions(funcs),
        README: splice(page, block),
    }


def main(argv: list[str]) -> int:
    """Write the Swift sources, or check them."""
    funcs = parse_headers()
    if not funcs:
        message = "no C functions in the headers"
        raise ValueError(message)
    files = outputs(funcs)
    if "--check" in argv:
        bad = [str(path.relative_to(ROOT)) for path, text in files.items()
               if not path.is_file() or path.read_text(encoding="utf-8") != text]
        if bad:
            print("gen_swift: generated files differ: " + ", ".join(bad), file=sys.stderr)
            return 1
        print(f"gen_swift: check ok ({len(funcs)} functions)")
        return 0
    for path, text in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    print(f"gen_swift: wrote {len(funcs)} functions")
    return 0


SUPPORT_REST = [
    "public enum OpticalErrorKind: Int32, Sendable, Equatable {",
    "    case ok = 0",
    "    case invalidInput = 1",
    "    case noValue = 2",
    "    case nullPointer = 3",
    "    case panic = 4",
    "    case unknownError = 5",
    "}",
    "",
    "public struct OpticalError: Error, Sendable, Equatable {",
    "    public var kind: OpticalErrorKind",
    "    public var code: Int32",
    "    public var set: UInt32",
    "    public var expected: UInt64",
    "    public var found: UInt64",
    "    public var index: UInt64",
    "    public var expectedValue: Double",
    "    public var foundValue: Double",
    "    public var field: String",
    "    public var reason: String",
    "    public init(",
    "        kind: OpticalErrorKind, code: Int32, set: UInt32,",
    "        expected: UInt64, found: UInt64, index: UInt64,",
    "        expectedValue: Double, foundValue: Double,",
    "        field: String, reason: String",
    "    ) {",
    "        self.kind = kind",
    "        self.code = code",
    "        self.set = set",
    "        self.expected = expected",
    "        self.found = found",
    "        self.index = index",
    "        self.expectedValue = expectedValue",
    "        self.foundValue = foundValue",
    "        self.field = field",
    "        self.reason = reason",
    "    }",
    "}",
    "",
    "public struct ComplexValue<T: Sendable & Equatable>: Sendable, Equatable {",
    "    public var re: T",
    "    public var im: T",
    "    public init(re: T, im: T) { self.re = re; self.im = im }",
    "}",
    "",
    "public struct Derivatives<T: Sendable & Equatable>: Sendable, Equatable {",
    "    public var n: T",
    "    public var dn: T",
    "    public var d2n: T",
    "    public init(n: T, dn: T, d2n: T) {",
    "        self.n = n",
    "        self.dn = dn",
    "        self.d2n = d2n",
    "    }",
    "}",
    "",
    "public struct Measured<T: Sendable & Equatable>: Sendable, Equatable {",
    "    public var value: T",
    "    public var stdDev: T",
    "    public init(value: T, stdDev: T) { self.value = value; self.stdDev = stdDev }",
    "}",
    "",
    "public struct MeasuredValue<T: Sendable & Equatable>: Sendable, Equatable {",
    "    public var value: T",
    "    public var stdDev: T",
    "    public var note: Int32",
    "    public var noteText: String",
    "    public init(value: T, stdDev: T, note: Int32, noteText: String) {",
    "        self.value = value",
    "        self.stdDev = stdDev",
    "        self.note = note",
    "        self.noteText = noteText",
    "    }",
    "}",
    "",
    "public struct MeasuredComplex<T: Sendable & Equatable>: Sendable, Equatable {",
    "    public var re: MeasuredValue<T>",
    "    public var im: MeasuredValue<T>",
    "    public init(re: MeasuredValue<T>, im: MeasuredValue<T>) {",
    "        self.re = re",
    "        self.im = im",
    "    }",
    "}",
    "",
    "public struct MeasuredDerivatives<T: Sendable & Equatable>: Sendable, Equatable {",
    "    public var n: MeasuredValue<T>",
    "    public var dn: MeasuredValue<T>",
    "    public var d2n: MeasuredValue<T>",
    "    public init(n: MeasuredValue<T>, dn: MeasuredValue<T>, d2n: MeasuredValue<T>) {",
    "        self.n = n",
    "        self.dn = dn",
    "        self.d2n = d2n",
    "    }",
    "}",
    "",
    "public struct FormulaEntry<T: Sendable & Equatable>: Sendable, Equatable {",
    "    public var formula: UInt8",
    "    public var rangeMin: T",
    "    public var rangeMax: T",
    "    public var coefficients: [T]",
    "    public var count: Int",
    "    public var references: String",
    "    public init(",
    "        formula: UInt8, rangeMin: T, rangeMax: T,",
    "        coefficients: [T], count: Int, references: String",
    "    ) {",
    "        self.formula = formula",
    "        self.rangeMin = rangeMin",
    "        self.rangeMax = rangeMax",
    "        self.coefficients = coefficients",
    "        self.count = count",
    "        self.references = references",
    "    }",
    "}",
    "",
    "public struct Material: Sendable, Equatable {",
    "    public var name: String",
    "    public var formula: UInt8",
    "    public var coefficients: [Double]",
    "    public var rangeMinUm: Double",
    "    public var rangeMaxUm: Double",
    "    public var references: String",
    "    public init(",
    "        name: String, formula: UInt8, coefficients: [Double],",
    "        rangeMinUm: Double, rangeMaxUm: Double, references: String",
    "    ) {",
    "        self.name = name",
    "        self.formula = formula",
    "        self.coefficients = coefficients",
    "        self.rangeMinUm = rangeMinUm",
    "        self.rangeMaxUm = rangeMaxUm",
    "        self.references = references",
    "    }",
    "}",
    "",
    "public struct UncertainOutput: Sendable, Equatable {",
    "    public var value: Double",
    "    public var stdDev: Double",
    "    public var gradient: [Double]",
    "    public var note: Int32",
    "    public var noteText: String",
    "    public var available: Bool",
    "    public init(",
    "        value: Double, stdDev: Double, gradient: [Double],",
    "        note: Int32, noteText: String, available: Bool",
    "    ) {",
    "        self.value = value",
    "        self.stdDev = stdDev",
    "        self.gradient = gradient",
    "        self.note = note",
    "        self.noteText = noteText",
    "        self.available = available",
    "    }",
    "}",
    "",
    "public struct PropagationResult: Sendable, Equatable {",
    "    public var outputs: [UncertainOutput]",
    "    public init(outputs: [UncertainOutput]) { self.outputs = outputs }",
    "}",
    "",
    "struct PropagateSpec {",
    "    var inputs: Int",
    "    var outputs: Int",
    "    var value: [Double]",
    "    var stdDev: [Double]",
    "    var correlation: [Double]?",
    "}",
    "",
    "struct PropagatePointers {",
    "    var value: UnsafePointer<Double>",
    "    var stdDev: UnsafePointer<Double>",
    "    var correlation: UnsafePointer<Double>?",
    "    var outValue: UnsafeMutablePointer<Double>",
    "    var outStd: UnsafeMutablePointer<Double>",
    "    var outNote: UnsafeMutablePointer<Int32>",
    "    var outGrad: UnsafeMutablePointer<Double>",
    "    var detail: UnsafeMutablePointer<RmMaterialsopticalErrorDetail>",
    "}",
    "",
    "func zeroed<T>() -> T {",
    "    let raw = UnsafeMutableRawPointer.allocate(",
    "        byteCount: MemoryLayout<T>.size,",
    "        alignment: MemoryLayout<T>.alignment)",
    "    defer { raw.deallocate() }",
    "    raw.initializeMemory(as: UInt8.self, repeating: 0, count: MemoryLayout<T>.size)",
    "    return raw.load(as: T.self)",
    "}",
    "",
    "func textField<T>(_ value: T) -> String {",
    "    withUnsafeBytes(of: value) { raw in",
    "        let bytes = raw.bindMemory(to: UInt8.self)",
    "        var count = 0",
    "        while count < bytes.count && bytes[count] != 0 { count += 1 }",
    "        return String(decoding: bytes.prefix(count), as: UTF8.self)",
    "    }",
    "}",
    "",
    "func shapeError(_ name: String, _ expected: Int, _ found: Int) -> OpticalError {",
    "    OpticalError(",
    "        kind: .invalidInput, code: 1, set: 0,",
    "        expected: UInt64(expected), found: UInt64(found), index: 0,",
    "        expectedValue: 0, foundValue: 0,",
    '        field: name, reason: "the array length is wrong")',
    "}",
    "",
    "func makeError(",
    "    _ code: Int32, _ detail: UnsafeMutablePointer<RmMaterialsopticalErrorDetail>",
    ") -> OpticalError {",
    "    let raw = detail.pointee",
    "    let kindRaw = rm_materialsoptical_error_kind(code)",
    "    let kind = OpticalErrorKind(rawValue: kindRaw) ?? .unknownError",
    "    return OpticalError(",
    "        kind: kind, code: code, set: raw.set,",
    "        expected: raw.expected, found: raw.found, index: raw.index,",
    "        expectedValue: raw.expected_value, foundValue: raw.found_value,",
    "        field: textField(raw.field), reason: textField(raw.reason))",
    "}",
    "",
    "func withDetailPointer(",
    "    _ body: (UnsafeMutablePointer<RmMaterialsopticalErrorDetail>) -> Int32",
    ") -> Int32 {",
    "    let detail = UnsafeMutablePointer<RmMaterialsopticalErrorDetail>.allocate(capacity: 1)",
    "    detail.initialize(to: zeroed())",
    "    defer {",
    "        detail.deinitialize(count: 1)",
    "        detail.deallocate()",
    "    }",
    "    return body(detail)",
    "}",
    "",
    "func checked(_ body: (UnsafeMutablePointer<RmMaterialsopticalErrorDetail>) -> Int32) throws {",
    "    var failed: OpticalError?",
    "    _ = withDetailPointer { detail in",
    "        let code = body(detail)",
    "        if code != 0 { failed = makeError(code, detail) }",
    "        return code",
    "    }",
    "    if let failed { throw failed }",
    "}",
    "",
    "func bindRows<T: BinaryFloatingPoint>(",
    "    _ values: [T], width: Int, _ body: (UnsafePointer<T>, Int) -> Int32",
    ") -> Int32 {",
    "    let count = values.isEmpty ? 0 : values.count / width",
    "    let storage = values.isEmpty ? [T](repeating: 0, count: max(width, 1)) : values",
    "    return storage.withUnsafeBufferPointer { buf in",
    "        body(buf.baseAddress!, count)",
    "    }",
    "}",
    "",
    "func bindText(_ text: String, _ body: (UnsafePointer<UInt8>, Int) -> Int32) -> Int32 {",
    "    let bytes = Array(text.utf8)",
    "    if bytes.isEmpty {",
    "        var zero: UInt8 = 0",
    "        return withUnsafePointer(to: &zero) { body($0, 0) }",
    "    }",
    "    return bytes.withUnsafeBufferPointer { buf in body(buf.baseAddress!, buf.count) }",
    "}",
    "",
    "func copyBytes(_ pointer: UnsafePointer<UInt8>?, _ len: Int) -> String {",
    '    guard let pointer, len > 0 else { return "" }',
    "    let buf = UnsafeBufferPointer(start: pointer, count: len)",
    "    return String(decoding: buf, as: UTF8.self)",
    "}",
    "",
    "func inlineFloats<T, F: BinaryFloatingPoint>(",
    "    _ value: T, _ count: Int, floatType: F.Type",
    ") -> [F] {",
    "    withUnsafeBytes(of: value) { raw in",
    "        Array(raw.bindMemory(to: F.self).prefix(count))",
    "    }",
    "}",
    "",
    "func twoFloats<T, F: BinaryFloatingPoint>(_ value: T, floatType: F.Type) -> (F, F) {",
    "    let pair = inlineFloats(value, 2, floatType: F.self)",
    "    return (pair[0], pair[1])",
    "}",
    "",
    "func copyFormula64(_ raw: RmMaterialsopticalFormulaEntry) -> FormulaEntry<Double> {",
    "    let range = twoFloats(raw.range_um, floatType: Double.self)",
    "    return FormulaEntry(",
    "        formula: raw.formula, rangeMin: range.0, rangeMax: range.1,",
    "        coefficients: inlineFloats(raw.coefficients, 17, floatType: Double.self),",
    "        count: raw.count,",
    "        references: copyBytes(raw.references, raw.references_len))",
    "}",
    "",
    "func copyFormula32(_ raw: RmMaterialsopticalFormulaEntry_f32) -> FormulaEntry<Float> {",
    "    let range = twoFloats(raw.range_um, floatType: Float.self)",
    "    return FormulaEntry(",
    "        formula: raw.formula, rangeMin: range.0, rangeMax: range.1,",
    "        coefficients: inlineFloats(raw.coefficients, 17, floatType: Float.self),",
    "        count: raw.count,",
    "        references: copyBytes(raw.references, raw.references_len))",
    "}",
    "",
    "func copyMaterial(_ raw: RmMaterialsopticalMaterial) -> Material {",
    "    let range = twoFloats(raw.range_um, floatType: Double.self)",
    "    let count = raw.coefficients_len",
    "    let coefficients: [Double]",
    "    if let pointer = raw.coefficients, count > 0 {",
    "        coefficients = Array(UnsafeBufferPointer(start: pointer, count: count))",
    "    } else {",
    "        coefficients = []",
    "    }",
    "    return Material(",
    "        name: copyBytes(raw.name, raw.name_len),",
    "        formula: raw.formula,",
    "        coefficients: coefficients,",
    "        rangeMinUm: range.0,",
    "        rangeMaxUm: range.1,",
    "        references: copyBytes(raw.references, raw.references_len))",
    "}",
    "",
    "func withMaterial(",
    "    _ material: Material, _ body: (UnsafePointer<RmMaterialsopticalMaterial>) -> Int32",
    ") -> Int32 {",
    "    let name = Array(material.name.utf8)",
    "    let refs = Array(material.references.utf8)",
    "    var coeffs = material.coefficients",
    "    if coeffs.isEmpty { coeffs = [0] }",
    "    let nameBytes = name.isEmpty ? [UInt8(0)] : name",
    "    let refBytes = refs.isEmpty ? [UInt8(0)] : refs",
    "    return nameBytes.withUnsafeBufferPointer { nameBuf in",
    "        refBytes.withUnsafeBufferPointer { refBuf in",
    "            coeffs.withUnsafeBufferPointer { coeffBuf in",
    "                var raw = RmMaterialsopticalMaterial(",
    "                    name: nameBuf.baseAddress, name_len: name.count,",
    "                    formula: material.formula,",
    "                    coefficients: coeffBuf.baseAddress,",
    "                    coefficients_len: material.coefficients.count,",
    "                    range_um: (material.rangeMinUm, material.rangeMaxUm),",
    "                    references: refBuf.baseAddress, references_len: refs.count)",
    "                return withUnsafePointer(to: &raw) { body($0) }",
    "            }",
    "        }",
    "    }",
    "}",
    "",
    "func measuredValue64(_ raw: RmMeasuredOut) -> MeasuredValue<Double> {",
    "    MeasuredValue(",
    "        value: raw.value, stdDev: raw.std_dev, note: raw.note,",
    "        noteText: String(cString: rm_materials_optical_note_text(raw.note)))",
    "}",
    "",
    "func measuredValue32(_ raw: RmMeasuredOut_f32) -> MeasuredValue<Float> {",
    "    MeasuredValue(",
    "        value: raw.value, stdDev: raw.std_dev, note: raw.note,",
    "        noteText: String(cString: rm_materials_optical_note_text(raw.note)))",
    "}",
    "",
    "func takeDoubles(_ source: [Double]) -> (UnsafeMutablePointer<Double>, Int) {",
    "    let count = max(source.count, 1)",
    "    let ptr = UnsafeMutablePointer<Double>.allocate(capacity: count)",
    "    if source.isEmpty {",
    "        ptr.initialize(repeating: 0, count: 1)",
    "    } else {",
    "        ptr.initialize(from: source, count: source.count)",
    "    }",
    "    return (ptr, count)",
    "}",
    "",
    "func freeDoubles(_ ptr: UnsafeMutablePointer<Double>, _ count: Int) {",
    "    ptr.deinitialize(count: count)",
    "    ptr.deallocate()",
    "}",
    "",
    "func decodePropagation(",
    "    _ values: [Double], _ stds: [Double], _ notes: [Int32],",
    "    _ grad: [Double], inputs: Int",
    ") -> PropagationResult {",
    "    var outputs: [UncertainOutput] = []",
    "    for index in 0..<values.count {",
    "        let note = notes[index]",
    "        let kind = note & 255",
    "        let start = index * inputs",
    "        let slice = Array(grad[start..<(start + inputs)])",
    "        let text = String(cString: rm_materials_optical_note_text(note))",
    "        outputs.append(UncertainOutput(",
    "            value: values[index], stdDev: stds[index], gradient: slice,",
    "            note: note, noteText: text, available: kind != 2))",
    "    }",
    "    return PropagationResult(outputs: outputs)",
    "}",
    "",
    "func propagate(",
    "    _ spec: PropagateSpec, _ call: (PropagatePointers) -> Int32",
    ") throws -> PropagationResult {",
    "    if spec.value.count != spec.inputs || spec.stdDev.count != spec.inputs {",
    '        throw shapeError("value", spec.inputs, spec.value.count)',
    "    }",
    "    let square = spec.inputs * spec.inputs",
    "    if let corr = spec.correlation, corr.count != square {",
    '        throw shapeError("correlation", square, corr.count)',
    "    }",
    "    let (valuePtr, valueCount) = takeDoubles(spec.value)",
    "    defer { freeDoubles(valuePtr, valueCount) }",
    "    let (stdPtr, stdCount) = takeDoubles(spec.stdDev)",
    "    defer { freeDoubles(stdPtr, stdCount) }",
    "    let corrSource = spec.correlation ?? [0.0]",
    "    let (corrPtr, corrCount) = takeDoubles(corrSource)",
    "    defer { freeDoubles(corrPtr, corrCount) }",
    "    var outValue = [Double](repeating: 0, count: spec.outputs)",
    "    var outStd = [Double](repeating: 0, count: spec.outputs)",
    "    var outNote = [Int32](repeating: 0, count: spec.outputs)",
    "    let gradCount = max(spec.outputs * spec.inputs, 1)",
    "    var outGrad = [Double](repeating: 0, count: gradCount)",
    "    var failed: OpticalError?",
    "    _ = outValue.withUnsafeMutableBufferPointer { ov in",
    "        outStd.withUnsafeMutableBufferPointer { os in",
    "            outNote.withUnsafeMutableBufferPointer { on in",
    "                outGrad.withUnsafeMutableBufferPointer { og in",
    "                    withDetailPointer { detail in",
    "                        let ptrs = PropagatePointers(",
    "                            value: valuePtr, stdDev: stdPtr,",
    "                            correlation: spec.correlation == nil ? nil : corrPtr,",
    "                            outValue: ov.baseAddress!, outStd: os.baseAddress!,",
    "                            outNote: on.baseAddress!, outGrad: og.baseAddress!,",
    "                            detail: detail)",
    "                        let code = call(ptrs)",
    "                        if code != 0 { failed = makeError(code, detail) }",
    "                        return code",
    "                    }",
    "                }",
    "            }",
    "        }",
    "    }",
    "    if let failed { throw failed }",
    "    let used = spec.outputs * spec.inputs",
    "    let usedGrad = Array(outGrad.prefix(used))",
    "    return decodePropagation(",
    "        outValue, outStd, outNote, usedGrad, inputs: spec.inputs)",
    "}",
    "",
]


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
