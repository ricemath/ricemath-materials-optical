# Copyright (c) 2026 Kevin J. Rice
"""C ABI layouts and export order; environment or repository library discovery."""

import ctypes as ct
import os
import sys
from pathlib import Path

PREFIX = "rm_materialsoptical_"


class LibraryNotFoundError(OSError):
    """The environment path or repository release library is missing."""


_BASE = {
    n: getattr(ct, t)
    for n, t in zip("iuldq", ["c_int32", "c_uint32", "c_size_t", "c_double", "c_uint64"], strict=True)
}
_BASE.update({"f": ct.c_char * 32, "p": ct.POINTER(ct.c_uint8), "r": ct.c_char * 128})


def _layout(name: str, spec: str, types: dict) -> type:
    fields = [(n, types[k]) for n, k in (field.split(":") for field in spec.split())]
    return type(name, (ct.Structure,), {"_fields_": fields})


ErrorDetail = _layout(
    "ErrorDetail",
    "code:i set:u expected:q found:q index:q expected_value:d found_value:d field:f reason:r",
    _BASE,
)
STRUCTS = {}
for suffix, real in (("", ct.c_double), ("_f32", ct.c_float)):
    types = _BASE | dict(zip("vacb", (real, real * 2, real * 17, ct.c_uint8), strict=True))
    STRUCTS["complex" + suffix] = _layout("Complex" + suffix, "re:v im:v", types)
    STRUCTS["formula" + suffix] = _layout(
        "FormulaEntry" + suffix,
        "formula:b range_um:a coefficients:c count:l references:p references_len:l",
        types,
    )
Material = _layout(
    "Material",
    "name:p name_len:l formula:b coefficients:c coefficients_len:l "
    "range_um:a references:p references_len:l",
    types | {"a": ct.c_double * 2, "c": ct.POINTER(ct.c_double)},
)
OptionalMaterial = _layout("OptionalMaterial", "value:v present:i", _BASE | {"v": Material})
_KIND_NAMES = "real len rows2 rows4 arr4 arr6 out out3 complex value_complex text formula "
_KIND_NAMES += "buffer written rows3 arr17 byte values material optional_material"
_KIND_NAMES = dict(zip("rl24ABoDcztfbw3CuvmM", _KIND_NAMES.split(), strict=True))
PROTOTYPES = []
for _row in (
    """
brendel_bormann omega,omega_p,f0,gamma0,oscillators rrrr4lc;cauchy lambda,a,terms rr2lo
conrady lambda,a,b,c rrrro;herzberger lambda,c rBo;cauchy_derivatives lambda,a,terms rr2lD
conrady_derivatives lambda,a,b,c rrrrD;herzberger_derivatives lambda,c rBD
group_index lambda,n,dn_dlambda rrro;group_velocity_dispersion lambda,d2n_dlambda2 rro
dispersion_parameter lambda,d2n_dlambda2 rro;abbe_number n_d,n_f,n_c rrro;gas lambda,a,terms rr2lo
retro lambda,c rAo;exotic lambda,c rBo;gas_derivatives lambda,a,terms rr2lD
retro_derivatives lambda,c rAD;exotic_derivatives lambda,c rBD;parse_formula text tlf
parse_tabulated text,out tlblw;nk_from_permittivity eps zc;permittivity_from_nk n,k rrc
absorption_coefficient k,lambda rro;photon_energy_ev lambda_um ro;wavelength_um energy_ev ro
extinction_coefficient alpha,lambda rro;wavenumber_per_cm lambda_um ro
wavelength_from_wavenumber_um wavenumber_per_cm ro;frequency_thz lambda_um ro
wavelength_from_frequency_um frequency_thz ro;drude omega,eps_inf,omega_p,gamma rrrrc
tauc_lorentz energy,eps_inf,a,e0,c,eg rrrrrrc;lorentz omega,eps_inf,oscillators rr3lc
drude_lorentz omega,omega_p,f0,gamma0,oscillators rrrr3lc;polynomial lambda,a,terms rr2lo
polynomial_derivatives lambda,a,terms rr2lD;sellmeier lambda,a,terms rr2lo
sellmeier2 lambda,a,terms rr2lo;sellmeier_derivatives lambda,a,terms rr2lD;formula4 lambda,c rCo
formula4_derivatives lambda,c rCD;evaluate formula,coefficients,lambda uvlro;material  lM
find name tlM;refractive_index material,lambda_um mro;interpolate_nk lambda,table r3lc
kk_eps1 energy,eps_inf,table rr2lo
""".replace("\n", ";")
    .strip(";")
    .split(";")
):
    _name, _params, _codes = _row.split()
    _inputs = iter(_params.split(","))
    _fields = []
    for _code in _codes:
        _kind = _KIND_NAMES[_code]
        _param = (
            "length"
            if _kind == "len"
            else "out"
            if _kind in ("out", "out3", "complex", "formula", "written", "optional_material")
            else next(_inputs)
        )
        _fields.append(_param + ":" + _kind)
    PROTOTYPES.append((_name, ",".join(_fields)))
FIXED = (
    ("error_kind", [ct.c_int32], ct.c_int32),
    ("error_kind_name", [ct.c_int32], ct.c_char_p),
    ("version", [], ct.c_char_p),
)


def kinds(suffix: str) -> dict:
    """Resolve C argument kinds at the selected precision."""
    real = ct.c_float if suffix else ct.c_double
    result = {"real": real, "len": ct.c_size_t, "byte": ct.c_uint8, "text": ct.c_char_p}
    result["value_complex"] = STRUCTS["complex" + suffix]
    targets = {"written": ct.c_size_t, "out": real, "values": real, "material": Material}
    targets.update({"optional_material": OptionalMaterial})
    targets.update({n: STRUCTS[n + suffix] for n in ("complex", "formula")})
    names = ["rows2", "rows3", "rows4", "arr4", "arr6", "arr17", "out3", "buffer"]
    targets.update({n: real * z for n, z in zip(names, (2, 3, 4, 4, 6, 17, 3, 3), strict=True)})
    return result | {n: ct.POINTER(t) for n, t in targets.items()}


def load() -> ct.CDLL:
    """Load an explicit environment path or the repository release build."""
    ext = {"darwin": "dylib", "win32": "dll"}.get(sys.platform, "so")
    default = (
        Path(__file__).resolve().parents[2]
        / "target/release"
        / ("libricemath_materials_optical_capi." + ext)
    )
    configured = os.environ.get("RICEMATH_MATERIALS_OPTICAL_LIB")
    path = Path(configured) if configured else default
    if not path.is_file():
        message = f"RICEMATH_MATERIALS_OPTICAL_LIB={configured!r}; repository library={default}"
        raise LibraryNotFoundError(message)
    lib = ct.CDLL(str(path.resolve()))
    for name, params in PROTOTYPES:
        for suffix in ("", "_f32"):
            fn, types = getattr(lib, PREFIX + name + suffix), kinds(suffix)
            fn.argtypes = [types[p.split(":")[1]] for p in params.split(",")] + [
                ct.POINTER(ErrorDetail),
            ]
            fn.restype = ct.c_int32
    for name, args, result in FIXED:
        fn = getattr(lib, PREFIX + name)
        fn.argtypes, fn.restype = args, result
    return lib


LIB = load()
