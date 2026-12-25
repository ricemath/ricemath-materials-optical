#!/usr/bin/env bash
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
# Install the source package in a new virtual environment with NO built C library (no _lib/),
# check that the ctypes layer loaded the C functions from the pyo3 module file, run the replay test.
set -euo pipefail
[ "$#" -eq 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
dist="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
[ -f "$results" ] || { echo "no results file: $results" >&2; exit 2; }
archives=("$dist"/*.tar.gz)
[ "${#archives[@]}" -eq 1 ] && [ -f "${archives[0]}" ] || { echo "want exactly one .tar.gz in $dist" >&2; exit 1; }
# A temporary folder outside the repository (the system cleans it).
work="$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")"
unset RICEMATH_MATERIALS_OPTICAL_LIB PYTHONPATH RICEMATH_MATERIALS_OPTICAL_PYO3
export PYTHONDONTWRITEBYTECODE=1
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$root/target/sdist-check}"
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python"
if "$py" -c 'import maturin' 2>/dev/null; then
  "$py" -m pip install --quiet --no-deps --no-build-isolation "${archives[0]}"
else
  # maturin is a program only: unpack the archive, build the wheel offline, install it.
  mkdir "$work/src"
  tar xzf "${archives[0]}" -C "$work/src"
  (cd "$work/src"/*/ && maturin build --release --offline --out "$work/wheelhouse")
  "$py" -m pip install --quiet --no-deps --no-index --find-links "$work/wheelhouse" pyrmathmaterialsoptical
fi
site="$("$py" -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')"
if [ -e "$site/pyrmathmaterialsoptical/_lib" ]; then
  echo "the install has a _lib/ folder: $site/pyrmathmaterialsoptical/_lib" >&2
  exit 1
fi
mkdir "$work/run"
cd "$work/run"
"$py" -I -c '
import importlib.util, os, sys
import pyrmathmaterialsoptical
from pyrmathmaterialsoptical import _native
module = importlib.util.find_spec("pyrmathmaterialsoptical._native_pyo3").origin
loaded = _native.LIB._name
if os.path.realpath(loaded) != os.path.realpath(module):
    sys.exit(f"the ctypes layer loaded {loaded}, not the module file {module}")
print("ctypes layer loaded the module file", module)
'
RICEMATH_MATERIALS_OPTICAL_WHEEL=1 RICEMATH_MATERIALS_OPTICAL_RESULTS="$results" \
  "$py" -m pytest -q -p no:cacheprovider --rootdir . "$root/python/tests/test_replay.py"
