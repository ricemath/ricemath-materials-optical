#!/usr/bin/env bash
# Build the npm package contents of wasm/js/: the wasm32-unknown-unknown module as
# materials-optical.wasm, and LICENSE-MIT, LICENSE-APACHE and NOTICE of the repository root.
# The copied files are git-ignored; never commit a built .wasm file.
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
cargo build --release --locked --manifest-path wasm/Cargo.toml --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/ricemath_materials_optical_wasm.wasm wasm/js/materials-optical.wasm
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$f" "wasm/js/$f"
done
echo "build-npm: wasm/js/materials-optical.wasm LICENSE-MIT LICENSE-APACHE NOTICE"
