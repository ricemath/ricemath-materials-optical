"""Generate the uncertainty inventory and seam calculations from repository sources."""

import platform
import re
import sys
from importlib import import_module
from pathlib import Path
from typing import Any, TypeAlias

mp = import_module("mpmath")
ROOT = Path(__file__).resolve().parents[2]
# mpmath has no type stubs in the oracle environment.
Mpf: TypeAlias = Any

# Input rules and branches read directly from the named Rust implementation files.
LIMITS = {
    "cauchy::conrady": (
        "lambda P; a,b,c F; computed n > 0",
        "Smooth on valid domain; n=0 rejected; lambda=0 excluded",
    ),
    "cauchy::conrady_derivatives": (
        "conrady limits; all three outputs finite",
        "Same domain as conrady; b=0 and c=0 skip derivative terms: F",
    ),
    "derived::group_index": ("lambda,n P; dn_dlambda F", "None inside domain"),
    "derived::group_velocity_dispersion": ("lambda P; d2n_dlambda2 F", "None inside domain"),
    "derived::dispersion_parameter": ("lambda P; d2n_dlambda2 F", "None inside domain"),
    "derived::abbe_number": ("n_d,n_f,n_c P; n_f != n_c", "n_f=n_c: excluded pole; see B"),
    "optical::nk_from_permittivity": (
        "eps.re F; eps.im N",
        "eps.re=0: A; eps=(0,0): singular boundary A0",
    ),
    "optical::permittivity_from_nk": (
        "n,k N",
        "None inside domain; n=k is smooth (factored difference)",
    ),
    "optical::absorption_coefficient": ("k N; lambda P", "None inside domain"),
    "optical::extinction_coefficient": ("alpha N; lambda P", "None inside domain"),
    "optical::photon_energy_ev": ("lambda_um P", "None inside domain"),
    "optical::wavelength_um": ("energy_ev P", "None inside domain"),
    "optical::wavenumber_per_cm": ("lambda_um P", "None inside domain"),
    "optical::wavelength_from_wavenumber_um": ("wavenumber_per_cm P", "None inside domain"),
    "optical::frequency_thz": ("lambda_um P", "None inside domain"),
    "optical::wavelength_from_frequency_um": ("frequency_thz P", "None inside domain"),
    "oscillator::drude": (
        "omega P; eps_inf F; omega_p,gamma N",
        "Smith division at omega=gamma: C; omega=0 excluded",
    ),
    "oscillator::tauc_lorentz": (
        "energy,e0,c P; eps_inf F; a,eg N; c < 2 e0",
        "energy=eg: D; a=0: D0; domain ends at c=2 e0",
    ),
    "materials::refractive_index": (
        (
            "lambda_um F within inclusive material.range_um; "
            "<=17 coefficients; formula 1..9; model rules"
        ),
        "Range ends: E; fixed record selects one formula; no table-row switching",
    ),
}

INTRO = """# Functions and uncertain inputs

This inventory describes the existing plain Rust API. It does not add uncertainty
support. A function is in scope when it accepts real scalar inputs and returns a
number or a small record of numbers. A complex input counts as two real inputs.
A material record is fixed metadata; only its wavelength is an uncertain input.
Arrays and slices are excluded, including fixed coefficient arrays. A derivative
record returned by a scalar-input function remains in scope. Root re-exports are
the same functions and do not create extra rows. The C declarations and both Rust
precisions are separately pinned by `tests/plain_api_unchanged.rs`.

P means finite and strictly positive; N means finite and nonnegative; F means
finite. All model outputs must be finite in the requested precision. Unless a
row states otherwise, an invalid input returns `InvalidInput`, and an undefined,
nonpositive index or overflowing result returns `NoValue`. These errors are
boundaries, not numeric values to propagate through. No function clamps a valid
scalar input. Rounding boundaries of IEEE arithmetic are not formula seams.

| Function | Scope | Input limits | Seams | Source |
|---|---|---|---|---|
"""

METHOD = """
## Seam measurements

The following calculations use mpmath at **50 decimal digits**, from the formulas
and branches in the source links above. They use test numbers, not material data.
Regenerate with `python3 -I tools/oracle/gen_uncertainty_scope.py`. The Python and
mpmath versions are recorded below. No optics package is used.

The signed step is right limit minus left limit. Slopes are derivatives with
respect to the crossing variable, with other inputs held fixed; pairs mean
(real, imaginary). Analytic common limits are used where they exist. At the
Tauc-Lorentz gap, samples at gap +/- 1e-20 approach the common limit, with a
residual of order h log(h) in the slopes; displayed digits are limited accordingly.

For illustration, take an expected **output std_dev of 0.001** in each displayed
component (dimensionless n, k or permittivity). For a derivative record at a
wavelength in um, use 0.001, 0.001/um and 0.001/um^2 for its three components.
The corner threshold in the corresponding output unit is then
0.00001. By the requested rule, a finite step of at most this threshold is called
**corner**, including a smooth implementation seam; a larger step is a **jump**.
This is a stated example, not a universal uncertainty estimate. A caller must
compare the step with its own propagated output std_dev. At singular boundaries
there is no finite step or two-sided slope and linear propagation is unsuitable.

| Seam / test inputs | Left value | Right value | Step | Left slope | Right slope | Result |
|---|---|---|---|---|---|---|
"""

AFTER = """
A0: At eps.im=0, the root changes from (0,sqrt(-eps.re)) to
(sqrt(eps.re),0) at the origin. Both limits are (0,0), so the value
step is zero (corner by the stated rule); the respective nonzero-component slopes
diverge as -1/(2 sqrt(-eps.re)) and 1/(2 sqrt(eps.re)). There is no finite
linearization at the origin. For eps.im>0 the A seam is smooth; its slope is
(1/(2 sqrt(2 eps.im)), -1/(2 sqrt(2 eps.im))). Along eps.im=0 away from
the origin there is only a one-sided input domain in eps.im.

B: With n_d=1.5, n_c=1.5 and crossing n_f=1.5, the Abbe number is
0.5/(n_f-1.5). Its limits are -infinity and +infinity, and both slopes tend
to -infinity. This is an excluded pole (unbounded jump), not a finite corner.
If n_d=1 exactly, the punctured value is zero, but the call at the pole still
returns NoValue. The uncertainty support must retain that domain restriction.

D0: At a=0 the Tauc-Lorentz code returns eps_inf directly. For fixed
energy=2, eps_inf=1.5, e0=3, c=0.5, eg=1, the right limit and derivative
are measured below. There is no negative-a domain, hence no left slope. The
right-limit value step from the endpoint value is zero (corner by the rule).
At eg=0 the nonnegative-gap boundary is likewise one-sided. At c=2 e0 the
function rejects the input; neither an accepted value beyond the boundary nor a
two-sided step exists. No clamp or accepted regime lies beyond it.

E: A material wavelength is accepted at both range endpoints and rejected outside.
Within that interval the selected formula applies without a table change. Value
and slope at an endpoint depend on the supplied record and that formula; there
is no numeric outside value, step or outside slope. The real-index domain cuts
of conrady and conrady_derivatives (n<=0), and all nonfinite-result cuts, have
the same error-boundary status. They must not be assigned a made-up outside value.
The f32 material path evaluates published f64 coefficients in f64 and rounds once.

## Release notes

The plain API is unchanged. This table records limits and seams for later work.
"""


def exclusion(module: str, name: str) -> str:
    """Name why a non-scalar entry is outside this pilot."""
    if name.endswith(("_u", "_propagate")) or module == "uncertain":
        return "uncertainty API (does not add a plain function)"
    if module in ("Float", "Complex"):
        return "numeric helper"
    if module == "batch":
        return "batch/SIMD helper" if "batch_" in name else "batch arrays"
    if module == "loader":
        return "text parser / caller buffer"
    if module == "materials":
        return "exact integer lookup" if name == "material" else "exact name lookup"
    return "array or slice input"


def inventory() -> str:
    """Read public free/inherent functions, Float methods, and exported batch metadata."""
    rows = {}
    paths = [*sorted((ROOT / "src").glob("*.rs")), ROOT / "src/batch/dispatch.rs"]
    for path in paths:
        module = path.stem
        source = path.read_text(encoding="utf-8")
        pattern = r"^\s*pub (?:const )?fn (\w+)"
        if module == "float":
            module, source = "Float", source.split("macro_rules!")[0]
            pattern = r"^\s*fn (\w+)"
        if module == "complex":
            module = "Complex"
        if module == "dispatch":
            module = "batch"
        for match in re.finditer(pattern, source, re.MULTILINE):
            key = f"{module}::{match[1]}"
            line = source[: match.start()].count("\n") + 1
            # Whitespace in the expression may include the preceding newline.
            line += match[0].count("\n")
            if key in rows:
                continue
            if key in LIMITS:
                limits, seams = LIMITS[key]
                scope = "In scope"
            else:
                reason = exclusion(module, match[1])
                scope, limits, seams = f"Out: {reason}", "—", "—"
            rows[key] = (
                f"| `{key}` | {scope} | {limits} | {seams} | "
                f"[{path.name}:{line}](../{path.relative_to(ROOT)}#L{line}) |"
            )
    return "\n".join(rows[key] for key in sorted(rows)) + "\n"


def display(value: Mpf) -> str:
    """Format an arbitrary-precision scalar or complex value without binary conversion."""
    if isinstance(value, tuple):
        return "(" + ", ".join(display(v) for v in value) + ")"
    if isinstance(value, mp.mpc):
        return f"({mp.nstr(value.real, 12)}, {mp.nstr(value.imag, 12)})"
    return mp.nstr(value, 12)


def tauc(energy: Mpf, amplitude: Mpf) -> Mpf:
    """Evaluate the existing closed-form oracle at fixed test-number parameters."""
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    oracle = import_module("gen_tauc_lorentz")
    return mp.mpc(
        *oracle.closed([energy, mp.mpf("1.5"), amplitude, mp.mpf(3), mp.mpf("0.5"), mp.mpf(1)])[0]
    )


def conrady_seams() -> str:
    """Measure the zero-coefficient skip branches of the returned derivative record."""
    lam, a = mp.mpf(1), mp.mpf("1.5")
    rows = []
    for coefficient, b, c in (("b", mp.mpf(0), mp.mpf("0.001")), ("c", mp.mpf("0.01"), mp.mpf(0))):
        value = (
            a + b / lam + c / lam ** mp.mpf("3.5"),
            -b / lam**2 - mp.mpf("3.5") * c / lam ** mp.mpf("4.5"),
            2 * b / lam**3 + mp.mpf("15.75") * c / lam ** mp.mpf("5.5"),
        )
        power = mp.mpf(-1) if coefficient == "b" else mp.mpf("-3.5")
        slope = (lam**power, power * lam ** (power - 1), power * (power - 1) * lam ** (power - 2))
        step = tuple(v - v for v in value)
        rows.append(
            f"| F: conrady_derivatives {coefficient}=0; lambda=1, a=1.5, b={b}, c={c} | "
            f"{display(value)} | {display(value)} | {display(step)} | "
            f"{display(slope)} | {display(slope)} | corner (smooth coefficient limit) |"
        )
    return "\n".join(rows) + "\n"


def measurements() -> str:
    """Compute the finite seam values and both slopes independently of the Rust crate."""
    h = mp.mpf("1e-20")

    # The two stable branches used by nk_from_permittivity, at eps.im = 2.
    def root_right(x: Mpf) -> Mpf:
        n = mp.sqrt((mp.hypot(x, 2) + x) / 2)
        return mp.mpc(n, 1 / n)

    def root_left(x: Mpf) -> Mpf:
        k = mp.sqrt((mp.hypot(x, 2) - x) / 2)
        return mp.mpc(1 / k, k)

    def drude_left(x: Mpf) -> Mpf:
        r = x / 1
        return mp.mpc("1.5") - (4 / x) * mp.mpc(r, -1) / (x * r + 1)

    def drude_right(x: Mpf) -> Mpf:
        r = 1 / x
        return mp.mpc("1.5") - (4 / x) * mp.mpc(1, -r) / (x + r)

    rows = []
    for name, left, right, at in (
        ("A: eps.re=0, eps.im=2", root_left, root_right, mp.mpf(0)),
        ("C: omega=gamma=1, eps_inf=1.5, omega_p=2", drude_left, drude_right, mp.mpf(1)),
    ):
        lv, rv = left(at), right(at)
        rows.append(
            f"| {name} | {display(lv)} | {display(rv)} | {display(rv - lv)} | "
            f"{display(mp.diff(left, at))} | {display(mp.diff(right, at))} | corner (smooth) |"
        )
    left, right = 1 - h, 1 + h
    lv, rv = tauc(left, mp.mpf(2)), tauc(right, mp.mpf(2))
    dl = display(mp.diff(lambda e: tauc(e, mp.mpf(2)), left))
    dr = display(mp.diff(lambda e: tauc(e, mp.mpf(2)), right))
    rows.append(
        "| D: energy=eg=1; eps_inf=1.5, a=2, e0=3, c=0.5 | "
        f"{display(lv)} | {display(rv)} | limit (0,0); sample {display(rv - lv)} | "
        f"{dl} | {dr} | corner (C1; second derivative singular) |"
    )
    slope = tauc(mp.mpf(2), mp.mpf(1)) - mp.mpc("1.5")
    rows.append(
        "| D0: a=0, energy=2 | (1.5,0) endpoint | (1.5,0) limit | (0,0) | "
        f"outside domain | {display(slope)} | one-sided corner |"
    )
    return "\n".join(rows) + "\n" + conrady_seams()


if __name__ == "__main__":
    with mp.workdps(50):
        text = INTRO + inventory() + METHOD + measurements() + AFTER
    text += (
        f"\nGenerator environment: mpmath {mp.__version__}; "
        f"Python {platform.python_version()}; precision 50 decimal digits.\n"
    )
    # Reuse the repository's exact page frame without duplicating it in the generator.
    sys_module = import_module("sys")
    sys_module.path.insert(0, str(ROOT / "tools"))
    pages = import_module("check_pages")
    text = text.replace("\n\nThis inventory", "\n\n" + pages.LANGUAGES + "\n\nThis inventory", 1)
    reference = pages.parse_functions(
        (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    )
    text += "\n## Function meanings\n\nThe names above refer to these plain operations.\n\n"
    for name in pages.crate_functions(ROOT):
        text += f"### {name}\n\n**In plain words:** {reference[name]}\n\n"
    (ROOT / "docs/uncertainty-scope.md").write_text(
        text + "\n" + pages.FOOTER + "\n", encoding="utf-8"
    )
