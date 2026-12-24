"""Generate 50-digit uncertainty references from the specification formulas.

No Rust source or Rust derivative is read. Values are test numbers or the existing
13 material records. Run with python3 -I tools/oracle/uncertain_reference.py.
"""

import platform
import sys
from importlib import import_module
from pathlib import Path
from typing import Any, TypeAlias

mp: Any = import_module("mpmath")
Mpf: TypeAlias = Any
ROOT = Path(__file__).resolve().parents[2]


def evaluate(name: str, x: list[Mpf]) -> list[Mpf]:
    """Specification equations, with numerical high-precision differentiation outside."""
    if name == "conrady":
        wave, a, b, c = x
        return [a + b / wave + c / wave ** mp.mpf("3.5")]
    if name == "conrady_derivatives":
        wave, a, b, c = x

        def f(w: Mpf) -> Mpf:
            return a + b / w + c / w ** mp.mpf("3.5")

        return [f(wave), mp.diff(f, wave), mp.diff(f, wave, 2)]
    simple = {
        "group_index": lambda: [x[1] - x[0] * x[2]],
        "group_velocity_dispersion": lambda: [
            x[0] ** 3 * x[1] * 10**9 / (2 * mp.pi * mp.mpf("299.792458") ** 2)
        ],
        "dispersion_parameter": lambda: [-x[0] * x[1] * 10**6 / mp.mpf("299.792458")],
        "abbe_number": lambda: [(x[0] - 1) / (x[1] - x[2])],
        "permittivity_from_nk": lambda: [x[0] ** 2 - x[1] ** 2, 2 * x[0] * x[1]],
        "nk_from_permittivity": lambda: [
            mp.re(mp.sqrt(mp.mpc(x[0], x[1]))),
            mp.im(mp.sqrt(mp.mpc(x[0], x[1]))),
        ],
        "absorption_coefficient": lambda: [4 * mp.pi * x[0] / x[1]],
        "extinction_coefficient": lambda: [x[0] * x[1] / (4 * mp.pi)],
        "drude": lambda: complex_drude(x),
    }
    if name in simple:
        return simple[name]()
    if name == "tauc_lorentz":
        oracle = import_module("gen_tauc_lorentz")
        return oracle.closed(x)[0]
    if name.startswith("refractive_index:"):
        return material_value(name, x)
    hc = mp.mpf("6.62607015e-34") * 299792458 / mp.mpf("1.602176634e-19") * 10**6
    constant = (
        hc
        if name in ("photon_energy_ev", "wavelength_um")
        else (mp.mpf(10000) if "wavenumber" in name else mp.mpf("299.792458"))
    )
    return [constant / x[0]]


def complex_drude(x: list[Mpf]) -> list[Mpf]:
    """Evaluate the complex Drude equation from the oscillator specification."""
    w, eps, p, gamma = x
    z = eps - p * p / (w * (w + mp.j * gamma))
    return [z.real, z.imag]


def material_value(name: str, x: list[Mpf]) -> list[Mpf]:
    """Evaluate the fixed record from the existing oracle material table."""
    material = import_module("materials").MATERIALS[int(name.split(":")[1])]
    c = [mp.mpf(v) for v in material.coefficients]
    wave = x[0]
    terms = list(zip(c[1::2], c[2::2], strict=True))
    if material.formula == 6:
        return [1 + c[0] + sum(b / (r - 1 / wave**2) for b, r in terms)]
    return [
        mp.sqrt(
            1
            + c[0]
            + sum(
                b * wave**2 / (wave**2 - (r * r if material.formula == 1 else r))
                for b, r in terms
            )
        )
    ]


def cases() -> list[tuple[str, list[float]]]:
    """Return normal points and both sides of each accepted implementation seam."""
    rows = [
        ("conrady", [0.8, 1.5, 0.01, 0.001]),
        ("conrady_derivatives", [0.8, 1.5, 0.01, 0.001]),
        ("group_index", [0.8, 1.5, -0.1]),
        ("group_velocity_dispersion", [0.8, 0.01]),
        ("dispersion_parameter", [0.8, 0.01]),
        ("abbe_number", [1.5, 1.6, 1.4]),
        ("permittivity_from_nk", [1.5, 0.1]),
        ("nk_from_permittivity", [-4.0, 0.5]),
        ("nk_from_permittivity", [0.0, 2.0]),
        ("nk_from_permittivity", [2.0, 0.5]),
        ("absorption_coefficient", [0.1, 0.8]),
        ("extinction_coefficient", [0.1, 0.8]),
    ]
    rows += [
        (n, [0.8])
        for n in (
            "photon_energy_ev",
            "wavelength_um",
            "wavenumber_per_cm",
            "wavelength_from_wavenumber_um",
            "frequency_thz",
            "wavelength_from_frequency_um",
        )
    ]
    rows += [
        ("conrady_derivatives", [1.0, 1.5, b, c])
        for b, c in ((0.0, 0.001), (0.01, 0.0), (-0.00001, 0.001), (0.00001, 0.001))
    ]
    rows += [("drude", [w, 1.5, 2.0, 1.0]) for w in (0.999, 1.0, 1.001, 2.0)]
    rows += [
        ("tauc_lorentz", [e, 1.5, a, 3.0, 0.5, 1.0])
        for e, a in ((0.999, 2.0), (1.0, 2.0), (1.001, 2.0), (2.0, 2.0), (2.0, 0.0))
    ]
    materials = import_module("materials").MATERIALS
    rows += [
        (f"refractive_index:{i}", [max(0.55, m.range_um[0])])
        for i, m in enumerate(materials)
    ]
    return rows


def main() -> None:
    """Write reproducible TSV rows, including full covariance and every partial."""
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    lines = [
        (
            f"# uncertain_reference.py v1; mpmath {mp.__version__}; "
            f"Python {platform.python_version()}; 50 dps"
        ),
        (
            "# Relative tolerance 1e-9; absolute floor 1e-13 for a zero derivative; "
            "std_dev in input units."
        ),
        "# _u uses independent inputs; _propagate uses off-diagonal correlation 0.25.",
        "function\tmaterial\targs\tstd_dev\tcomponent\tvalue\tgradient\tsigma\ttolerance",
    ]
    with mp.workdps(50):
        for name, raw in cases():
            x = [mp.mpf(v) for v in raw]
            u = [mp.mpf("0.0001") for _ in x]
            output = evaluate(name, x)
            for component, value in enumerate(output):
                gradient = [
                    mp.diff(
                        lambda t, i=i, x=x, name=name, component=component: (
                            evaluate(
                                name, [t if k == i else v for k, v in enumerate(x)]
                            )[component]
                        ),
                        nominal,
                    )
                    for i, nominal in enumerate(x)
                ]
                for suffix, rho in (("u", mp.mpf(0)), ("propagate", mp.mpf("0.25"))):
                    variance = sum(
                        g * h * s * t * (1 if i == j else rho)
                        for i, (g, s) in enumerate(zip(gradient, u, strict=True))
                        for j, (h, t) in enumerate(zip(gradient, u, strict=True))
                    )
                    base, _, index = name.partition(":")
                    lines.append(
                        "\t".join(
                            (
                                f"{base}_{suffix}",
                                index or "0",
                                ",".join(map(str, raw)),
                                ",".join(mp.nstr(v, 30) for v in u),
                                str(component),
                                mp.nstr(value, 30),
                                ",".join(mp.nstr(v, 30) for v in gradient),
                                mp.nstr(mp.sqrt(variance), 30),
                                "1e-9",
                            )
                        )
                    )
    target = ROOT / "tests/data/uncertain_reference.tsv"
    target.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
