# Copyright (c) 2026 Kevin J. Rice
"""C ABI layouts and export order; environment or repository library discovery."""

import ctypes as ct
import os
import sys
from pathlib import Path

PREFIX = "rm_materialsoptical_"


class LibraryNotFoundError(OSError):
    """The environment path or repository release library is missing."""


_BASE = dict(
    zip(
        "iuldfqp",
        (
            ct.c_int32,
            ct.c_uint32,
            ct.c_size_t,
            ct.c_double,
            ct.c_char * 32,
            ct.c_uint64,
            ct.POINTER(ct.c_uint8),
        ),
        strict=True,
    ),
)
_BASE["r"] = ct.c_char * 128


def _layout(name: str, spec: str, types: dict) -> type:
    return type(
        name,
        (ct.Structure,),
        {"_fields_": [(n, types[k]) for n, k in (field.split(":") for field in spec.split())]},
    )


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
PROTOTYPES = tuple(
    line.split(" ", 1)
    for line in """
brendel_bormann omega:real,omega_p:real,f0:real,gamma0:real,oscillators:rows4,oscillators_len:len,out:complex
cauchy lambda:real,a:real,terms:rows2,terms_len:len,out:out
conrady lambda:real,a:real,b:real,c:real,out:out
herzberger lambda:real,c:arr6,out:out
cauchy_derivatives lambda:real,a:real,terms:rows2,terms_len:len,out:out3
conrady_derivatives lambda:real,a:real,b:real,c:real,out:out3
herzberger_derivatives lambda:real,c:arr6,out:out3
group_index lambda:real,n:real,dn_dlambda:real,out:out
group_velocity_dispersion lambda:real,d2n_dlambda2:real,out:out
dispersion_parameter lambda:real,d2n_dlambda2:real,out:out
abbe_number n_d:real,n_f:real,n_c:real,out:out
gas lambda:real,a:real,terms:rows2,terms_len:len,out:out
retro lambda:real,c:arr4,out:out
exotic lambda:real,c:arr6,out:out
gas_derivatives lambda:real,a:real,terms:rows2,terms_len:len,out:out3
retro_derivatives lambda:real,c:arr4,out:out3
exotic_derivatives lambda:real,c:arr6,out:out3
parse_formula text:text,text_len:len,out:formula
parse_tabulated text:text,text_len:len,out:buffer,out_len:len,written:written
nk_from_permittivity eps:value_complex,out:complex
permittivity_from_nk n:real,k:real,out:complex
absorption_coefficient k:real,lambda:real,out:out
photon_energy_ev lambda_um:real,out:out
wavelength_um energy_ev:real,out:out
extinction_coefficient alpha:real,lambda:real,out:out
wavenumber_per_cm lambda_um:real,out:out
wavelength_from_wavenumber_um wavenumber_per_cm:real,out:out
frequency_thz lambda_um:real,out:out
wavelength_from_frequency_um frequency_thz:real,out:out
drude omega:real,eps_inf:real,omega_p:real,gamma:real,out:complex
tauc_lorentz energy:real,eps_inf:real,a:real,e0:real,c:real,eg:real,out:complex
lorentz omega:real,eps_inf:real,oscillators:rows3,oscillators_len:len,out:complex
drude_lorentz omega:real,omega_p:real,f0:real,gamma0:real,oscillators:rows3,oscillators_len:len,out:complex
polynomial lambda:real,a:real,terms:rows2,terms_len:len,out:out
polynomial_derivatives lambda:real,a:real,terms:rows2,terms_len:len,out:out3
sellmeier lambda:real,a:real,terms:rows2,terms_len:len,out:out
sellmeier2 lambda:real,a:real,terms:rows2,terms_len:len,out:out
sellmeier_derivatives lambda:real,a:real,terms:rows2,terms_len:len,out:out3
formula4 lambda:real,c:arr17,out:out
formula4_derivatives lambda:real,c:arr17,out:out3
evaluate formula:byte,coefficients:values,coefficients_len:len,lambda:real,out:out
material index:len,out:optional_material
find name:text,name_len:len,out:optional_material
refractive_index material:material,lambda_um:real,out:out
interpolate_nk lambda:real,table:rows3,table_len:len,out:complex
kk_eps1 energy:real,eps_inf:real,table:rows2,table_len:len,out:out
""".strip().splitlines()
)
FIXED = (
    ("error_kind", [ct.c_int32], ct.c_int32),
    ("error_kind_name", [ct.c_int32], ct.c_char_p),
    ("version", [], ct.c_char_p),
)


def kinds(suffix: str) -> dict:
    """Resolve C argument kinds at the selected precision."""
    real = ct.c_float if suffix else ct.c_double
    result = dict(
        zip(
            (
                "real",
                "len",
                "byte",
                "text",
                "written",
                "out",
                "values",
                "material",
                "optional_material",
                "value_complex",
            ),
            (
                real,
                ct.c_size_t,
                ct.c_uint8,
                ct.c_char_p,
                ct.POINTER(ct.c_size_t),
                ct.POINTER(real),
                ct.POINTER(real),
                ct.POINTER(Material),
                ct.POINTER(OptionalMaterial),
                STRUCTS["complex" + suffix],
            ),
            strict=True,
        ),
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
        },
    )
    return result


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
