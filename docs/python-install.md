# Install pyrmathmaterialsoptical

## Python versions

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
Each platform has one wheel with the tag `cp311-abi3`.
This wheel uses the stable ABI, so it works on Python 3.11 and all later versions.
For the list of platforms, see [the wheel notes](python-wheels.md).

## Install with pip

```sh
pip install pyrmathmaterialsoptical
```

The package has no runtime dependency.
The wheel holds the compiled library, so you do not need a compiler.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install pyrmathmaterialsoptical
```

On Windows (PowerShell):

```sh
py -m venv .venv
.venv\Scripts\Activate.ps1
python -m pip install pyrmathmaterialsoptical
```

## Check the installation

Run this code in Python.
It prints the version, the layer in use and the photon energy at 0.5876 µm.

```python
import pyrmathmaterialsoptical as optical

print(optical.__version__, optical.BACKEND)
print(f"photon energy = {optical.photon_energy_ev(0.5876):.4f} eV")
```

The last line of the output is `photon energy = 2.1100 eV`.

## Build from source

Do this procedure only when no wheel matches your platform.

1. Install Rust with `rustup`.
   The file `rust-toolchain.toml` selects the `stable` channel with `clippy` and `rustfmt`.
2. Install maturin 1.7 or later (below 2) and pip.
3. Get a copy of the repository and go to its root folder.
4. Build the C library and copy it into the package:

   ```sh
   cargo build --release --locked -p ricemath-materials-optical-capi
   mkdir -p python/pyrmathmaterialsoptical/_lib
   cp target/release/libricemath_materials_optical_capi.so python/pyrmathmaterialsoptical/_lib/
   ```

   On macOS, the file name ends in `.dylib`.
   On Windows, the file name is `ricemath_materials_optical_capi.dll`.
5. Build the wheel with pip and maturin:

   ```sh
   python3 -m pip wheel --no-deps -w target/wheels python
   ```

   The repository check uses the same command, with `--no-build-isolation --no-index` added.
6. Install the wheel from `target/wheels`:

   ```sh
   python3 -m pip install --no-deps target/wheels/pyrmathmaterialsoptical-*.whl
   ```

## Use a C library that you built

The variable `RICEMATH_MATERIALS_OPTICAL_LIB` can name the C library file.
Set it before you import the package.
This path comes before all other locations.

```sh
export RICEMATH_MATERIALS_OPTICAL_LIB="$PWD/target/release/libricemath_materials_optical_capi.so"
```

Without the variable, the package looks for the library in `_lib/` of the installed package.
Then it looks in `target/release/` of the repository.

## When no library is found

The import raises `LibraryNotFoundError`, a subclass of `OSError`.
The message gives the three locations that the package tried:

```text
pyrmathmaterialsoptical._native.LibraryNotFoundError: RICEMATH_MATERIALS_OPTICAL_LIB=None; wheel library=...; repository library=...
```

To correct the error, install a wheel, or set `RICEMATH_MATERIALS_OPTICAL_LIB` to the library file.

## Uninstall

```sh
python -m pip uninstall pyrmathmaterialsoptical
```
