"""Write the Kotlin wrapper files, the reason table and the function table of the Kotlin page.

Run: gen_kotlin.py [--check]. Inputs: the Java sources, the C headers, docs/pages/functions.md.
With --check the tool writes nothing and fails when a file differs.
"""
import re
import sys
from dataclasses import dataclass
from itertools import starmap
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/materialsoptical"
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/materialsoptical/kotlin"
HEADERS = [ROOT / "capi/include/ricemath_materialsoptical.h",
           ROOT / "capi/include/ricemath_materials_optical_uncertain.h"]
PAGE = ROOT / "kotlin/README.md"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
HEAD = "// DO NOT EDIT. Written by tools/gen_kotlin.py from the Java sources.\n"
PKG = "package com.ricemath.materialsoptical.kotlin\n\n"
TYPES = {"double": "Double", "float": "Float", "int": "Int", "long": "Long",
         "double[]": "DoubleArray", "float[]": "FloatArray", "String": "String",
         "Measured": "Measured", "PropagationResult": "UncertainResult",
         "MaterialsOptical.Material": "Material", "OpticalException.Kind": "OpticalException.Kind"}
NULLABLE = {"material", "materialF32", "find", "findF32"}
METHOD = re.compile(
    r"(/\*\*(?:(?!\*/).)*\*/)\s*(?://[^\n]*\n\s*)*(?:@\w+\([^)]*\)\s*)?"
    r"public static (\S+) (\w+)\(([^)]*)\)\s*\{", re.DOTALL)


@dataclass
class Method:
    """One public static Java method."""

    name: str
    ret: str
    params: list[tuple[str, str]]
    doc: str
    cls: str

    def kind(self) -> str:
        """Return the form of the method: measured, float, or double."""
        types = [t for t, _ in self.params]
        if "Measured" in types:
            return "measured"
        floaty = any(t in ("float", "float[]", "Complex32") for t in types)
        return "float" if floaty or self.name.endswith("F32") else "double"


def camel_to_snake(name: str) -> str:
    """Turn a lowerCamelCase name into snake_case."""
    return re.sub(r"(?<=[a-z0-9])([A-Z])", lambda m: "_" + m.group(1).lower(), name).lower()


def ktype(java: str) -> str:
    """Map a Java type to a Kotlin type."""
    if java in TYPES:
        return TYPES[java]
    return java


def parse_java(path: Path, cls: str) -> list[Method]:
    """Read the public static methods of one Java class."""
    methods = []
    for doc, ret, name, args in METHOD.findall(path.read_text(encoding="utf-8")):
        params = []
        for part in " ".join(args.split()).split(","):
            if part.strip():
                typ, pname = part.strip().rsplit(" ", 1)
                params.append((typ, pname))
        methods.append(Method(name, ret, params, doc, cls))
    return methods


def kdoc(method: Method, cnames: list[str], indent: str) -> str:
    """Build the KDoc comment of a method from its Javadoc."""
    lines = [ln.strip().lstrip("*").strip() for ln in method.doc[3:-2].splitlines()]
    text = [ln for ln in lines if ln and not ln.startswith("@throws")]
    text = [ln.replace("{@code ", "`").replace("}", "`") if "{@code" in ln else ln for ln in text]
    text.extend(("", "C function: " + ", ".join(f"`{c}`" for c in cnames)))
    body = "\n".join(f"{indent} * {ln}".rstrip() for ln in text)
    return f"{indent}/**\n{body}\n{indent} */\n"


def candidates(method: Method) -> list[str]:
    """List the C function names that the method calls."""
    base = method.name
    if method.cls == "uncertain":
        return ["rm_materials_optical_" + camel_to_snake(base.removesuffix("Propagate"))
                + "_propagate"]
    float_name = base.endswith("F32")
    snake = camel_to_snake(base.removesuffix("F32"))
    if method.kind() == "measured":
        return [f"rm_materials_optical_{snake}_u"]
    suffix = "_f32" if method.kind() == "float" or float_name else ""
    return [f"rm_materialsoptical_{snake}{suffix}"]


def header_names() -> list[str]:
    """Read the function names of the C headers."""
    names = []
    for path in HEADERS:
        text = path.read_text(encoding="utf-8")
        names += re.findall(r"^\S[^()\n]*?\b(rm_\w+)\(", text, re.MULTILINE)
    return sorted(set(names))


def merge_defaults(methods: list[Method]) -> list[tuple[Method, int]]:
    """Merge overloads that differ by trailing arguments; return method and default count."""
    result = []
    for m in methods:
        shorter = [o for o in methods if o.name == m.name and len(o.params) < len(m.params)
                   and m.params[:len(o.params)] == o.params]
        longer = [o for o in methods if o.name == m.name and len(o.params) > len(m.params)
                  and o.params[:len(m.params)] == m.params]
        if longer:
            continue
        fewest = max((len(o.params) for o in shorter), default=len(m.params))
        result.append((m, len(m.params) - fewest))
    return result


def render(method: Method, defaults: int) -> str:
    """Write the Kotlin function of one method."""
    cls = "JavaUncertain" if method.cls == "uncertain" else "J"
    count = len(method.params)
    plist, names = [], [p for _, p in method.params]
    for i, (typ, pname) in enumerate(method.params):
        opt = i >= count - defaults
        plist.append(f"{pname}: {ktype(typ)}{'?' if opt else ''}{' = null' if opt else ''}")
    ret = ktype(method.ret)
    ret += "?" if method.name in NULLABLE else ""
    call = f"{cls}.{method.name}"
    tail = ".toKotlin()" if method.ret == "PropagationResult" else ""
    doc = kdoc(method, candidates(method), "    ")
    sig = f"    fun {method.name}({', '.join(plist)}): {ret} ="
    if defaults:
        short = ", ".join(names[:count - defaults])
        full = ", ".join(names)
        guard = " && ".join(f"{n} == null" for n in names[count - defaults:])
        body = (f"\n        if ({guard}) {call}({short}){tail}\n"
                f"        else {call}({full}){tail}\n")
        return doc + sig + body
    return doc + sig + f" {call}({', '.join(names)}){tail}\n"


def object_file(name: str, methods: list[Method]) -> str:
    """Write one Kotlin file that holds an object with the wrapper functions."""
    java = "MaterialsOpticalUncertain" if name.endswith("Uncertain") else "MaterialsOptical"
    alias = "JavaUncertain" if name.endswith("Uncertain") else "J"
    head = f"{HEAD}{PKG}import com.ricemath.materialsoptical.{java} as {alias}\n"
    head += "import com.ricemath.materialsoptical.OpticalException\n\n"
    what = ("Uncertainty propagation with arrays" if name.endswith("Uncertain")
            else "Optical materials and conversions")
    out = f"/** {what}. Each function calls the Java class `{java}`. */\nobject {name} {{\n"
    out += "\n".join(starmap(render, merge_defaults(methods)))
    return head + out + "}\n"


RESULTS = HEAD + PKG + """\
import com.ricemath.materialsoptical.MaterialsOptical as J
import com.ricemath.materialsoptical.PropagationResult

/** A number and its standard deviation. */
typealias Measured = com.ricemath.materialsoptical.Measured

/** The note of a result: its `kind` and the `input` that it is about. */
typealias Warning = com.ricemath.materialsoptical.Warning

/** The error that the C library reports. */
typealias OpticalException = com.ricemath.materialsoptical.OpticalException

/** The error of a call with a standard deviation. */
typealias UncertaintyException = com.ricemath.materialsoptical.UncertaintyException

/** A complex number with double precision. */
typealias Complex = J.Complex

/** A complex number with single precision. */
typealias Complex32 = J.Complex32

/** An index with its first two derivatives. */
typealias Derivatives = J.Derivatives

/** An index with its first two derivatives, single precision. */
typealias Derivatives32 = J.Derivatives32

/** A parsed formula record. */
typealias FormulaEntry = J.FormulaEntry

/** A parsed formula record, single precision. */
typealias FormulaEntry32 = J.FormulaEntry32

/** A material record. */
typealias Material = J.Material

/**
 * One output of a call with a standard deviation.
 *
 * @property value the nominal value (NaN when [available] is false)
 * @property stdDev the standard deviation in the unit of the value
 * @property gradient the partial derivative for each input
 * @property note the note of the output, or null
 * @property available false when no finite standard deviation exists
 */
data class UncertainValue(
    val value: Double,
    val stdDev: Double,
    val gradient: DoubleArray,
    val note: Warning?,
    val available: Boolean,
)

/**
 * The result of a call with a standard deviation.
 *
 * @property outputs the outputs in the order of the C function
 * @property warnings the notes of all outputs
 */
data class UncertainResult(val outputs: List<UncertainValue>, val warnings: List<Warning>) {
    /** Returns the output at [index]. */
    operator fun get(index: Int): UncertainValue = outputs[index]
}

/** Copy a Java result into field names. */
internal fun PropagationResult.toKotlin(): UncertainResult =
    UncertainResult(
        outputs().map {
            if (it.isAvailable) {
                UncertainValue(it.value(), it.stdDev(), it.gradient(), it.warning(), true)
            } else {
                UncertainValue(Double.NaN, Double.NaN, DoubleArray(0), it.warning(), false)
            }
        },
        warnings(),
    )
"""


def plain_sections() -> dict[str, dict[str, str]]:
    """Read docs/pages/functions.md into sections with plain words, inputs and result."""
    text = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    found = {}
    pattern = r"^### (\S+)\n(.*?)(?=^#{1,3} |\Z)"
    for m in re.finditer(pattern, text, re.MULTILINE | re.DOTALL):
        body = m.group(2)
        plain = re.search(r"\*\*In plain words:\*\*[ \t]*(.*?)(?:\n\s*\n|\Z)", body, re.DOTALL)
        result = re.search(r"\*\*Result:\*\*[ \t]*(.*?)(?:\n\s*\n|\Z)", body, re.DOTALL)
        inputs = re.findall(r"^- (.*)$", body.split("**Result:**")[0], re.MULTILINE)
        found[m.group(1)] = {
            "plain": " ".join(plain.group(1).split()) if plain else "",
            "result": " ".join(result.group(1).split()) if result else "",
            "inputs": inputs,
        }
    return found


def first_sentence(text: str) -> str:
    """Return the text up to the first full stop."""
    return text.split(". ", maxsplit=1)[0].rstrip(".") + "."


def crate_names() -> list[str]:
    """List the public function names that src/lib.rs re-exports."""
    text = (ROOT / "src/lib.rs").read_text(encoding="utf-8")
    # Generated number forms inherit the plain function's documentation.
    generated = {
        name
        for path in (ROOT / "src/generated").glob("*.rs")
        for name in re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE)
        if name.endswith(("_f32", "_ratio"))
    }
    names = []
    for block in re.findall(r"^pub use [a-z_]+::(?:\{([^}]*)\}|(\w+));", text, re.MULTILINE):
        items = [i.strip() for i in (block[0] or block[1]).split(",")]
        names.extend(i for i in items if re.fullmatch(r"[a-z][a-z0-9_]*", i) and i not in generated)
    return names


def returns(method: Method) -> str:
    """Return the @return text of the Javadoc of a method."""
    found = re.search(r"@return\s+(.*?)(?:\n\s*\*\s*(?:@|\n)|\*/|$)", method.doc, re.DOTALL)
    text = " ".join(found.group(1).replace("*", " ").split()) if found else ""
    return text.capitalize() + "." if text else "See the KDoc."


def forms(methods: list[Method], name: str) -> str:
    """List the forms of a function name."""
    kinds = sorted({m.kind() for m in methods if m.name == name})
    return ", ".join({"double": "`Double`", "float": "`Float`", "measured": "`Measured`"}[k]
                     for k in kinds)


def page_block(methods: list[Method], docs: dict[str, dict[str, str]]) -> str:
    """Write the function table and the sections of the page."""
    plain_names = [m for m in methods if m.cls == "plain"]
    by_norm = {}
    for m in methods:
        by_norm.setdefault(m.name.replace("_", "").lower(), m.name)
    order = list(dict.fromkeys(m.name for m in methods))
    rows = ["| Function | Forms | Inputs, with units | Result, with unit |",
            "| --- | --- | --- | --- |"]
    sections = []
    used = set()
    for name in order:
        crate = next((c for c in docs if c.replace("_", "").lower() == name.lower()), None)
        sample = next(m for m in methods if m.name == name)
        if crate:
            entry = docs[crate]
            ins = "; ".join(first_sentence(i).rstrip(".") for i in entry["inputs"])
            ins = ins or ", ".join(f"`{p}`" for _, p in sample.params) or "None"
            res = first_sentence(entry["result"]) if entry["result"] else returns(sample)
            sections.append(f"### {name}\n\n**In plain words:** {entry['plain']}\n")
            used.add(crate)
        else:
            ins = ", ".join(f"`{p}`" for _, p in sample.params) or "None"
            res = returns(sample)
        ins = ins.replace("|", "/")
        rows.append(f"| `{name}` | {forms(methods, name)} | {ins} | {res.replace('|', '/')} |")
    del plain_names, by_norm
    missing = [c for c in crate_names() if c not in used]
    tail = "Not in this language: " + ", ".join(missing) + "\n" if missing else ""
    return "\n".join(rows) + "\n\n" + "\n".join(sections) + "\n" + tail


def tsv_text(covered: set[str]) -> str:
    """Write the table of C functions that the package does not have."""
    lines = []
    for name in header_names():
        if name in covered:
            continue
        if name.endswith("_f32_u"):
            why = "The Java package has no single precision form of the call with a deviation."
        elif name.endswith(("_ratio", "_i64")):
            why = "The forms of this language come with its own task."
        else:
            why = "The Java package has no method for this C function."
        lines.append(f"{name}\t{why}")
    return "\n".join(lines) + "\n"


def build() -> dict[Path, str]:
    """Build the text of every generated file."""
    plain = parse_java(JAVA / "MaterialsOptical.java", "plain")
    uncertain = parse_java(JAVA / "MaterialsOpticalUncertain.java", "uncertain")
    known = set(header_names())
    covered = set()
    for m in plain + uncertain:
        for c in candidates(m):
            if c not in known:
                message = f"gen_kotlin: no C function {c} for the Java method {m.name}"
                raise SystemExit(message)
            covered.add(c)
    files = {
        OUT / "MaterialsOptical.kt": object_file("MaterialsOptical", plain),
        OUT / "MaterialsOpticalUncertain.kt": object_file("MaterialsOpticalUncertain", uncertain),
        OUT / "Results.kt": RESULTS,
        TSV: tsv_text(covered),
    }
    page = PAGE.read_text(encoding="utf-8")
    block = page_block(plain, plain_sections())
    if BEGIN in page and END in page:
        head, rest = page.split(BEGIN, 1)
        tail = rest.split(END, 1)[1]
        files[PAGE] = f"{head}{BEGIN}\n\n{block}\n{END}{tail}"
    else:
        files[PAGE] = page
    return files


def main(argv: list[str]) -> int:
    """Write the files, or check them with --check."""
    bad = 0
    for path, text in build().items():
        current = path.read_text(encoding="utf-8") if path.exists() else None
        if current == text:
            continue
        if "--check" in argv:
            print(f"gen_kotlin: {path.relative_to(ROOT)} is not up to date", file=sys.stderr)
            bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
