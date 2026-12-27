#!/usr/bin/env bash
# Usage: tools/python/build_sdist.sh OUT_FOLDER
# Build the source package of python/. maturin takes LICENSE-MIT, LICENSE-APACHE and NOTICE from the
# root crate and refuses a copy in python/, so the copies are moved out before maturin runs and put back
# on exit, also after a failure. MATURIN overrides the program (default: maturin).
set -euo pipefail
[ "$#" -eq 1 ] || { echo "usage: $0 OUT_FOLDER" >&2; exit 2; }
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
mkdir -p "$1"
out="$(cd "$1" && pwd)"
licences=(LICENSE-MIT LICENSE-APACHE NOTICE)
backup="$(mktemp -d "${TMPDIR:-/tmp}/sdist-licences.XXXXXX")"
restore() {
  for licence in "${licences[@]}"; do
    if [ -f "$backup/$licence" ]; then mv -f "$backup/$licence" "$root/python/$licence"; fi
  done
  rm -rf "$backup"
}
trap restore EXIT
for licence in "${licences[@]}"; do
  if [ -f "$root/python/$licence" ]; then mv "$root/python/$licence" "$backup/$licence"; fi
done
cd "$root/python"
${MATURIN:-maturin} sdist --out "$out"
