"""Generate the C99 header from the fixed Rust C export grammar."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = Path("capi/include/ricemath_materialsoptical.h")
CNAMES = {"RmRatio": "rm_ratio"}
SCALARS = dict(zip(
    ("f64", "f32", "i32", "u32", "i64", "u64", "u8", "usize", "c_char"),
    ("double", "float", "int32_t", "uint32_t", "int64_t", "uint64_t", "uint8_t",
     "size_t", "char"), strict=True,
))


def require(pattern: str, text: str) -> re.Match[str]:
    """Read an entire grammar item or stop with the offending item."""
    match = re.fullmatch(pattern, text.strip(), re.DOTALL)
    if match is None:
        msg = f"cannot read: {text}"
        raise SystemExit(msg)
    return match


def unique(name: str, seen: set[str]) -> str:
    """Reject duplicate C identifiers."""
    if name in seen:
        msg = f"duplicate name: {name}"
        raise SystemExit(msg)
    seen.add(name)
    return name


def declaration(ty: str, name: str, float_type: str, structs: dict[str, bool]) -> str:
    """Translate a Rust type, preserving pointer-to-array declarators."""
    ty = ty.strip().replace("$t", "T")
    if ty.startswith(("*const ", "*mut ")):
        qualifier = "const " if ty.startswith("*const ") else ""
        inner = ty.split(" ", 1)[1]
        pointer = f"(*{name})" if inner.startswith("[") else f"*{name}"
        return qualifier + declaration(inner, pointer, float_type, structs)
    if ty.startswith("["):
        inner, count = require(r"\[(.+);\s*(\d+)\]", ty).groups()
        return declaration(inner, f"{name}[{count}]", float_type, structs)
    if ty == "T":
        ty = float_type
    if ty in SCALARS:
        return f"{SCALARS[ty]} {name}".rstrip()
    base = ty.removesuffix("<T>")
    if base in structs and structs[base] == ty.endswith("<T>"):
        suffix = "_f32" if structs[base] and float_type == "f32" else ""
        return f"{CNAMES.get(base, base)}{suffix} {name}".rstrip()
    msg = f"unknown type: {ty} ({name})"
    raise SystemExit(msg)


def structures(source: str, seen: set[str]) -> tuple[dict[str, bool], list[str]]:
    """Read every repr(C) struct and every field in source order."""
    structs: dict[str, bool] = {}
    lines = []
    for block in re.split(r"(?m)^#\[repr\(C\)\]\n", source)[1:]:
        head, separator, _ = block.partition("\n}")
        if not separator:
            msg = f"cannot read struct: {head}"
            raise SystemExit(msg)
        clean = re.sub(r"(?m)^\s*(?:///[^\n]*|#\[[^\n]*\])\n", "", head)
        name, generic, body = require(r"pub struct (\w+)(<T>)? \{\n(.*)", clean).groups()
        structs[name] = bool(generic)
        fields = [require(r"pub (\w+): (.+),", field).groups()
                  for field in body.splitlines()]
        for float_type in (("f64", "f32") if generic else ("f64",)):
            cname = unique(CNAMES.get(name, name) + ("_f32" if float_type == "f32" else ""), seen)
            field_names: set[str] = set()
            members = [declaration(ty, unique(key, field_names), float_type, structs) + ";"
                       for key, ty in fields]
            lines.append(f"typedef struct {{ {' '.join(members)} }} {cname};")
    return structs, lines


def functions(source: str, structs: dict[str, bool], seen: set[str]) -> list[str]:
    """Read ABI arms, macro exports and concrete extern functions without omissions."""
    abi = source.split("macro_rules! abi {", 1)[1].split("\n}", 1)[0]
    kinds: dict[str, str] = {}
    for line in abi.strip().splitlines():
        kind, ty = require(r"\((\w+), \$t:ty\) => \{ (.+) };", line).groups()
        kinds[unique(kind, set(kinds))] = ty
        declaration(ty, "probe", "f64", structs)
    lines = []
    for block in re.split(r"(?m)^export!", source)[1:]:
        doc, first, second, params = require(
            r'\("([^"\n]*)",\s*(\w+),\s*(\w+),\s*\(([^)]*)\),.*', block,
        ).groups()
        lines.append(f"/* {doc.replace('*/', '* /')} */")
        for name, float_type in ((first, "f64"), (second, "f32")):
            args = []
            param_names: set[str] = set()
            for param in params.split(",") if params.strip() else []:
                key, kind = require(r"(\w+):\s*(\w+)", param).groups()
                if kind not in kinds:
                    msg = f"unknown kind: {kind} ({name}: {key})"
                    raise SystemExit(msg)
                args.append(declaration(kinds[kind], unique(key, param_names), float_type, structs))
            unique("detail", param_names)
            args.append("RmMaterialsopticalErrorDetail *detail")
            lines.append(f"int32_t {unique(name, seen)}({', '.join(args)});")
    for block in re.split(r"(?m)^#\[unsafe\(no_mangle\)\]\n", source)[1:]:
        signature = block.split(" {", 1)[0]
        name, params, result = require(
            r'pub (?:unsafe )?extern "C" fn (\w+)\(([^)]*)\) -> (.+)', signature,
        ).groups()
        args = []
        param_names = set()
        for param in params.split(",") if params.strip() else []:
            key, ty = require(r"(\w+):\s*(.+)", param).groups()
            args.append(declaration(ty, unique(key, param_names), "f64", structs))
        before = source.split(f"#[unsafe(no_mangle)]\n{signature}", 1)[0].splitlines()
        first = len(before)
        while first > 0 and before[first - 1].startswith("///"):
            first -= 1
        sentence = require(r"/// (.+)", before[first]).group(1)
        lines.extend((f"/* {sentence} */", declaration(
            result, f"{unique(name, seen)}({', '.join(args) or 'void'})", "f64", structs,
        ) + ";"))
    return lines


def generate(source: str, forms: str) -> str:
    """Render the header only after all source items have been validated."""
    source = source.split("#[cfg(test)]", 1)[0] + "\n" + forms
    # The note text function belongs to the optional uncertainty header only.
    source = re.sub(
        r"/// Static text for an uncertainty note[^\n]*\n#\[unsafe\(no_mangle\)\]\n"
        r"pub extern \"C\" fn rm_materials_optical_note_text.*?\n\}\n",
        "", source, count=1, flags=re.DOTALL)
    seen: set[str] = set()
    structs, typedefs = structures(source, seen)
    constants = []
    for line in source.splitlines():
        if line.startswith("pub const RM_MATERIALSOPTICAL_"):
            name, ty, value = require(r"pub const (\w+): (\w+) = (\d+);", line).groups()
            declaration(ty, name, "f64", structs)
            constants.append(f"#define {unique(name, seen)} {value}")
    rules = source.split("/// C argument rules,", 1)[1].split("macro_rules! abi", 1)[0]
    rules = "C argument rules," + rules.replace("///", " *")
    comment = ("/* " + rules
               + " * Return code: kind + 256 * (parameter position + 1), or kind alone;\n"
               " * kind is the low byte; positions are zero-based in C signature order.\n"
               " * Kinds 0..5: ok, invalid_input, no_value, null_pointer, panic, unknown_error.\n"
               " * More ABI kinds: rows3 triples, arr17 fixed array, byte uint8_t, values slice,\n"
               " * material borrowed record, optional_material record output with presence flag.\n"
               " * ErrorDetail is caller-owned; null detail is allowed; unused fields are zero.\n"
               " * On failure only detail is written. Error texts cross only through detail.\n */")
    return "\n".join([
        "/* Generated by python3 -I tools/gen_capi.py. Do not edit by hand. */",
        "#ifndef RICEMATH_MATERIALSOPTICAL_H", "#define RICEMATH_MATERIALSOPTICAL_H",
        "#include <stddef.h>", "#include <stdint.h>", "#ifdef __cplusplus", 'extern "C" {',
        "#endif", comment, *constants, *typedefs, *functions(source, structs, seen),
        "#ifdef __cplusplus", "}", "#endif", "#endif", "",
    ])


def main() -> None:
    """Write the header, or check it without writing any file."""
    if sys.argv[1:] not in ([], ["--check"]):
        print("usage: python3 -I tools/gen_capi.py [--check]", file=sys.stderr)
        raise SystemExit(2)
    expected = generate(
        (ROOT / "capi/src/lib.rs").read_text(encoding="utf-8"),
        (ROOT / "capi/src/number_forms.rs").read_text(encoding="utf-8"),
    )
    target = ROOT / HEADER
    if sys.argv[1:]:
        if not target.exists() or target.read_bytes() != expected.encode("utf-8"):
            print(f"not current: {HEADER}", file=sys.stderr)
            raise SystemExit(1)
    else:
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(expected, encoding="utf-8")


if __name__ == "__main__":
    main()
