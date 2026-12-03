"""C ABI declarations and deterministic shared-library discovery."""

import ctypes as ct
import os
import sys
from pathlib import Path

PREFIX = "rm_materialsoptical_"


class LibraryNotFoundError(OSError):
    """Neither the configured library nor the repository build was found."""


ErrorDetail = type(
    "ErrorDetail",
    (ct.Structure,),
    {
        "_fields_": [
            ("code", ct.c_int32),
            ("set", ct.c_uint32),
            *[(n, ct.c_uint64) for n in ("expected", "found", "index")],
            ("expected_value", ct.c_double),
            ("found_value", ct.c_double),
            ("field", ct.c_char * 32),
            ("reason", ct.c_char * 128),
        ]
    },
)
STRUCTS = {}
for suffix, real in (("", ct.c_double), ("_f32", ct.c_float)):
    STRUCTS["complex" + suffix] = type(
        "Complex" + suffix, (ct.Structure,), {"_fields_": [("re", real), ("im", real)]}
    )
    STRUCTS["formula" + suffix] = type(
        "FormulaEntry" + suffix,
        (ct.Structure,),
        {
            "_fields_": [
                ("formula", ct.c_uint8),
                ("range_um", real * 2),
                ("coefficients", real * 17),
                ("count", ct.c_size_t),
                ("references", ct.POINTER(ct.c_uint8)),
                ("references_len", ct.c_size_t),
            ]
        },
    )
Material = type(
    "Material",
    (ct.Structure,),
    {
        "_fields_": [
            ("name", ct.POINTER(ct.c_uint8)),
            ("name_len", ct.c_size_t),
            ("formula", ct.c_uint8),
            ("coefficients", ct.POINTER(ct.c_double)),
            ("coefficients_len", ct.c_size_t),
            ("range_um", ct.c_double * 2),
            ("references", ct.POINTER(ct.c_uint8)),
            ("references_len", ct.c_size_t),
        ]
    },
)
OptionalMaterial = type(
    "OptionalMaterial",
    (ct.Structure,),
    {"_fields_": [("value", Material), ("present", ct.c_int32)]},
)
PROTOTYPES = (
    (
        "brendel_bormann",
        "omega:real,omega_p:real,f0:real,gamma0:real,oscillators:rows4,oscillators_len:len,out:complex",
    ),
    ("cauchy", "lambda:real,a:real,terms:rows2,terms_len:len,out:out"),
    ("conrady", "lambda:real,a:real,b:real,c:real,out:out"),
    ("herzberger", "lambda:real,c:arr6,out:out"),
    ("cauchy_derivatives", "lambda:real,a:real,terms:rows2,terms_len:len,out:out3"),
    ("conrady_derivatives", "lambda:real,a:real,b:real,c:real,out:out3"),
    ("herzberger_derivatives", "lambda:real,c:arr6,out:out3"),
    ("group_index", "lambda:real,n:real,dn_dlambda:real,out:out"),
    ("group_velocity_dispersion", "lambda:real,d2n_dlambda2:real,out:out"),
    ("dispersion_parameter", "lambda:real,d2n_dlambda2:real,out:out"),
    ("abbe_number", "n_d:real,n_f:real,n_c:real,out:out"),
    ("gas", "lambda:real,a:real,terms:rows2,terms_len:len,out:out"),
    ("retro", "lambda:real,c:arr4,out:out"),
    ("exotic", "lambda:real,c:arr6,out:out"),
    ("gas_derivatives", "lambda:real,a:real,terms:rows2,terms_len:len,out:out3"),
    ("retro_derivatives", "lambda:real,c:arr4,out:out3"),
    ("exotic_derivatives", "lambda:real,c:arr6,out:out3"),
    ("parse_formula", "text:text,text_len:len,out:formula"),
    ("parse_tabulated", "text:text,text_len:len,out:buffer,out_len:len,written:written"),
    ("nk_from_permittivity", "eps:value_complex,out:complex"),
    ("permittivity_from_nk", "n:real,k:real,out:complex"),
    ("absorption_coefficient", "k:real,lambda:real,out:out"),
    ("photon_energy_ev", "lambda_um:real,out:out"),
    ("wavelength_um", "energy_ev:real,out:out"),
    ("extinction_coefficient", "alpha:real,lambda:real,out:out"),
    ("wavenumber_per_cm", "lambda_um:real,out:out"),
    ("wavelength_from_wavenumber_um", "wavenumber_per_cm:real,out:out"),
    ("frequency_thz", "lambda_um:real,out:out"),
    ("wavelength_from_frequency_um", "frequency_thz:real,out:out"),
    ("drude", "omega:real,eps_inf:real,omega_p:real,gamma:real,out:complex"),
    ("tauc_lorentz", "energy:real,eps_inf:real,a:real,e0:real,c:real,eg:real,out:complex"),
    ("lorentz", "omega:real,eps_inf:real,oscillators:rows3,oscillators_len:len,out:complex"),
    (
        "drude_lorentz",
        "omega:real,omega_p:real,f0:real,gamma0:real,oscillators:rows3,oscillators_len:len,out:complex",
    ),
    ("polynomial", "lambda:real,a:real,terms:rows2,terms_len:len,out:out"),
    ("polynomial_derivatives", "lambda:real,a:real,terms:rows2,terms_len:len,out:out3"),
    ("sellmeier", "lambda:real,a:real,terms:rows2,terms_len:len,out:out"),
    ("sellmeier2", "lambda:real,a:real,terms:rows2,terms_len:len,out:out"),
    ("sellmeier_derivatives", "lambda:real,a:real,terms:rows2,terms_len:len,out:out3"),
    ("formula4", "lambda:real,c:arr17,out:out"),
    ("formula4_derivatives", "lambda:real,c:arr17,out:out3"),
    ("evaluate", "formula:byte,coefficients:values,coefficients_len:len,lambda:real,out:out"),
    ("material", "index:len,out:optional_material"),
    ("find", "name:text,name_len:len,out:optional_material"),
    ("refractive_index", "material:material,lambda_um:real,out:out"),
    ("interpolate_nk", "lambda:real,table:rows3,table_len:len,out:complex"),
    ("kk_eps1", "energy:real,eps_inf:real,table:rows2,table_len:len,out:out"),
)
FIXED = (
    ("error_kind", (ct.c_int32,), ct.c_int32),
    ("error_kind_name", (ct.c_int32,), ct.c_char_p),
    ("version", (), ct.c_char_p),
)


def kinds(suffix: str) -> dict:
    """Resolve the symbolic ABI kinds for one precision."""
    real = ct.c_float if suffix else ct.c_double
    result = {
        "real": real,
        "len": ct.c_size_t,
        "byte": ct.c_uint8,
        "text": ct.c_char_p,
        "written": ct.POINTER(ct.c_size_t),
        "out": ct.POINTER(real),
        "values": ct.POINTER(real),
        "material": ct.POINTER(Material),
        "optional_material": ct.POINTER(OptionalMaterial),
        "value_complex": STRUCTS["complex" + suffix],
    }
    result.update({n: ct.POINTER(STRUCTS[n + suffix]) for n in ("complex", "formula")})
    result.update(
        {
            n: ct.POINTER(real * size)
            for n, size in (
                ("rows2", 2),
                ("rows3", 3),
                ("rows4", 4),
                ("arr4", 4),
                ("arr6", 6),
                ("arr17", 17),
                ("out3", 3),
                ("buffer", 3),
            )
        }
    )
    return result


def load() -> ct.CDLL:
    """Load an explicit environment path, or the repository release build."""
    extension = {"darwin": "dylib", "win32": "dll"}.get(sys.platform, "so")
    default = (
        Path(__file__).resolve().parents[2]
        / "target"
        / "release"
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
            fn = getattr(lib, PREFIX + name + suffix)
            types = kinds(suffix)
            fn.argtypes = [types[p.split(":")[1]] for p in parameters.split(",")] + [
                ct.POINTER(ErrorDetail)
            ]
            fn.restype = ct.c_int32
    for name, arguments, result in FIXED:
        fn = getattr(lib, PREFIX + name)
        fn.argtypes, fn.restype = arguments, result
    return lib


LIB = load()
