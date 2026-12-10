# pyrmathmaterialsoptical wheels

## Platforms

The workflow `.github/workflows/wheels.yml` builds these wheels with maturin:

| Operating system | CPU | Runner | Wheel platform tag | Python tag |
|---|---|---|---|---|
| Linux | x86_64 | `ubuntu-24.04` | `manylinux_*_x86_64` | `cp311-abi3` |
| Linux | aarch64 | `ubuntu-24.04-arm` | `manylinux_*_aarch64` | `cp311-abi3` |
| macOS | x86_64 | `macos-15-intel` | `macosx_*_x86_64` | `cp311-abi3` |
| macOS | aarch64 | `macos-15` | `macosx_*_arm64` | `cp311-abi3` |
| Windows | x64 | `windows-2022` | `win_amd64` | `cp311-abi3` |

The workflow sets `manylinux: auto`, so maturin selects the manylinux version.
The workflow sets no minimum glibc version and no minimum macOS version.
The workflow builds no musllinux wheel.

## Python versions

Each wheel uses the stable ABI from Python 3.11 (`pyo3/abi3-py311` in `python/pyproject.toml`).
One wheel serves Python 3.11 and all later versions on its platform.

## Contents of a wheel

- `pyrmathmaterialsoptical/_native_pyo3`: the compiled pyo3 module.
- `pyrmathmaterialsoptical/_lib/`: the C library of `capi/` (`.so`, `.dylib` or `.dll`).
- `pyrmathmaterialsoptical/_native.py`, `_functions.py` and `_errors.py`: the ctypes layer.
- `pyrmathmaterialsoptical/__init__.pyi` and `py.typed`: the type stubs.
- `LICENSE-MIT` and `LICENSE-APACHE`.

The package uses the pyo3 module only when it has every function of the ctypes layer.
Otherwise the package uses the ctypes layer.
`pyrmathmaterialsoptical.BACKEND` gives the name of the layer in use.

## Runtime dependencies

The wheel has no runtime dependency (`dependencies = []`).

## Source distribution

The workflow builds only wheels.
It builds no source distribution.
To build from source, see [the install guide](python-install.md#build-from-source).

## How the wheels are made

1. A tag that starts with `v` starts the workflow. You can also start it by hand (`workflow_dispatch`).
2. On macOS and Windows, cargo builds the C library and copies it into `_lib/`.
3. On Linux, the same step runs in the manylinux container of maturin-action.
4. maturin builds the wheel with `--release --locked`.
5. The workflow installs the wheel in a new virtual environment.
   Then it runs `python/tests/test_replay.py` and `python/tests/test_pyo3_wheel.py` outside the checkout.
6. The workflow keeps the wheels as workflow artifacts with the name `wheels-<os>-<arch>`.

The workflow has no upload step to PyPI.
