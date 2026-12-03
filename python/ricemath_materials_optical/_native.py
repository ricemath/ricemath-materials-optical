# Copyright (c) 2026 Kevin J. Rice
"""C layouts, export order and shared-library discovery."""

import ctypes as ct
import os
import sys
from pathlib import Path

PREFIX = "rm_materialsoptical_"


class LibraryNotFoundError(OSError):
    """The configured path or repository release library is missing."""


def _layout(name: str, fields: str, types: dict) -> type:
    return type(
        name,
        (ct.Structure,),
        {"_fields_": [(n, types[k]) for n, k in (f.split(":") for f in fields.split())]},
    )


ErrorDetail = _layout(
    "ErrorDetail",
    "code:i set:u expected:q found:q index:q expected_value:d found_value:d field:f reason:r",
    dict(
        i=ct.c_int32,
        u=ct.c_uint32,
        q=ct.c_uint64,
        d=ct.c_double,
        f=ct.c_char * 32,
        r=ct.c_char * 128,
    ),
)
STRUCTS = {}
for suffix, real in (("", ct.c_double), ("_f32", ct.c_float)):
    types = dict(
        v=real, b=ct.c_uint8, a=real * 2, c=real * 17, n=ct.c_size_t, p=ct.POINTER(ct.c_uint8)
    )
    STRUCTS["complex" + suffix] = _layout("Complex" + suffix, "re:v im:v", types)
    STRUCTS["formula" + suffix] = _layout(
        "FormulaEntry" + suffix,
        "formula:b range_um:a coefficients:c count:n references:p references_len:n",
        types,
    )
Material = _layout(
    "Material",
    "name:p name_len:n formula:b coefficients:c coefficients_len:n range_um:a references:p references_len:n",
    dict(
        p=ct.POINTER(ct.c_uint8),
        n=ct.c_size_t,
        b=ct.c_uint8,
        c=ct.POINTER(ct.c_double),
        a=ct.c_double * 2,
    ),
)
OptionalMaterial = _layout("OptionalMaterial", "value:v present:i", dict(v=Material, i=ct.c_int32))
PROTOTYPES = tuple(
    line.split(" ", 1)
    for line in """
brendel_bormann real,real,real,real,rows4,len,complex
cauchy real,real,rows2,len,out
conrady real,real,real,real,out
herzberger real,arr6,out
cauchy_derivatives real,real,rows2,len,out3
conrady_derivatives real,real,real,real,out3
herzberger_derivatives real,arr6,out3
group_index real,real,real,out
group_velocity_dispersion real,real,out
dispersion_parameter real,real,out
abbe_number real,real,real,out
gas real,real,rows2,len,out
retro real,arr4,out
exotic real,arr6,out
gas_derivatives real,real,rows2,len,out3
retro_derivatives real,arr4,out3
exotic_derivatives real,arr6,out3
parse_formula text,len,formula
parse_tabulated text,len,buffer,len,written
nk_from_permittivity value_complex,complex
permittivity_from_nk real,real,complex
absorption_coefficient real,real,out
photon_energy_ev real,out
wavelength_um real,out
extinction_coefficient real,real,out
wavenumber_per_cm real,out
wavelength_from_wavenumber_um real,out
frequency_thz real,out
wavelength_from_frequency_um real,out
drude real,real,real,real,complex
tauc_lorentz real,real,real,real,real,real,complex
lorentz real,real,rows3,len,complex
drude_lorentz real,real,real,real,rows3,len,complex
polynomial real,real,rows2,len,out
polynomial_derivatives real,real,rows2,len,out3
sellmeier real,real,rows2,len,out
sellmeier2 real,real,rows2,len,out
sellmeier_derivatives real,real,rows2,len,out3
formula4 real,arr17,out
formula4_derivatives real,arr17,out3
evaluate byte,values,len,real,out
material len,optional_material
find text,len,optional_material
refractive_index material,real,out
interpolate_nk real,rows3,len,complex
kk_eps1 real,real,rows2,len,out
""".strip().splitlines()
)
FIXED = (
    ("error_kind", [ct.c_int32], ct.c_int32),
    ("error_kind_name", [ct.c_int32], ct.c_char_p),
    ("version", [], ct.c_char_p),
)


def kinds(suffix: str) -> dict:
    """Map ABI kind names to concrete ctypes types."""
    real = ct.c_float if suffix else ct.c_double
    result = dict(
        real=real,
        len=ct.c_size_t,
        byte=ct.c_uint8,
        text=ct.c_char_p,
        written=ct.POINTER(ct.c_size_t),
        out=ct.POINTER(real),
        values=ct.POINTER(real),
        material=ct.POINTER(Material),
        optional_material=ct.POINTER(OptionalMaterial),
        value_complex=STRUCTS["complex" + suffix],
    )
    result.update({n: ct.POINTER(STRUCTS[n + suffix]) for n in ("complex", "formula")})
    result.update(
        {
            n: ct.POINTER(real * size)
            for n, size in zip(
                ("rows2", "rows3", "rows4", "arr4", "arr6", "arr17", "out3", "buffer"),
                (2, 3, 4, 4, 6, 17, 3, 3),
                strict=True,
            )
        }
    )
    return result


def load() -> ct.CDLL:
    """Load the environment path, or the platform's repository release build."""
    extension = {"darwin": "dylib", "win32": "dll"}.get(sys.platform, "so")
    default = (
        Path(__file__).resolve().parents[2]
        / "target/release"
        / ("libricemath_materials_optical_capi." + extension)
    )
    configured = os.environ.get("RICEMATH_MATERIALS_OPTICAL_LIB")
    path = Path(configured) if configured else default
    if not path.is_file():
        message = (
            f"Library not found: RICEMATH_MATERIALS_OPTICAL_LIB={configured!r}; default={default}"
        )
        raise LibraryNotFoundError(message)
    lib = ct.CDLL(str(path.resolve()))
    for name, parameters in PROTOTYPES:
        for suffix in ("", "_f32"):
            fn, types = getattr(lib, PREFIX + name + suffix), kinds(suffix)
            fn.argtypes = [types[p] for p in parameters.split(",")] + [ct.POINTER(ErrorDetail)]
            fn.restype = ct.c_int32
    for name, arguments, result in FIXED:
        fn = getattr(lib, PREFIX + name)
        fn.argtypes, fn.restype = arguments, result
    return lib


LIB = load()
