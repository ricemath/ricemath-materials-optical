# Copyright (c) 2026 Kevin J. Rice
"""C ABI layouts and export order; environment or repository library discovery."""

import ctypes as ct
import importlib.util
import os
import sys
from pathlib import Path

PREFIX = "rm_materialsoptical_"


class LibraryNotFoundError(OSError):
    """Library missing."""


_BASE = {
    "i": ct.c_int32,
    "u": ct.c_uint32,
    "l": ct.c_size_t,
    "d": ct.c_double,
    "q": ct.c_uint64,
}
_BASE.update({"f": ct.c_char * 32, "p": ct.POINTER(ct.c_uint8), "r": ct.c_char * 128})


def _layout(name: str, spec: str, types: dict) -> type:
    fields = [(n, types[k]) for n, k in (field.split(":") for field in spec.split())]
    return type(name, (ct.Structure,), {"_fields_": fields})


class ErrorDetail(ct.Structure):
    """C ABI layout of the error detail, in the order of the C struct."""

    _fields_ = [
        ("code", ct.c_int32),
        ("set", ct.c_uint32),
        ("expected", ct.c_uint64),
        ("found", ct.c_uint64),
        ("index", ct.c_uint64),
        ("expected_value", ct.c_double),
        ("found_value", ct.c_double),
        ("field", ct.c_char * 32),
        ("reason", ct.c_char * 128),
    ]
    code: int
    set: int
    expected: int
    found: int
    index: int
    expected_value: float
    found_value: float
    field: bytes
    reason: bytes


STRUCTS = {}
for suffix, real in (("", ct.c_double), ("_f32", ct.c_float)):
    types = _BASE | dict(zip("vacb", (real, real * 2, real * 17, ct.c_uint8), strict=True))
    STRUCTS["complex" + suffix] = _layout("Complex" + suffix, "re:v im:v", types)
    _spec = "formula:b range_um:a coefficients:c count:l references:p references_len:l"
    STRUCTS["formula" + suffix] = _layout("FormulaEntry" + suffix, _spec, types)
_spec = "name:p name_len:l formula:b coefficients:c coefficients_len:l "
_spec += "range_um:a references:p references_len:l"
_types = types | {"a": ct.c_double * 2, "c": ct.POINTER(ct.c_double)}
Material = _layout("Material", _spec, _types)
OptionalMaterial = _layout("OptionalMaterial", "value:v present:i", _BASE | {"v": Material})
_KIND_NAMES = "real len rows2 rows4 arr4 arr6 out out3 complex value_complex text formula "
_KIND_NAMES += "buffer written rows3 arr17 byte values material optional_material"
_KIND_NAMES = dict(zip("rl24ABoDcztfbw3CuvmM", _KIND_NAMES.split(), strict=True))
_ROWS = """
brendel_bormann omega,omega_p,f0,gamma0,oscillators rrrr4lc cauchy lambda,a,terms rr2lo
conrady lambda,a,b,c rrrro herzberger lambda,c rBo cauchy_derivatives lambda,a,terms rr2lD
conrady_derivatives lambda,a,b,c rrrrD herzberger_derivatives lambda,c rBD
group_index lambda,n,dn_dlambda rrro group_velocity_dispersion lambda,d2n_dlambda2 rro
dispersion_parameter lambda,d2n_dlambda2 rro abbe_number n_d,n_f,n_c rrro gas lambda,a,terms rr2lo
retro lambda,c rAo exotic lambda,c rBo gas_derivatives lambda,a,terms rr2lD
retro_derivatives lambda,c rAD exotic_derivatives lambda,c rBD parse_formula text tlf
parse_tabulated text,out tlblw nk_from_permittivity eps zc permittivity_from_nk n,k rrc
absorption_coefficient k,lambda rro photon_energy_ev lambda_um ro wavelength_um energy_ev ro
extinction_coefficient alpha,lambda rro wavenumber_per_cm lambda_um ro
wavelength_from_wavenumber_um wavenumber_per_cm ro frequency_thz lambda_um ro
wavelength_from_frequency_um frequency_thz ro drude omega,eps_inf,omega_p,gamma rrrrc
tauc_lorentz energy,eps_inf,a,e0,c,eg rrrrrrc lorentz omega,eps_inf,oscillators rr3lc
drude_lorentz omega,omega_p,f0,gamma0,oscillators rrrr3lc polynomial lambda,a,terms rr2lo
polynomial_derivatives lambda,a,terms rr2lD sellmeier lambda,a,terms rr2lo
sellmeier2 lambda,a,terms rr2lo sellmeier_derivatives lambda,a,terms rr2lD formula4 lambda,c rCo
formula4_derivatives lambda,c rCD evaluate formula,coefficients,lambda uvlro material index lM
find name tlM refractive_index material,lambda_um mro interpolate_nk lambda,table r3lc
kk_eps1 energy,eps_inf,table rr2lo
"""
PROTOTYPES = list(zip(*[iter(_ROWS.split())] * 3, strict=True))

KINDS = {}
for suffix, real in (("", ct.c_double), ("_f32", ct.c_float)):
    args = {"r": real, "l": ct.c_size_t, "u": ct.c_uint8, "t": ct.c_char_p}
    args["z"] = STRUCTS["complex" + suffix]
    targets = {
        "w": ct.c_size_t,
        "o": real,
        "v": real,
        "m": Material,
        "M": OptionalMaterial,
    }
    targets.update({c: STRUCTS[n + suffix] for c, n in (("c", "complex"), ("f", "formula"))})
    dims = zip("234ABCDb", (2, 3, 4, 4, 6, 17, 3, 3), strict=True)
    targets.update({c: real * z for c, z in dims})
    KINDS[suffix] = args | {c: ct.POINTER(t) for c, t in targets.items()}


def _module_file() -> str | None:
    """Find the file of the pyo3 module without an import (a source install keeps the C there)."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return spec.origin if spec is not None and spec.origin else None


def load() -> ct.CDLL:
    """Load the library: environment path, wheel, repository build, then the pyo3 module file."""
    name = {"darwin": "libricemath_materials_optical_capi.dylib"}.get(sys.platform, "")
    if sys.platform == "win32":
        name = "ricemath_materials_optical_capi.dll"
    name = name or "libricemath_materials_optical_capi.so"
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / name
    default = here.parents[1] / "target/release" / name
    configured = os.environ.get("RICEMATH_MATERIALS_OPTICAL_LIB")
    module = _module_file()
    path = Path(configured) if configured else bundled if bundled.is_file() else default
    if not configured and not bundled.is_file() and not default.is_file() and module:
        path = Path(module)
    if not path.is_file():
        message = f"RICEMATH_MATERIALS_OPTICAL_LIB={configured!r}; "
        message += f"wheel library={bundled}; repository library={default}; "
        message += f"pyo3 module file={module!r}"
        raise LibraryNotFoundError(message)
    lib = ct.CDLL(str(path.resolve()))
    for name, _params, codes in PROTOTYPES:
        for suffix in ("", "_f32"):
            fn, types = getattr(lib, PREFIX + name + suffix), KINDS[suffix]
            fn.argtypes = [types[c] for c in codes] + [ct.POINTER(ErrorDetail)]
            fn.restype = ct.c_int32
    for name in ("error_kind", "error_kind_name", "version"):
        fn = getattr(lib, PREFIX + name)
        fn.argtypes = [] if name == "version" else [ct.c_int32]
        fn.restype = ct.c_int32 if name == "error_kind" else ct.c_char_p
    return lib


LIB = load()
