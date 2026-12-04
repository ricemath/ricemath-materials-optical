#!/usr/bin/env bash
# Install prerequisites before the offline gate runs.
set -euo pipefail
cd "$(dirname "$0")/../.."
export CARGO_BUILD_JOBS=2
export GOMAXPROCS=2
export GOFLAGS='-p=2'

sudo apt-get update
sudo apt-get install -y binutils build-essential clang-tidy cppcheck \
  libffi-platypus-perl libperl-critic-perl libtest2-suite-perl perltidy
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages ruff==0.17.6 pytest==9.2.0
nice -n 10 go install mvdan.cc/gofumpt@v0.8.0
nice -n 10 go install golang.org/x/tools/cmd/goimports@v0.31.0
nice -n 10 go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
nice -n 10 go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
