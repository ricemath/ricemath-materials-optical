# pyrmathmaterialsoptical: notes for Python users

These notes show where the package acts in a way that is special to Python.
For the full function table, see [the Python document](python.md).

## Number types

A function without a suffix calculates in f64.
It accepts `float` and `int` arguments and returns Python `float` values.
Each function also has an `_f32` form, for example `sellmeier_f32`.
The `_f32` form rounds the numeric inputs to f32.
It returns Python floats that hold the f32 results exactly.

```python
import pyrmathmaterialsoptical as optical

print(optical.photon_energy_ev(1))
print(optical.photon_energy_ev_f32(0.5876))
```

## Sequences and buffers

Coefficient rows (`terms`, `oscillators`, `table`) are a sequence of rows, for example a list of tuples.
A fixed coefficient array (for example the `c` argument of `herzberger`) must have its exact length.
The pyo3 module also accepts a C-contiguous buffer of the element type, such as `array.array("d")` or a `memoryview`.
Use `"d"` for the f64 form and `"f"` for the `_f32` form.
The package does not import NumPy.

```python
import array

import pyrmathmaterialsoptical as optical

terms = [(1.0, 0.01)]
print(optical.sellmeier(0.5, 1.0, terms))
print(optical.sellmeier(0.5, 1.0, tuple(terms)))
c = array.array("d", [1.5, 0.01, 0.001, 0.0001, 0.00001, 0.000001])
print(optical.herzberger(0.5, c))
```

`parse_tabulated(text, out)` writes rows of three floats into the list `out`.
It returns the number of rows that it wrote.

## NaN and infinity

The functions check their inputs.
A NaN or an infinite value in a checked argument raises `InvalidInputError`.
The functions do not return NaN for such an input.

```python
import math

import pyrmathmaterialsoptical as optical

for value in (math.nan, math.inf, -1.0):
    try:
        optical.photon_energy_ev(value)
    except optical.InvalidInputError as error:
        print(value, error.name, error.reason)
```

## Exceptions

All calculation errors are subclasses of `MaterialsOpticalError`.
Each class has the number of one C status kind.
`status & 255` gives the kind, and `error.kind` gives it as an `ErrorKind` value.

| Exception | `ErrorKind` | Rust error | Also a subclass of |
|---|---|---|---|
| `InvalidInputError` | `INVALID_INPUT` (1) | `Error::InvalidInput` | `ValueError` |
| `NoValueError` | `NO_VALUE` (2) | `Error::NoValue` | `ArithmeticError` |
| `NullPointerError` | `NULL_POINTER` (3) | none (C pointer check) | `Exception` |
| `PanicError` | `PANIC` (4) | none (Rust panic in the C library) | `Exception` |
| `UnknownError` | `UNKNOWN_ERROR` (5) | other errors | `Exception` |

For `InvalidInputError`, `error.name` names the bad argument and `error.position` gives its index from 0.
`LibraryNotFoundError` is a subclass of `OSError`. The import raises it when no C library is found.

```python
import pyrmathmaterialsoptical as optical

try:
    optical.sellmeier(-1.0, 1.0, [(1.0, 0.01)])
except optical.MaterialsOpticalError as error:
    print(type(error).__name__, error.kind.name, error.position, error.reason)
```

## Keyword arguments

All functions accept positional or keyword arguments.
No argument has a default value.
The wavelength argument `lambda` of the C and Rust API has the Python name `lambda_`, because `lambda` is a Python keyword.

## Threads and the GIL

The C library keeps no state, and each call uses its own error detail.
The ctypes layer releases the GIL during each call into the C library.
The pyo3 module releases the GIL while the Rust core calculates (`py.detach`).
`python/tests/test_threads.py` runs all fixtures in eight threads and gets the same bits as one thread.

## pyo3 module or ctypes layer

The package has two layers: the compiled pyo3 module and a ctypes layer over the C library.
The package uses the pyo3 module only when that module has every function of the ctypes layer.
Otherwise it uses the ctypes layer.
`BACKEND` gives the name of the layer in use: `"pyo3"` or `"ctypes"`.
Both layers give the same results and raise the same exception classes.

```python
import pyrmathmaterialsoptical as optical

print(optical.BACKEND)
print(optical.cauchy.__module__)
```

## Differences from the Rust API

- The Rust functions are generic over `f32` and `f64`. Python has one function for each type, with the `_f32` suffix for f32.
- A Rust function returns `Result`. A Python function returns the value or raises an exception.
- A derivatives function returns a tuple `(n, dn/dλ, d²n/dλ²)` of three floats.
- A complex result is the frozen dataclass `Complex` with the fields `re` and `im`.
- `find` and `material` return a `MaterialRecord`, or `None` when no record matches.
- The units are the same as in Rust: wavelengths in the unit of the coefficients (µm for the built-in records), energies in eV.

```python
import pyrmathmaterialsoptical as optical

print(optical.sellmeier_derivatives(0.5, 1.0, [(1.0, 0.01)]))
print(optical.drude(1.0, 1.0, 2.0, 0.1))
print(optical.find("fused_silica").range_um)
```

## Source package and free-threaded Python

The source package is built with `maturin sdist`; it holds the Rust sources and no built library, because the pyo3 module keeps the C functions of `capi/` in its own file and the ctypes layer loads them from there when no `_lib/` folder exists. Free-threaded Python (3.14t) cannot use the abi3 wheels, so CI builds a separate wheel with `--no-default-features --features free-threaded`, and the module then declares that it runs without the GIL. The source package and the 3.14t wheels are uploaded as `extra-` artifacts of the workflow `wheels.yml` and are available as `extra-` artifacts for manual installation.
