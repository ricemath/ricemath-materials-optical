"""Generate fresh O/S/X verification rows without changing the reference fixtures.

By default print to stdout. Use --output only for an authorized evidence destination.
--require-oracle fails before writing when the numerical environment is incomplete.
Upstream optics-library code is never imported or executed.
"""

from __future__ import annotations

import argparse
import importlib
import importlib.util
import platform
import struct
import sys
from datetime import UTC, datetime
from functools import partial
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]
COLUMNS = "type\tfunction\targs\terror\to\tscale\tk\tx\tmono\tgroup"


def key(name: str, values: list[float], ty: str) -> tuple[str, tuple[bytes, ...]]:
    """Compare IEEE inputs after rounding, independent of their decimal spelling."""
    fmt = ">f" if ty == "f32" else ">d"
    return name, tuple(struct.pack(fmt, v) for v in values)


def references(ty: str) -> tuple[dict[str, list[float]], set, dict[str, int]]:
    """Read successful seeds, occupied rounded inputs and unchanged route bounds."""
    suffix = "_f32" if ty == "f32" else ""
    paths = [ROOT / "tests/fixtures" / f"values{suffix}.tsv"]
    paths.extend(sorted((ROOT / "tests/data").glob(f"*{suffix}.tsv")))
    seeds, occupied, bounds = {}, set(), {}
    for path in paths:
        if ty == "f64" and path.stem.endswith("_f32"):
            continue
        for line in path.read_text().splitlines():
            if line.startswith(("#", "function")):
                continue
            fields = line.split("\t")
            if len(fields) != 9:
                continue
            values = [float(v) for v in fields[1].split(",")]
            occupied.add(key(fields[0], values, ty))
            if fields[2] == "-":
                seeds.setdefault(fields[0], values)
                bounds[fields[0]] = max(bounds.get(fields[0], 0), int(fields[5]))
    return seeds, occupied, bounds


def register(gen: ModuleType) -> None:
    """Register existing independent derivative and conversion oracle definitions."""
    fo = gen.fo
    cd = importlib.import_module("gen_cauchy_derivatives")
    fd = importlib.import_module("gen_forms_derivatives")
    for module, names in (
        (cd, ("cauchy", "conrady", "herzberger")),
        (fd, ("gas", "retro", "exotic")),
    ):
        for name in names:
            fo.FUNCS[name + "_derivatives"] = fo.Func(
                fo.FUNCS[name].sig,
                partial(module.method, name),
                partial(cd.alternate, name),
                partial(module.scale, name),
                partial(module.route_x, name),
                outputs=3,
                alt_tol=1e-30,
            )
    units = importlib.import_module("gen_optical_units")
    arguments = (("alpha", fo.N), ("lambda", fo.P))
    for name, argument in zip(
        units.NAMES,
        (
            "alpha",
            "lambda_um",
            "wavenumber_per_cm",
            "lambda_um",
            "frequency_thz",
        ),
        strict=True,
    ):
        sig = fo.Sig(list(arguments) if name == units.NAMES[0] else [(argument, fo.P)])
        fo.FUNCS[name] = fo.Func(
            sig,
            partial(units.method, name),
            partial(units.method, name, None, route="S"),
            fo.scale_abs,
            partial(units.method, name, None, route="X"),
            alt_tol=1e-30,
        )


def candidates(name: str, seed: list[float], ty: str, gen: ModuleType) -> list[list[float]]:
    """Draw three ordinary points and explicitly straddle selected regimes."""
    position = int(name in {"evaluate", "refractive_index"})
    result = []
    for factor in (1.00031, 1.0037, 1.019):
        values = seed.copy()
        values[position] *= factor
        result.append(values)
    if name in {"lorentz", "drude_lorentz"}:
        resonance = seed[3] if name == "lorentz" else seed[5]
        result.extend([resonance * (1 + side * 2**-17), *seed[1:]] for side in (-1, 1))
    if name == "tauc_lorentz":
        result.extend([seed[5] * (1 + side * 2**-17), *seed[1:]] for side in (-1, 0, 1))
    if name == "refractive_index":
        result = []
        for index, record in enumerate(gen.ma.MATERIALS):
            lo, hi = record.range_um
            # Round inward: a rounded endpoint may lie outside the f64 stored range.
            lower, upper = gen.to_type(lo, ty), gen.to_type(hi, ty)
            np = gen.np
            dtype = np.float32 if ty == "f32" else np.float64
            if lower <= lo:
                lower = float(np.nextafter(dtype(lower), dtype(hi)))
            if upper >= hi:
                upper = float(np.nextafter(dtype(upper), dtype(lo)))
            result.extend([[index, lower], [index, (lo + hi) / 2], [index, upper]])
    return [
        [int(v) if i == 0 and position else gen.to_type(v, ty) for i, v in enumerate(row)]
        for row in result
    ]


def float_rows(gen: ModuleType, ty: str) -> list[str]:
    """Use all existing oracle modules, rejecting overlap and any relaxed bound."""
    seeds, occupied, bounds = references(ty)
    ordinary, polynomial = gen.FloatFile(ty), importlib.import_module("gen_polynomial_derivatives")
    poly = polynomial.Rows(ty)
    special = {
        name: importlib.import_module(module)
        for name, module in (("tauc_lorentz", "gen_tauc_lorentz"), ("kk_eps1", "gen_kk_table"))
    }
    output = []
    for name, seed in sorted(seeds.items()):
        fresh = []
        for values in candidates(name, seed, ty, gen):
            identity = key(name, values, ty)
            if identity in occupied:
                continue
            occupied.add(identity)
            fresh.append(values)
        if not fresh:
            msg = f"no fresh points for {ty} {name}"
            raise ValueError(msg)
        if name in special:
            module = special[name]
            module.CASES[:] = fresh
            data = module.generate(gen.TYPES[ty][0], str(datetime.now(UTC).date()))
            output.extend(
                line for line in data.splitlines() if not line.startswith(("#", "function"))
            )
        elif name in {"polynomial_derivatives", "formula4_derivatives"}:
            for values in fresh:
                poly.add(name, values)
        else:
            for values in fresh:
                ordinary.row(name, values)
    output.extend(ordinary.finish()[0])
    output.extend(poly.lines()[0])
    retain_bounds(output, bounds, ty)
    names = {row.split("\t")[0] for row in output}
    if len(names) != 42:
        msg = f"expected 42 numerical functions, got {len(names)}: {sorted(names)}"
        raise ValueError(msg)
    return [f"{ty}\t{row}" for row in output]


def retain_bounds(output: list[str], bounds: dict[str, int], ty: str) -> None:
    """Reject any mirror error requiring a wider bound than existing evidence."""
    for i, row in enumerate(output):
        fields = row.split("\t")
        if fields[2] == "-":
            bound = bounds[fields[0]]
            if int(fields[5]) > bound:
                msg = f"fresh mirror exceeds unchanged bound: {ty} {row}"
                raise ValueError(msg)
            fields[5] = str(bound)
            output[i] = "\t".join(fields)


def exact_rows(gen: ModuleType) -> list[str]:
    """Make new parser texts and absent lookup cases using the exact oracle."""
    rows = gen.ExactFile()
    for index in range(3):
        text = gen.yaml_formula(gen.ma.MATERIALS[index], extra=f"# fresh parser case {index}\n")
        rows.add("parse_formula", gen.escape(text), gen.parse_formula_py(text))
        table = gen.yaml_table(
            "nk", [[0.317, 1.417, 0.013], [0.819, 1.519, 0.027]], ref=f'"fresh table {index}"'
        )
        value, error = gen.parse_tabulated_py(table, 2)
        if error:
            raise ValueError(error)
        rows.add("parse_tabulated", f"2,{gen.escape(table)}", value)
        rows.add("material", str(len(gen.ma.MATERIALS) + 17 + index), "none")
        rows.add("find", f"sverif_absent_{index}", "none")
    occupied = {
        tuple(line.split("\t")[:2])
        for line in (ROOT / "tests/fixtures/exact.tsv").read_text().splitlines()
        if not line.startswith(("#", "function"))
    }
    output = []
    for row in rows.rows:
        name, args, error, value, _ = row.split("\t")
        if (name, args) in occupied:
            msg = f"exact overlap: {name} {args}"
            raise ValueError(msg)
        output.append(f"exact\t{name}\t{args}\t{error}\t{value}\t-\t-\t-\t-\t-")
    return output


def main() -> None:
    """Write only complete evidence, or explicit SKIPPED metadata without numerical rows."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=Path)
    parser.add_argument("--output", type=Path, help="authorized destination (default: stdout)")
    parser.add_argument("--require-oracle", action="store_true")
    args = parser.parse_args()
    packages = ("mpmath", "numpy", "scipy")
    missing = [name for name in packages if importlib.util.find_spec(name) is None]
    if missing and args.require_oracle:
        message = f"SKIPPED: missing oracle packages {', '.join(missing)}; no output written\n"
        parser.exit(2, message)
    versions = " ".join(
        f"{name} {importlib.import_module(name).__version__}"
        for name in packages
        if name not in missing
    )
    lines = [
        (
            f"# generator: tools/sverif/fresh_points.py 2.0 {datetime.now(UTC).date()} "
            f"Python {platform.python_version()} {versions}"
        ),
        "# O/S/X: repository oracle definitions; upstream optics code never executed.",
        "# Bounds unchanged from reference rows; inputs compared after IEEE rounding.",
    ]
    if args.upstream_src:
        lines.append("# SKIPPED: upstream execution prohibited by AGENTS.md.")
    if missing:
        lines.append(f"# SKIPPED: missing packages {', '.join(missing)}; no fresh oracle rows.")
    lines.append(COLUMNS)
    if not missing:
        sys.path.insert(0, str(ROOT / "tools/oracle"))
        gen = importlib.import_module("gen_fixtures")
        register(gen)
        for ty in ("f64", "f32"):
            lines.extend(float_rows(gen, ty))
        lines.extend(exact_rows(gen))
    text = "\n".join(lines) + "\n"
    if args.output:
        args.output.write_text(text, encoding="utf-8")
    else:
        sys.stdout.write(text)


if __name__ == "__main__":
    main()
