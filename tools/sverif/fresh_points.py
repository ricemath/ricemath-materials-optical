"""Generate independent fresh release points; never substitute fixture outputs for an oracle."""
from __future__ import annotations

import argparse
import importlib
import importlib.util
import sys
from datetime import UTC, datetime
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def main() -> None:
    """Use the repository oracle when its optional numerical environment is available."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=Path)
    args = parser.parse_args()
    missing = [name for name in ("mpmath", "numpy", "scipy")
               if importlib.util.find_spec(name) is None]
    dest = ROOT / "tests/sverif/generated/fresh_points.tsv"
    dest.parent.mkdir(parents=True, exist_ok=True)
    version = "unavailable" if missing else importlib.import_module("mpmath").__version__
    lines = [(f"# generator: tools/sverif/fresh_points.py {datetime.now(UTC).date()} "
             f"mpmath {version} upstream none"),
             "# upstream code is not executed: AGENTS.md source restriction."]
    if args.upstream_src:
        lines.append("# SKIPPED: upstream execution prohibited by AGENTS.md.")
    if missing:
        lines.append(f"# SKIPPED: missing packages {', '.join(missing)}; no fresh oracle rows.")
    lines.append("type\tfunction\targs\terror\to\tscale\tk\tx\tmono\tgroup")
    if not missing:
        sys.path.insert(0, str(ROOT / "tools/oracle"))
        gen = importlib.import_module("gen_fixtures")
        for ty, filename in (("f64", "values.tsv"), ("f32", "values_f32.tsv")):
            seeds: dict[str, list[float]] = {}
            occupied = set()
            for line in (ROOT / "tests/fixtures" / filename).read_text().splitlines():
                if line.startswith(("#", "function")):
                    continue
                fields = line.split("\t")
                values = [float(v) for v in fields[1].split(",")]
                occupied.add((fields[0], tuple(values)))
                if fields[2] == "-":
                    seeds.setdefault(fields[0], values)
            rows = gen.FloatFile(ty)
            for name, seed in seeds.items():
                position = int(name in {"evaluate", "refractive_index"})
                for factor in (1.00031, 1.0037, 1.019):
                    values = seed.copy()
                    values[position] = gen.to_type(values[position] * factor, ty)
                    assert (name, tuple(values)) not in occupied
                    rows.row(name, values)
            data, _, _ = rows.finish()
            lines.extend(f"{ty}\t{line}" for line in data)
    dest.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
