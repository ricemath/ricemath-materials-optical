#!/usr/bin/env bash
# Run python/tests the way tools/gate.sh does, against the build already in target/.
# Arguments are passed to pytest (for example -x or a test path).
set -euo pipefail
W="$(cd "$(dirname "$0")/.." && pwd)"
cd "$W"
RICEMATH_MATERIALS_OPTICAL_PYO3="$W/target/pyo3/module" PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 \
  RICEMATH_MATERIALS_OPTICAL_LIB="$W/target/release/libricemath_materials_optical_capi.so" \
  RICEMATH_MATERIALS_OPTICAL_RESULTS="$W/target/python/fixture_results.tsv" \
  python3 -m pytest -q -p no:cacheprovider "${@:-python/tests}"
