#!/usr/bin/env bash
# Install prerequisites before the offline gate runs.
set -euo pipefail
cd "$(dirname "$0")/../.."
export CARGO_BUILD_JOBS=2
export GOMAXPROCS=2
export GOFLAGS='-p=2'

# Freeze the Ubuntu package versions in one signed archive snapshot.
apt_sources=$(mktemp)
printf '%s\n' \
  'deb https://snapshot.ubuntu.com/ubuntu/20261201T000000Z noble main universe' \
  'deb https://snapshot.ubuntu.com/ubuntu/20261201T000000Z noble-updates main universe' \
  'deb https://snapshot.ubuntu.com/ubuntu/20261201T000000Z noble-security main universe' > "$apt_sources"
apt_options=(-o "Dir::Etc::sourcelist=$apt_sources" -o 'Dir::Etc::sourceparts=-' \
  -o Acquire::Check-Valid-Until=false)
sudo apt-get "${apt_options[@]}" update
sudo apt-get "${apt_options[@]}" install -y binutils build-essential clang-tidy cppcheck \
  libffi-platypus-perl libperl-critic-perl libtest2-suite-perl perltidy \
  python3-dev python3-pip python3-venv octave liboctave-dev gcc-mingw-w64-x86-64 wine \
  gcc-aarch64-linux-gnu qemu-user dotnet-sdk-10.0
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown aarch64-unknown-linux-gnu x86_64-pc-windows-gnu
python3 -m pip install --user --break-system-packages pip==25.1.1 \
  ruff==0.17.6 pytest==9.2.0 miss-hit==0.9.44 maturin==1.16.0
js_tools="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$js_tools" --no-save --package-lock=false \
  typescript@5.9.3 eslint@9.39.5 typescript-eslint@8.74.0 prettier@3.10.1 @types/node@22.20.7
# The early JavaScript checks also call tsc.
export PATH="$js_tools/node_modules/.bin:$PATH"
printf '%s\n' "$js_tools/node_modules/.bin" >> "$GITHUB_PATH"
nice -n 10 go install mvdan.cc/gofumpt@v0.8.0
nice -n 10 go install golang.org/x/tools/cmd/goimports@v0.31.0
nice -n 10 go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
nice -n 10 go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
# Each independent workspace has its own lockfile.
while IFS= read -r lockfile; do
  cargo fetch --locked --manifest-path "${lockfile%Cargo.lock}Cargo.toml"
done < <(git ls-files 'Cargo.lock' '**/Cargo.lock')
