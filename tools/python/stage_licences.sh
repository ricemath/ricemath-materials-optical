#!/usr/bin/env bash
# Usage: tools/python/stage_licences.sh   (run from the repository root)
# Copy LICENSE-MIT, LICENSE-APACHE and NOTICE of the root into python/, so that maturin puts them in the
# *.dist-info/licenses/ folder of the wheel. Stops when one of them is missing in the root: maturin gives
# no error for a missing licence file, so the check must happen here.
set -euo pipefail
licences=(LICENSE-MIT LICENSE-APACHE NOTICE)
for licence in "${licences[@]}"; do
  if [ ! -f "$licence" ]; then
    echo "stage_licences: $licence is missing in the repository root" >&2
    exit 1
  fi
done
for licence in "${licences[@]}"; do
  cp "$licence" "python/$licence"
done
