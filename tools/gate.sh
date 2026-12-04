#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "every public function has Usage, Examples, See also (and Errors) rustdoc sections"
python3 -I tools/lint/check_fn_docs.py
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"; fi
for f in $JS_FILES; do if have node; then node --check "$f"; fi; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report equals docs/validation-report.json"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host"
fi

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
have_go() {
  command -v go >/dev/null 2>&1 || { echo "SKIPPED: go is not installed; $*"; return 1; }
}

step "Go: build, vet, standard library only (go/)"
if have_go "build, vet, standard library only (go/)"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod
  (cd go && go build ./... && go vet ./...)
fi

step "Go: gofumpt -l and goimports -l print nothing"
if have_go "gofumpt -l and goimports -l print nothing"; then
  for tool in gofumpt goimports; do
    if have "$tool"; then
      out=$("$tool" -l go)
      if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
    fi
  done
fi

step "Go: staticcheck and golangci-lint"
if have_go "staticcheck and golangci-lint"; then
  if have staticcheck; then (cd go && staticcheck ./...); fi
  if have golangci-lint; then (cd go && golangci-lint run ./...); fi
fi

step "Go: tests with the race detector, benchmarks once"
if have_go "tests with the race detector, benchmarks once"; then
  if command -v cc >/dev/null 2>&1; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    echo "SKIPPED: cc is not installed; Go race detector and cgo package"
    (cd go && CGO_ENABLED=0 go test -count=1 ./... && CGO_ENABLED=0 go test -run '^$' -bench . -benchtime 1x ./...)
  fi
fi

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"; then
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    go_os=${pair%/*}; go_arch=${pair#*/}
    (cd go && CGO_ENABLED=0 GOOS="$go_os" GOARCH="$go_arch" go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-materials-optical-capi
mkdir -p target/capi
step "C library: header names equal the exported symbols"
if have nm; then
  nm -D --defined-only target/release/libricemath_materials_optical_capi.so | awk '$3 ~ /^rm_materialsoptical_/ {print $3}' | sort > target/capi/exported.txt
  sed -n 's/^[^/]*\(rm_materialsoptical_[a-z0-9_]*\)(.*/\1/p' capi/include/ricemath_materialsoptical.h | sort > target/capi/declared.txt
  diff -u target/capi/declared.txt target/capi/exported.txt
fi
step "C library: header is valid C99 and C++11"
printf '#include "ricemath_materialsoptical.h"\n' > target/capi/header.c
if have cc; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -fsyntax-only target/capi/header.c
fi
if have c++; then
  c++ -std=c++11 -Wall -Wextra -Werror -pedantic -I capi/include -x c++ -fsyntax-only target/capi/header.c
fi

step "C library: C99 smoke test"
if have cc; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_materials_optical_capi.a -ldl -lpthread -lm -o target/capi/smoke && target/capi/smoke
fi

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
if have cc; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_materials_optical_capi.a -ldl -lpthread -lm -o target/capi/example-static
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_materials_optical_capi -Wl,-rpath,"$PWD/target/release" -o target/capi/example-shared
  awk '
    $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
    marker && $0 == "```text" { block = 1; next }
    block && $0 == "```" { exit }
    block { print }
  ' docs/c-api.md > target/capi/example-expected.txt
  test -s target/capi/example-expected.txt
  LC_ALL=C target/capi/example-static > target/capi/example-static.txt
  LC_ALL=C target/capi/example-shared > target/capi/example-shared.txt
  diff -u target/capi/example-expected.txt target/capi/example-static.txt
  diff -u target/capi/example-expected.txt target/capi/example-shared.txt
fi

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
if ! have node; then
  echo "SKIPPED: WebAssembly build, types check and fixture replay require node"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed on this host"
else
  cargo build --offline --locked $J --release -p ricemath-materials-optical-wasm --target wasm32-unknown-unknown
  mkdir -p target/wasm
  cp target/wasm32-unknown-unknown/release/ricemath_materials_optical_wasm.wasm target/wasm/
  node wasm/tests/check-types.mjs
  cargo run --offline --locked $J --quiet -p ricemath-materials-optical-wasm --example fixture_results > target/wasm/fixture_results.tsv
  node wasm/tests/replay.mjs target/wasm/fixture_results.tsv
fi

step "WebAssembly: example of docs/wasm.md, output as in the document"
if ! have node; then
  echo "SKIPPED: WebAssembly example requires node"
elif ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "SKIPPED: rust target wasm32-unknown-unknown is not installed on this host"
else
  awk '
    $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
    marker && $0 == "```text" { block = 1; next }
    block && $0 == "```" { exit }
    block { print }
  ' docs/wasm.md > target/wasm/example-expected.txt
  test -s target/wasm/example-expected.txt
  node wasm/js/example.mjs target/wasm/ricemath_materials_optical_wasm.wasm > target/wasm/example-actual.txt
  diff -u target/wasm/example-expected.txt target/wasm/example-actual.txt
fi

step "Python: ruff check and ruff format --check (python/)"
if have ruff; then ruff check --config tools/lint/ruff.toml --select ALL python && ruff format --config tools/lint/ruff.toml --check python; fi
step "Python: package tests under pytest (ctypes over the C library)"
if python3 -c 'import pytest' 2>/dev/null; then
  mkdir -p target/python
  cargo run --offline --locked $J --quiet -p ricemath-materials-optical-wasm --example fixture_results > target/python/fixture_results.tsv
  PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_MATERIALS_OPTICAL_LIB="$PWD/target/release/libricemath_materials_optical_capi.so" RICEMATH_MATERIALS_OPTICAL_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
else echo "SKIPPED: pytest is not installed"; fi

PATH="$PATH:$HOME/perl5/bin"; export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
perl_files() { find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort; }
step "Perl: perl -c and podchecker (perl/)"
for f in $(perl_files); do perl -Iperl/lib -c "$f" || exit 1; done
for f in $(find perl -type f -name '*.pm' | sort); do
  out=$(podchecker -warnings -warnings "$f" 2>&1) || { echo "$out"; exit 1; }
  if printf '%s\n' "$out" | grep -q '^\*\*\* \(ERROR\|WARNING\)'; then echo "$out"; exit 1; fi
done
step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
if have perlcritic; then perlcritic --profile perl/.perlcriticrc $(perl_files); fi
if grep -rnE '## *no critic' perl | grep -vE '## *no critic *\([A-Za-z:]+\) -- .+'; then
  echo "a no critic line needs a named policy and a reason"; exit 1
fi
step "Perl: perltidy -st shows no change"
if have perltidy; then
  for f in $(perl_files); do perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" - || exit 1; done
fi
step "Perl: tests under prove"
if ! perl -MFFI::Platypus=2.00 -e1 2>/dev/null; then echo "SKIPPED: FFI::Platypus 2.00 is not installed"
elif ! perl -MTest2::V0 -e1 2>/dev/null; then echo "SKIPPED: Test2::V0 is not installed"
else
  cargo build --offline --locked $J --release -p ricemath-materials-optical-capi
  mkdir -p target/perl
  cargo run --offline --locked $J --quiet -p ricemath-materials-optical-wasm --example fixture_results > target/perl/fixture_results.tsv
  RICEMATH_MATERIALS_OPTICAL_LIB="$PWD/target/release/libricemath_materials_optical_capi.so" RICEMATH_MATERIALS_OPTICAL_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
fi
step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
bad=$(grep -rnE 'mh:ignore_style([^-]|-[^-]|$)|pragma Justify\([^,]*,[^,]*\)' matlab --include='*.m' --exclude-dir=generated || true)
if [ -n "$bad" ]; then echo "lint exception without a reason: $bad"; exit 1; fi
for t in mh_style mh_lint mh_metric; do
  if have "$t"; then
    if [ "$t" = mh_metric ]; then "$t" --ci matlab; else "$t" matlab; fi
  fi
done

step "MATLAB: MEX gateway C lint"
if ! have mkoctfile; then :
else
  OCT_INC="$(mkoctfile -p OCTINCLUDEDIR)"
  M_FLAGS="-std=c99 -Icapi/include -Imatlab/src -Imatlab/generated -isystem $OCT_INC"
  if have gcc; then
    gcc $M_FLAGS -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -c matlab/src/mex_core.c -o /dev/null
  fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- $M_FLAGS; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c; fi
fi

step "MATLAB: mkoctfile --mex build and Octave tests"
if ! have octave || ! have mkoctfile; then :
else
  cargo build --offline --locked $J --release -p ricemath-materials-optical-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_materials_optical_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_materialsoptical_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-materials-optical-wasm --example fixture_results > target/matlab/fixture_results.tsv
  RICEMATH_MATERIALS_OPTICAL_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
fi

printf '\nGATE GREEN\n'
