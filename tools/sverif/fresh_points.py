"""Generate fresh O/S/X evidence to stdout, or --output; never execute upstream optics code."""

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
                fo.FUNCS[name].sig, partial(module.method, name), partial(cd.alternate, name),
                partial(module.scale, name), partial(module.route_x, name),
                outputs=3, alt_tol=1e-30)
    units = importlib.import_module("gen_optical_units")
    for name, argument in zip(units.NAMES, (
        "alpha", "lambda_um", "wavenumber_per_cm", "lambda_um", "frequency_thz"), strict=True):
        fixed = ([("alpha", fo.N), ("lambda", fo.P)] if name == units.NAMES[0]
                 else [(argument, fo.P)])
        fo.FUNCS[name] = fo.Func(
            fo.Sig(fixed), partial(units.method, name),
            partial(units.method, name, None, route="S"), fo.scale_abs,
            partial(units.method, name, None, route="X"), alt_tol=1e-30)


def regime_points(name: str, seed: list[float]) -> list[list[float]]:
    """Representable points on both sides of poles and model thresholds."""
    result = []
    # Three additional points select both sides of a regime and its boundary.
    offset = 2**-17  # Distinct after f32 rounding, including near a pole.
    resonance = None
    if name in {"lorentz", "drude_lorentz"}:
        resonance = seed[3] if name == "lorentz" else seed[5]
    elif name.startswith("sellmeier"):
        resonance = seed[3] ** (0.5 if name == "sellmeier2" else 1)
    elif name.startswith("herzberger"):
        resonance = 0.028**0.5
    elif name.startswith("gas"):
        resonance = seed[3]**-0.5
    elif name.startswith("formula4"):
        resonance = seed[4] ** (seed[5] / 2)
    elif name == "tauc_lorentz":
        resonance = seed[5]
    elif name == "kk_eps1":
        # Move the interior node too, to keep the exact node fresh.
        seed = [*seed[:4], seed[4] * 1.013, *seed[5:]]
        resonance = seed[4]
    if resonance is not None:
        # Irrational poles have no exact representation; sample either side instead.
        sides = (-1, 1, 2) if name.startswith(("herzberger", "gas", "formula4")) else (-1, 0, 1)
        result.extend([resonance * (1 + side * offset), *seed[1:]] for side in sides)
    return result


def special_points(name: str) -> list[list[float]]:
    """Fresh branch, cancellation and table-node inputs."""
    result = []
    offset = 2**-17
    if name == "nk_from_permittivity":
        result.extend([[v, 0.00037] for v in (-31.7, 0.0, 31.7)])
    elif name == "permittivity_from_nk":
        result.extend([[1.731 * (1 + side * offset), 1.731] for side in (-1, 0, 1)])
    elif name == "group_index":
        result.extend([[1.731 * (1 + side * offset), 1.731, 1.0] for side in (-1, 0, 1)])
    elif name == "interpolate_nk":
        # Fresh table: node, interior and upper endpoint, including both n and k.
        table = [0.317, 1.417, 0.013, 0.819, 1.519, 0.027]
        result.extend([[v, *table] for v in (table[0], (table[0] + table[3])/2, table[3])])
    return result


def candidates(name: str, seed: list[float], ty: str, gen: ModuleType) -> list[list[float]]:
    """Draw three ordinary points and explicitly straddle selected regimes."""
    position = int(name in {"evaluate", "refractive_index"})
    result = [[*seed[:position], seed[position] * factor, *seed[position + 1:]]
              for factor in (1.00031, 1.0037, 1.019)]
    result.extend(regime_points(name, seed))
    result.extend(special_points(name))
    if name == "refractive_index":
        result = []
        for index, record in enumerate(gen.ma.MATERIALS):
            lo, hi = record.range_um
            # Round inward: a rounded endpoint may lie outside the f64 stored range.
            dtype = gen.np.float32 if ty == "f32" else gen.np.float64
            lower = float(gen.np.nextafter(dtype(lo), dtype(hi)))
            upper = float(gen.np.nextafter(dtype(hi), dtype(lo)))
            result.extend([[index, lower], [index, (lo + hi) / 2], [index, upper]])
    return [[int(v) if i == 0 and position else gen.to_type(v, ty)
             for i, v in enumerate(row)] for row in result]


def float_rows(gen: ModuleType, ty: str) -> list[str]:
    """Use all existing oracle modules, rejecting overlap and any relaxed bound."""
    seeds, occupied, bounds = references(ty)
    ordinary = gen.FloatFile(ty)
    # Published coefficients stay f64; only the wavelength is rounded to the caller type.
    material = gen.FloatFile("f64")
    poly = importlib.import_module("gen_polynomial_derivatives").Rows(ty)
    output = []
    for name, seed in sorted(seeds.items()):
        fresh = []
        for values in candidates(name, seed, ty, gen):
            identity = key(name, values, ty)
            if identity in occupied:
                continue
            occupied.add(identity)
            fresh.append(values)
        assert len(fresh) >= 3, f"too few fresh points: {ty} {name}"
        if name in {"tauc_lorentz", "kk_eps1"}:
            module = importlib.import_module(
                "gen_tauc_lorentz" if name == "tauc_lorentz" else "gen_kk_table")
            module.CASES[:] = fresh
            data = module.generate(gen.TYPES[ty][0], str(datetime.now(UTC).date()))
            output.extend(line for line in data.splitlines()
                          if not line.startswith(("#", "function")))
        else:
            add = (material.row if name == "refractive_index" else
                   poly.add if name in {"polynomial_derivatives", "formula4_derivatives"}
                   else ordinary.row)
            for values in fresh:
                add(name, values)
    output.extend(ordinary.finish()[0])
    output.extend(poly.lines()[0])
    output.extend(material.finish()[0])
    for i, row in enumerate(output):
        fields = row.split("\t")
        if fields[2] == "-":
            bound = bounds[fields[0]]
            assert int(fields[5]) <= bound, f"fresh mirror exceeds unchanged bound: {ty} {row}"
            fields[5] = str(bound)
            output[i] = "\t".join(fields)
    assert len({row.split("\t")[0] for row in output}) == 42
    return [f"{ty}\t{row}" for row in output]


def exact_rows(gen: ModuleType) -> list[str]:
    """Make new parser texts and absent lookup cases using the exact oracle."""
    rows = gen.ExactFile()
    for index in range(3):
        text = gen.yaml_formula(gen.ma.MATERIALS[index], extra=f"# fresh parser case {index}\n")
        rows.add("parse_formula", gen.escape(text), gen.parse_formula_py(text))
        kind = ("nk", "n", "nk")[index]
        values = [[0.317, 1.417, 0.013], [0.819, 1.519, 0.027]]
        if kind != "nk":
            column = 1 if kind == "n" else 2
            values = [[row[0], row[column]] for row in values]
        table = gen.yaml_table(kind, values, ref=f'"fresh table {index}"')
        value, error = gen.parse_tabulated_py(table, 2)
        assert error is None, error
        rows.add("parse_tabulated", f"2,{gen.escape(table)}", value)
        rows.add("material", str(len(gen.ma.MATERIALS) + 17 + index), "none")
        rows.add("find", f"sverif_absent_{index}", "none")
    return ["exact\t" + "\t".join(row.split("\t")[:4]) + "\t-\t-\t-\t-\t-" for row in rows.rows]


def main() -> None:
    """Write only complete evidence, or explicit SKIPPED metadata without numerical rows."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, help="authorized destination (default: stdout)")
    parser.add_argument("--require-oracle", action="store_true")
    args = parser.parse_args()
    packages = ("mpmath", "numpy", "scipy")
    missing = [name for name in packages if importlib.util.find_spec(name) is None]
    if missing and args.require_oracle:
        message = f"SKIPPED: missing oracle packages {', '.join(missing)}; no output written\n"
        parser.exit(2, message)
    versions = " ".join(f"{name} {importlib.import_module(name).__version__}"
                        for name in packages if name not in missing)
    lines = [
        (f"# generator: tools/sverif/fresh_points.py 2.0 {datetime.now(UTC).date()} "
         f"Python {platform.python_version()} {versions}"),
        "# O/S/X: repository oracle definitions; upstream optics code never executed.",
        "# Bounds unchanged from reference rows; inputs compared after IEEE rounding.",
    ]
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
