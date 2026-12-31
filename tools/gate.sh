#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/opt/gnatcheck/gate-bin:${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}/node_modules/.bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export CARGO_NET_OFFLINE=true
export RICEMATH_REPO_TESTS=1
J="-j 2"
step() { printf '\n== %s\n' "$*"; }
fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
missing_tool() { printf 'MISSING TOOL: %s\n' "$*" >&2; exit 1; }
require_tool() {
  command -v "$1" >/dev/null 2>&1 || missing_tool "$1"
}
# Check every prerequisite before any generator, scoped gate or build starts.
require_tools() {
  local tool target installed line version missing=0
  for tool in "$@"; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      printf 'MISSING TOOL: %s\n' "$tool" >&2
      missing=1
    fi
  done
  if command -v rustup >/dev/null 2>&1; then
    while IFS= read -r line; do
      if [[ "$line" == 'rust-version = '* ]]; then
        version=${line#*\"}; version=${version%%\"*}
        [[ "$version" == *.*.* ]] || version="$version.0"
        rustup run "$version" rustc --version >/dev/null 2>&1 || {
          printf 'MISSING TOOL: Rust toolchain %s\n' "$version" >&2; missing=1;
        }
        break
      fi
    done < "${BASH_SOURCE[0]%/*}/../Cargo.toml"
    if installed=$(rustup target list --installed); then
      for target in thumbv7em-none-eabihf wasm32-unknown-unknown aarch64-unknown-linux-gnu x86_64-pc-windows-gnu; do
        if [[ $'\n'"$installed"$'\n' != *$'\n'"$target"$'\n'* ]]; then
          printf 'MISSING TOOL: %s\n' "$target" >&2
          missing=1
        fi
      done
    else
      printf 'MISSING TOOL: rustup target list --installed\n' >&2
      missing=1
    fi
  fi
  if command -v cargo >/dev/null 2>&1; then
    cargo fmt --version >/dev/null 2>&1 || { printf 'MISSING TOOL: rustfmt\n' >&2; missing=1; }
    cargo clippy --version >/dev/null 2>&1 || { printf 'MISSING TOOL: clippy\n' >&2; missing=1; }
  fi
  if command -v perl >/dev/null 2>&1; then
    for tool in FFI::Platypus Test2::V0; do
      perl -M"$tool" -e1 2>/dev/null || { printf 'MISSING TOOL: %s\n' "$tool" >&2; missing=1; }
    done
  fi
  if command -v python3 >/dev/null 2>&1; then
    for tool in pytest pip venv; do
      python3 -c "import $tool" 2>/dev/null || { printf 'MISSING TOOL: %s\n' "$tool" >&2; missing=1; }
    done
  fi
  if command -v Rscript >/dev/null 2>&1; then
    for tool in testthat codetools; do
      Rscript -e "if (!requireNamespace('$tool', quietly = TRUE)) quit(status = 1)" >/dev/null 2>&1 || {
        printf 'MISSING TOOL: %s\n' "$tool" >&2; missing=1;
      }
    done
  fi
  if command -v node >/dev/null 2>&1; then
    for tool in @types/node/package.json typescript-eslint; do
      NODE_PATH="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}/node_modules" node -e 'require.resolve(process.argv[1])' "$tool" >/dev/null 2>&1 || {
        printf 'MISSING TOOL: %s\n' "$tool" >&2; missing=1;
      }
    done
  fi
  [ "$missing" -eq 0 ]
}
export -f missing_tool require_tool
require_tools aarch64-linux-gnu-gcc c++ cargo cc clang-tidy cppcheck dotnet g++ gcc go \
  gofumpt goimports golangci-lint nm node perl perlcritic perltidy podchecker prove python3 \
  qemu-aarch64 ruff rustup rustc staticcheck tsc maturin pyright R Rscript \
  gnatcheck gnatformat gnatprove gprbuild gprls mh_style mh_lint mh_metric mkoctfile octave \
  eslint prettier javac java javadoc jar gfortran fpm cobc kotlinc php swift wine x86_64-w64-mingw32-gcc \
  ar as awk bash basename cat chmod cmp cp cut date diff dirname env find git grep gzip \
  head ld ln ls mkdir mktemp mv nice readlink sed sh sort tail tar tee timeout touch tr uname wc
cd "$(dirname "$0")/.."
# A review may select language steps only after the prerequisites pass.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "repository basics: files, versions, workflows, links, words, package"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py
step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
uses_line='^[[:space:]]*(-[[:space:]]*)?uses:'
pinned_action='^[[:space:]]*(-[[:space:]]*)?uses:[[:space:]]+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_./-]+)?@[[:xdigit:]]{40} # [^[:space:]].*$'
for workflow in .github/workflows/*.yml; do
  [ -e "$workflow" ] || continue
  while IFS= read -r line || [ -n "$line" ]; do
    if [[ "$line" =~ $uses_line ]] && ! [[ "$line" =~ $pinned_action ]]; then
      fail "$workflow: workflow actions must use a full commit hash and # TAG: $line"
    fi
  done < "$workflow"
done

step "wheels.yml: py-v* trigger, publish job, trusted publishing, pinned actions"
python3 -I - .github/workflows/wheels.yml <<'PY'
import re
import sys
from pathlib import Path

path = Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
lines = text.splitlines()


def fail(message):
    sys.exit(f"gate: ERROR: {path}: {message}")


def block(name, indent):
    # Lines of a top-level job (indent 2) or of the on: block, from its key to the next key of the same indent.
    start = None
    for i, line in enumerate(lines):
        if line == " " * indent + name + ":":
            start = i
            break
    if start is None:
        return None
    out = []
    for line in lines[start + 1:]:
        if line and not line.startswith(" " * (indent + 1)) and not line.startswith("#"):
            break
        out.append(line)
    return "\n".join(out)


triggers = block("on", 0)
if triggers is None:
    fail("no on: block")
tags = re.findall(r'tags:\s*\[(.*?)\]', triggers)
if tags != ['"py-v*"']:
    fail("the tag trigger must be exactly py-v*")
if "workflow_dispatch" not in triggers:
    fail("workflow_dispatch trigger missing")
jobs_start = lines.index("jobs:")
job_names = [m.group(1) for line in lines[jobs_start + 1:] for m in [re.match(r"^  ([A-Za-z0-9_-]+):\s*$", line)] if m]
if "publish" not in job_names:
    fail("job publish missing")
publish = block("publish", 2)
build_jobs = [j for j in job_names if j != "publish"]
needs = re.search(r"^    needs:\s*(.+)$", publish, re.MULTILINE)
if not needs or not set(x.strip() for x in needs.group(1).strip("[]").split(",")) <= set(build_jobs) or not build_jobs:
    fail("publish must need the build jobs")
if not re.search(r"^    environment:\s*\n\s+name:\s*pypi\s*\n\s+url:\s*https://pypi\.org/p/pyrmathmaterialsoptical\s*$", publish, re.MULTILINE):
    fail("publish environment must be pypi with the pyrmathmaterialsoptical url")
if "startsWith(github.ref, 'refs/tags/py-v')" not in publish:
    fail("publish must run only on refs/tags/py-v")
if "python/pyproject.toml" not in publish or "pypa/gh-action-pypi-publish@" not in publish:
    fail("publish needs the version check and pypa/gh-action-pypi-publish")
if "pattern: wheels-*" not in publish or "merge-multiple: true" not in publish:
    fail("publish must download the wheels-* artifacts merged")
for name in build_jobs:
    if "id-token" in (block(name, 2) or ""):
        fail(f"job {name} must not set id-token")
if "id-token: write" not in publish:
    fail("publish must set id-token: write")
if sum(1 for line in lines if "id-token:" in line) != 1:
    fail("id-token must appear only in publish")
for line in lines:
    if re.match(r"^\s*(-\s*)?uses:", line) and not re.search(r"@[0-9a-f]{40} # \S", line):
        fail(f"action not pinned by a full commit hash with a version comment: {line.strip()}")
for retired in ("macos-13", "macos-14"):
    if retired in text:
        fail(f"{path} names retired runner {retired}; use macos-15-intel or macos-15")
for other in sorted(Path(".github/workflows").glob("*.yml")):
    other_text = other.read_text(encoding="utf-8")
    for retired in ("macos-13", "macos-14"):
        if re.search(rf"{retired}(?![0-9])", other_text):
            fail(f"{other} names retired runner {retired}; use macos-15-intel or macos-15")
for extra in ("sdist", "freethreaded"):
    body = block(extra, 2)
    if body is None:
        fail(f"job {extra} missing")
    names = re.findall(r"^\s+name: (extra-.+)$", body, re.MULTILINE)
    if not names or len(names) != len(re.findall(r"upload-artifact@", body)):
        fail(f"every artifact of job {extra} must be named extra-*")
print("wheels workflow: py-v* trigger, publish job with pypi trusted publishing")
PY

step "python version: python/pyproject.toml equals the root Cargo.toml"
python3 -I - <<'PY'
import sys
import tomllib
from pathlib import Path

try:
    crate = tomllib.loads(Path("Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    python = tomllib.loads(Path("python/pyproject.toml").read_text(encoding="utf-8"))["project"]["version"]
except (OSError, KeyError, tomllib.TOMLDecodeError) as error:
    sys.exit(f"gate: ERROR: python version: {error}")
if python != crate:
    sys.exit(f"gate: ERROR: python/pyproject.toml version {python} differs from Cargo.toml version {crate}")
print(f"python version {python} equals the crate version")
PY

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY'
import json
import re
import sys
from pathlib import Path


def require(condition, message):
    if not condition:
        raise ValueError(message)


try:
    citation = Path("CITATION.cff").read_text(encoding="utf-8")
    # Read scalar fields in this repository's CFF layout, not a general YAML parser.
    fields = dict(re.findall(r"^([a-z-]+):[ \t]*(.*)$", citation, re.MULTILINE))
    require(fields.get("cff-version") == "1.2.0", "CFF version must be 1.2.0")
    title = fields.get("title", "").strip('"')
    require(bool(title.strip()), "CFF title must be present")
    require(fields.get("license") == '"MIT OR Apache-2.0"', "CFF license must be MIT OR Apache-2.0")
    for key in ("orcid", "doi", "date-released"):
        require(key not in fields or fields[key] == '""', f"CFF {key} must be absent or empty")
    # Reference identifiers belong to cited works; preserve them. Only owners stay blank.
    section = ""
    for line in citation.splitlines():
        if line and not line[0].isspace() and not line.startswith("#"):
            section = line.split(":", 1)[0]
        owner = re.match(r'\s+(?:-\s+)?orcid:\s*(.*)$', line)
        if section == "authors" and owner:
            require(owner[1] == '""', "CFF author orcid must be empty")
    metadata = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
    require(metadata["title"] == title, "release titles must match")
    require(metadata["license"] == "MIT OR Apache-2.0", "Zenodo license must be MIT OR Apache-2.0")
    for key in ("doi", "publication_date"):
        require(metadata[key] == "", f"Zenodo {key} must be empty")
    creators = metadata["creators"]
    require(isinstance(creators, list) and bool(creators), "Zenodo creators must be a nonempty list")
    for creator in creators:
        require(creator["orcid"] == "", "Zenodo creator orcid must be empty")
except (OSError, ValueError, KeyError, TypeError) as error:
    sys.exit(f"gate: ERROR: release files: {error}")
PY

step "crates.io package: file list and size"
python3 -I - <<'PY'
import os
import subprocess
import sys
import tarfile
import tempfile

# Extra paths of the Cargo.toml include list beyond src/, tests/ and examples/.
EXTRA = ("benches", "tools/oracle/gen_plain_api.rs")
ALLOWED = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/")
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000


def fail(message):
    sys.exit(f"gate: ERROR: crates.io package: {message}")


def allowed(path):
    if path in ALLOWED or path in EXTRA or path.startswith(FOLDERS):
        return True
    return any(path.startswith(extra.rstrip("/") + "/") for extra in EXTRA)


try:
    listed = subprocess.run(
        ["cargo", "package", "--list", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
except OSError as error:
    fail(f"cannot run cargo package --list: {error}")
if listed.returncode != 0:
    fail(f"cargo package --list failed (exit {listed.returncode}): {listed.stderr.strip()}")
paths = [line.strip() for line in listed.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        fail(f"path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        fail(f"required path missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if os.path.isfile(path):
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    fail(f"archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PY

step "crates.io package: tests run from the unpacked package (no python3, node or git)"
pkg_tmp=$(mktemp -d "${TMPDIR:-/tmp}/matopt-pkg.XXXXXX") || fail "cannot make a temporary folder"
repo_root=$(pwd)
cargo package --no-verify --allow-dirty --offline --config "patch.crates-io.ricemath-core.path=\"$repo_root/vendor/generated/num-core\"" || fail "cargo package failed"
python3 -I - "$repo_root" "$pkg_tmp" <<'PY'
import sys
import tarfile
from pathlib import Path

root, tmp = Path(sys.argv[1]), Path(sys.argv[2])
crates = sorted((root / "target" / "package").glob("ricemath-materials-optical-*.crate"))
if len(crates) != 1:
    sys.exit(f"gate: ERROR: want one .crate file of ricemath-materials-optical, found {len(crates)}")
(tmp / "unpacked").mkdir()
with tarfile.open(crates[0], "r:gz") as tar:
    tar.extractall(tmp / "unpacked", filter="data")
PY
# The test files bake in CARGO_MANIFEST_DIR; a build of an older unpack must not be reused.
python3 -I -c 'import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$repo_root/target/package-test"
mkdir "$pkg_tmp/bin"
for tool in cargo rustc cc gcc ld as ar; do
  found=$(command -v "$tool" || true)
  if [ -n "$found" ]; then ln -s "$found" "$pkg_tmp/bin/$tool"; fi
done
for tool in python3 node git; do
  printf '#!/bin/sh\necho "%s is not available in the package test" >&2\nexit 127\n' "$tool" > "$pkg_tmp/bin/$tool"
  chmod +x "$pkg_tmp/bin/$tool"
done
pkg_dirs=("$pkg_tmp"/unpacked/ricemath-materials-optical-*)
pkg_log="$pkg_tmp/test.log"
pkg_status=0
(
  cd "${pkg_dirs[0]}" || exit 1
  unset RICEMATH_REPO_TESTS
  PATH="$pkg_tmp/bin" CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" CARGO_TARGET_DIR="$repo_root/target/package-test" \
    cargo test --offline --config "patch.crates-io.ricemath-core.path=\"$repo_root/vendor/generated/num-core\"" >"$pkg_log" 2>&1
) || pkg_status=$?
if [ "$pkg_status" -ne 0 ]; then
  cat "$pkg_log"
  rm -rf "$pkg_tmp"
  fail "tests of the unpacked package failed (exit $pkg_status)"
fi
pkg_total=$(python3 -I - "$pkg_log" <<'PY'
import re
import sys
from pathlib import Path

text = Path(sys.argv[1]).read_text(encoding="utf-8", errors="replace")
print(sum(int(n) for n in re.findall(r"^test result: ok\. (\d+) passed", text, re.MULTILINE)))
PY
)
rm -rf "$pkg_tmp"
echo "unpacked package: $pkg_total tests passed"
if [ "$pkg_total" -eq 0 ]; then fail "unpacked package ran 0 tests"; fi

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "bibliography register: every public function has its sources and method (standard-library check)"
python3 -I tools/bibliography.py --check

step "user text: no plan row, no task name, no Row or task before a task name (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "GitHub Actions pins are 40-hex shas and not the nonexistent publish commit (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py

step "npm workflow: publish only from an npm-v* tag and environment npm, manual run is a dry run (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml
python3 -I tools/check_wheels_arch.py --self-test
python3 -I tools/check_wheels_arch.py .github/workflows/wheels.yml

step "third-party notices: NOTICE holds the licence texts of the compiled crates"
python3 -I tools/third_party_notices.py --check

step "NOTICE copies: npm package and C archive carry the root NOTICE"
grep -q "NOTICE" wasm/build-npm.sh && grep -q "\"NOTICE\"" wasm/js/package.json && grep -q "NOTICE" .github/workflows/c-release.yml || fail "npm or C archive lacks NOTICE"

step "shared number crate: checked copy matches its SNAPSHOT"
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/check_core_snapshot.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check
python3 -I tools/lint/check_lints.py --self-test
step "every public function has Usage, Examples, See also (and Errors) rustdoc sections"
python3 -I tools/lint/check_fn_docs.py
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "No C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "No JavaScript files"; fi
for f in $JS_FILES; do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if [ -n "$(git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/' || true)" ]; then fail "old Python name prefix: rename to pyrmath"; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "minimum supported Rust version"
MSRV=$(sed -n 's/^rust-version = "\([0-9.]*\)"$/\1/p' Cargo.toml)
if [ -z "$MSRV" ]; then fail "Cargo.toml has no readable rust-version"; fi
if [[ "$MSRV" != *.*.* ]]; then MSRV_TOOLCHAIN="${MSRV}.0"; else MSRV_TOOLCHAIN="$MSRV"; fi
if rustup run "$MSRV_TOOLCHAIN" rustc --version >/dev/null 2>&1; then
  RUSTUP_TOOLCHAIN="$MSRV_TOOLCHAIN" CARGO_TARGET_DIR=target/msrv \
    cargo check --offline --locked --release --workspace --lib
else
  missing_tool "Rust toolchain $MSRV_TOOLCHAIN"
fi

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report equals docs/validation-report.json"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo test --features simd (AVX2 kernels, forced scalar kernel)"
cargo test --offline --locked $J --features simd
cargo clippy --offline --locked $J --all-targets --features simd -- -D warnings

step "aarch64 NEON kernels: clippy and batch tests under qemu-aarch64"
cargo clippy --offline --locked $J --all-targets --features simd --target aarch64-unknown-linux-gnu -- -D warnings
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu" \
  cargo test --offline --locked $J --features simd --target aarch64-unknown-linux-gnu --test batch

step "cargo test --no-default-features --features simd (scalar without std)"
cargo test --offline --locked $J --no-default-features --features simd

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
for fixture_copy in go/testdata/fixtures/*; do
  fixture_name=${fixture_copy##*/}
  cmp -s "$fixture_copy" "tests/fixtures/$fixture_name" || fail "$fixture_copy differs from tests/fixtures/$fixture_name"
done
for fixture_file in tests/fixtures/*; do
  test -f "go/testdata/fixtures/${fixture_file##*/}" || fail "$fixture_file has no copy in go/testdata/fixtures/"
done
(cd go && go build ./... && go vet ./...)

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(cd go && staticcheck ./...)
(cd go && GOLANGCI_LINT_CACHE="${GOLANGCI_LINT_CACHE:-${TMPDIR:-/tmp}/golangci-lint-cache}" golangci-lint run ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  go_os=${pair%/*}; go_arch=${pair#*/}
  (cd go && CGO_ENABLED=0 GOOS="$go_os" GOARCH="$go_arch" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
go_tmp=$(mktemp -d)
# Check the working tree, including the changes being validated, without requiring Git archive.
tar -cf - go | tar -xf - -C "$go_tmp"
(
  cd "$go_tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/materials-optical
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
rm -rf "$go_tmp"

source ada/gate.sh

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
python3 -I tools/gen_measured_header.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-materials-optical-capi
mkdir -p target/capi
source java/gate.sh
source csharp/gate.sh
step "C#: pack the NuGet package and replay the tests against it"
bash csharp/pack.sh
source cobol/gate.sh

step "C library: header names equal the exported symbols"
nm -D --defined-only target/release/libricemath_materials_optical_capi.so | awk '$3 ~ /^rm_materials_?optical_/ {print $3}' | sort > target/capi/exported.txt
sed -n 's/^[^/]*\(rm_materials_\{0,1\}optical_[a-z0-9_]*\)(.*/\1/p' capi/include/ricemath_materialsoptical.h capi/include/ricemath_materials_optical_uncertain.h | sort > target/capi/declared.txt
diff -u target/capi/declared.txt target/capi/exported.txt
python3 -I tools/check_language_functions.py --exports target/release/libricemath_materials_optical_capi.so
step "C library: header is valid C99 and C++11"
printf '#include "ricemath_materialsoptical.h"\n' > target/capi/header.c
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -fsyntax-only target/capi/header.c
c++ -std=c++11 -Wall -Wextra -Werror -pedantic -I capi/include -x c++ -fsyntax-only target/capi/header.c
printf '#include "ricemath_materials_optical_uncertain.h"\n' > target/capi/header_u.c
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -fsyntax-only target/capi/header_u.c
c++ -std=c++11 -Wall -Wextra -Werror -pedantic -I capi/include -x c++ -fsyntax-only target/capi/header_u.c

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_materials_optical_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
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

step "C library: parts list and pkg-config file of the C package"
pkg_tmp=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-materials-optical-capi "$pkg_tmp/capi.cdx.json"
test -s "$pkg_tmp/capi.cdx.json"
mkdir -p "$pkg_tmp/pkg/include" "$pkg_tmp/pkg/lib"
cp capi/include/*.h "$pkg_tmp/pkg/include/"
cp target/release/libricemath_materials_optical_capi.so "$pkg_tmp/pkg/lib/"
python3 -I tools/c_pkg_config.py "$pkg_tmp/pkg" ricemath_materials_optical_capi
PKG_CONFIG_PATH="$pkg_tmp/pkg/lib/pkgconfig" pkg-config --exists ricemath_materials_optical_capi
# shellcheck disable=SC2046
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c $(PKG_CONFIG_PATH="$pkg_tmp/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_materials_optical_capi) -Wl,-rpath,"$pkg_tmp/pkg/lib" -o "$pkg_tmp/example-pc"
LC_ALL=C "$pkg_tmp/example-pc" > "$pkg_tmp/example-pc.txt"
diff -u target/capi/example-expected.txt "$pkg_tmp/example-pc.txt"

source fortran/gate.sh

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release -p ricemath-materials-optical-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_materials_optical_wasm.wasm target/wasm/
node wasm/tests/check-types.mjs
cargo run --offline --locked $J --quiet -p ricemath-materials-optical-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/fixture_results.tsv
node --test wasm/tests/readme.mjs
node --test wasm/tests/measured.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example-expected.txt
test -s target/wasm/example-expected.txt
node wasm/js/example.mjs target/wasm/ricemath_materials_optical_wasm.wasm > target/wasm/example-actual.txt
diff -u target/wasm/example-expected.txt target/wasm/example-actual.txt

step "fresh independent verification through C/Python and WebAssembly bindings"
SVERIF_BINDINGS=1 PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_MATERIALS_OPTICAL_LIB="$PWD/target/release/libricemath_materials_optical_capi.so" cargo test --offline --locked $J --test sverif given_fresh_binding_calls

step "Python: ruff check and ruff format --check (python/)"
# tools/lint/ruff.toml selects ALL and lists the ignores. CLI --select ALL re-enables ignored INP001.
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
step "Python pyo3: fmt, clippy and build of python/pyo3 (module pyrmathmaterialsoptical._native_pyo3)"
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3 --all-targets -- -D warnings
cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3
mkdir -p target/pyo3/module
cp target/pyo3/release/lib_native_pyo3.so target/pyo3/module/_native_pyo3.abi3.so
step "Python: package tests under pytest (ctypes over the C library, pyo3 error classes)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-materials-optical-wasm --example fixture_results > target/python/fixture_results.tsv
RICEMATH_MATERIALS_OPTICAL_PYO3="$PWD/target/pyo3/module" PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_MATERIALS_OPTICAL_LIB="$PWD/target/release/libricemath_materials_optical_capi.so" RICEMATH_MATERIALS_OPTICAL_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
step "Python: public names are completely typed (pyright --verifytypes, 100 percent)"
require_tool pyright
PYTHONPATH=python pyright --verifytypes pyrmathmaterialsoptical --ignoreexternal
step "Python: wheel build, install and replay"
# maturin builds the wheel (python/pyproject.toml): the pyo3 module and the ctypes layer with its C library.
# The wheel layout can also be built without the optional maturin Python module.
bash tools/python/stage_licences.sh
mkdir -p python/pyrmathmaterialsoptical/_lib
cp target/release/libricemath_materials_optical_capi.so python/pyrmathmaterialsoptical/_lib/
# A new folder per run, so the check counts only the wheel of this run and the virtual environment is fresh.
wheel_dir="target/wheels/$(date +%Y%m%dT%H%M%S)-$$"
mkdir -p "$wheel_dir"
if python3 -c 'import maturin, pip' 2>/dev/null; then
  echo "wheel builder: maturin"
  CARGO_TARGET_DIR="$PWD/target/pyo3" python3 -m pip wheel --no-deps --no-build-isolation --no-index -w "$wheel_dir" ./python
else
  echo "wheel builder: tools/wheel.py (program-only maturin installation)"
  python3 -I tools/wheel.py build python target/pyo3/module/_native_pyo3.abi3.so "$wheel_dir"
fi
wheels=("$wheel_dir"/*.whl)
[ "${#wheels[@]}" -eq 1 ] || fail "expected exactly one wheel in $wheel_dir: ${wheels[*]}"
wheel_file="${wheels[0]}"
python3 -I tools/python/check_wheel_licences.py "$wheel_dir" || fail "wheel licence files differ from the root (tools/python/check_wheel_licences.py)"
case "$(basename "$wheel_file")" in
  pyrmathmaterialsoptical-0.1.2-cp311-abi3-*.whl) ;;
  *) fail "unexpected wheel name (want cp311-abi3): $wheel_file" ;;
esac
python3 -I -c 'import sys, zipfile; names = zipfile.ZipFile(sys.argv[1]).namelist(); need = ("pyrmathmaterialsoptical/_lib/libricemath_materials_optical_capi.", "pyrmathmaterialsoptical/_native_pyo3.", "pyrmathmaterialsoptical/_native.py"); sys.exit(0 if all(any(n.startswith(p) for n in names) for p in need) else f"wheel lacks one of {need}")' "$wheel_file"
python3 -I -c 'import sys, zipfile; z = zipfile.ZipFile(sys.argv[1]); root = sys.argv[2]; bad = []
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    own = [n for n in z.namelist() if n.endswith("/licenses/" + name)]
    if len(own) != 1 or z.read(own[0]) != open(name, "rb").read(): bad.append(name)
sys.exit(0 if not bad else f"wheel licence files differ from the root: {bad}")' "$wheel_file" .
python3 -m venv --without-pip --system-site-packages "$wheel_dir/venv"
if "$wheel_dir/venv/bin/python" -c 'import pip' 2>/dev/null; then
  "$wheel_dir/venv/bin/python" -m pip install --quiet --no-deps --no-index "$wheel_file"
else
  "$wheel_dir/venv/bin/python" -I tools/wheel.py install "$wheel_file"
fi
mkdir -p target/wheel-run
# Outside python/, with no library path, no PYTHONPATH and no pyo3 folder: the installed wheel loads its own modules.
(cd target/wheel-run && env -u RICEMATH_MATERIALS_OPTICAL_LIB -u PYTHONPATH -u RICEMATH_MATERIALS_OPTICAL_PYO3 PYTHONDONTWRITEBYTECODE=1 RICEMATH_MATERIALS_OPTICAL_WHEEL=1 RICEMATH_MATERIALS_OPTICAL_RESULTS="$OLDPWD/target/python/fixture_results.tsv" "$OLDPWD/$wheel_dir/venv/bin/python" -m pytest -q -p no:cacheprovider --rootdir . "$OLDPWD/python/tests/test_replay.py" "$OLDPWD/python/tests/test_pyo3_wheel.py")
step "Python: keep.rs lists every exported C function (tools/gen_keep.py --check)"
python3 -I tools/gen_keep.py --check
step "Python: free-threaded feature of python/pyo3 compiles with the normal Python"
cargo check --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3 --no-default-features --features free-threaded
step "Python: source package holds the Rust sources and no built library; install without _lib/ and replay"
require_tool maturin
  sdist_dir="target/sdist/$(date +%Y%m%dT%H%M%S)-$$"
  mkdir -p "$sdist_dir"
  bash tools/python/build_sdist.sh "$sdist_dir"
  python3 -I - "$sdist_dir" <<'PY'
import sys
import tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("*.tar.gz"))
if len(archives) != 1:
    sys.exit(f"gate: ERROR: want one source package in {sys.argv[1]}, found {archives}")
with tarfile.open(archives[0]) as tar:
    names = [n.split("/", 1)[1] for n in tar.getnames() if "/" in n]
bad = [n for n in names if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if bad:
    sys.exit(f"gate: ERROR: the source package holds built files: {bad}")
need = ("src/lib.rs", "capi/src/lib.rs", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs",
        "Cargo.lock", "python/pyo3/Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE")
missing = [n for n in need if n not in names]
if missing:
    sys.exit(f"gate: ERROR: the source package lacks {missing}")
if any(n.startswith("pyrmathmaterialsoptical/_lib") for n in names):
    sys.exit("gate: ERROR: the source package holds _lib/")
print(f"source package {archives[0].name}: {len(names)} files, no built library")
PY
  bash tools/python/sdist_install_check.sh "$sdist_dir" target/python/fixture_results.tsv

perl_files() { find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort; }
step "Perl: perl -c and podchecker (perl/)"
for f in $(perl_files); do perl -Iperl/lib -c "$f" || exit 1; done
for f in $(find perl -type f -name '*.pm' | sort); do
  out=$(podchecker -warnings -warnings "$f" 2>&1) || { echo "$out"; exit 1; }
  if printf '%s\n' "$out" | grep -q '^\*\*\* \(ERROR\|WARNING\)'; then echo "$out"; exit 1; fi
done
step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perlcritic --profile perl/.perlcriticrc $(perl_files)
if grep -rnE '## *no critic' perl | grep -vE '## *no critic *\([A-Za-z:]+\) -- .+'; then
  echo "a no critic line needs a named policy and a reason"; exit 1
fi
step "Perl: perltidy -st shows no change"
for f in $(perl_files); do perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" - || exit 1; done
step "Perl: tests and standalone CPAN tarball under prove"
cargo build --offline --locked $J --release -p ricemath-materials-optical-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-materials-optical-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_MATERIALS_OPTICAL_LIB="$PWD/target/release/libricemath_materials_optical_capi.so" RICEMATH_MATERIALS_OPTICAL_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t


for tool in mh_style mh_lint mh_metric mkoctfile octave; do
  require_tool "$tool"
done

step "R: install r/ into a temporary library, run testthat (r/tests)"
require_tool Rscript
require_tool R
Rscript -e 'if (!requireNamespace("testthat", quietly = TRUE)) quit(status = 1)' || missing_tool testthat
cargo build --offline --locked $J --release -p ricemath-materials-optical-capi
mkdir -p target/r
cargo run --offline --locked $J --quiet -p ricemath-materials-optical-wasm --example fixture_results > target/r/fixture_results.tsv
R_WORK=$(mktemp -d)
cp -r r "$R_WORK/r"
mkdir -p "$R_WORK/lib"
RICEMATH_CAPI_INCLUDE="$PWD/capi/include" RICEMATH_CAPI_LIB="$PWD/target/release" R CMD INSTALL --no-docs --library="$R_WORK/lib" "$R_WORK/r"
RICEMATH_MATERIALS_OPTICAL_RESULTS="$PWD/target/r/fixture_results.tsv" R_LIBS="$R_WORK/lib" Rscript -e 'library(testthat); library(ricemathmaterialsoptical); res <- test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)'
step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
bad=$(grep -rnE 'mh:ignore_style([^-]|-[^-]|$)|pragma Justify\([^,]*,[^,]*\)' matlab --include='*.m' --exclude-dir=generated || true)
if [ -n "$bad" ]; then echo "lint exception without a reason: $bad"; exit 1; fi
for t in mh_style mh_lint mh_metric; do
  if [ "$t" = mh_metric ]; then "$t" --ci matlab; else "$t" matlab; fi
done

step "MATLAB: MEX gateway C lint"
OCT_INC="$(mkoctfile -p OCTINCLUDEDIR)"
M_FLAGS="-std=c99 -Icapi/include -Imatlab/src -Imatlab/generated -isystem $OCT_INC"
gcc $M_FLAGS -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- $M_FLAGS
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-materials-optical-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_materials_optical_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_materialsoptical_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-materials-optical-wasm --example fixture_results > target/matlab/fixture_results.tsv
# Package-build tests require their temporary output to be outside the checkout.
TMPDIR=/tmp RICEMATH_MATERIALS_OPTICAL_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
PATH="$JS_TOOLS/node_modules/.bin:$PATH"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  fail "excel/tools/addin.mjs missing"
fi

step "Excel: tsc --strict --noEmit"
if command -v tsc >/dev/null 2>&1; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/src/*.ts excel/tests/*.ts
  else
    missing_tool @types/node
  fi
else
  missing_tool tsc
fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
python3 - <<'EXCEL_LINT'
from pathlib import Path
import re

for path in sorted(Path("excel").rglob("*")):
    if path.suffix not in {".ts", ".js", ".mjs"}:
        continue
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if re.search(r"^\s*(?://|/\*|\*)\s*eslint-disable", line) and not re.fullmatch(
            r"\s*// eslint-disable-next-line [@\w/-]+(?:,\s*[@\w/-]+)* -- \S.*", line
        ):
            raise SystemExit(f"{path}:{number}: eslint-disable needs named rules and -- <reason>")
EXCEL_LINT
if command -v eslint >/dev/null 2>&1 && [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
else
  missing_tool "eslint or typescript-eslint"
fi
if command -v prettier >/dev/null 2>&1; then
  prettier --config excel/package.json --check excel
else
  missing_tool prettier
fi

step "Excel: manifest check"
if command -v node >/dev/null 2>&1 && [ -f excel/manifest.xml ] && [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs check-manifest
else
  fail "Excel manifest or add-in script missing"
fi

step "Excel: custom functions under Node over the wasm module"
if command -v node >/dev/null 2>&1 && [ -f target/wasm/ricemath_materials_optical_wasm.wasm ]; then
  RICEMATH_MATERIALS_OPTICAL_WASM="$PWD/target/wasm/ricemath_materials_optical_wasm.wasm" RICEMATH_MATERIALS_OPTICAL_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
else
  fail "Excel WebAssembly artifact missing"
fi

step "Excel: add-in build"
if command -v node >/dev/null 2>&1 && command -v tsc >/dev/null 2>&1 && [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  fail "Excel add-in build prerequisites missing"
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Icapi/include -Iexcel-xll/src"
XLL_LIB="target/$XLL_TARGET/release/libricemath_materials_optical_capi.a"
step "XLL: capi static library (windows-gnu)"
require_tool "$XLL_CC"
{
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-materials-optical-capi
}
step "XLL: cross build with -Werror"
require_tool "$XLL_CC"
{
  mkdir -p target/xll
  NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-materials-optical-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/^.*native-static-libs: //p' | tail -n 1)
  [ -n "$NATIVE" ] || NATIVE="-lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt"
  # shellcheck disable=SC2086
  $XLL_CC $XLL_FLAGS -shared -static-libgcc excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_materialsoptical.xll && $XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c excel-xll/tests/replay.c excel-xll/tests/docs.c excel-xll/tests/uref.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
}
step "XLL: clang-tidy and cppcheck"
require_tool "$XLL_CC"
{
  MINGW_INC="$(dirname "$(command -v "$XLL_CC")")/../x86_64-w64-mingw32/include"
  if command -v clang-tidy >/dev/null 2>&1; then
    for f in excel-xll/src/xll.c excel-xll/tests/*.c; do clang-tidy --config-file=excel-xll/.clang-tidy --quiet "$f" -- --target=x86_64-w64-mingw32 -isystem "$MINGW_INC" -std=c11 -Icapi/include -Iexcel-xll/src; done
  else missing_tool clang-tidy; fi
  if command -v cppcheck >/dev/null 2>&1; then
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -D_WIN64 -D_Thread_local= -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/*.c
  else missing_tool cppcheck; fi
}
step "XLL: UDF harness under wine"
require_tool wine
{
  cargo run --offline --locked $J --quiet -p ricemath-materials-optical-wasm --example fixture_results > target/xll/fixture_results.tsv
  WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_materialsoptical.xll target/xll/fixture_results.tsv tests/fixtures
}
step "Kotlin package tests"
if [ ! -f kotlin/gate.sh ]; then echo "Kotlin: no kotlin/gate.sh, the package is in preparation"
elif ! command -v kotlinc >/dev/null 2>&1; then missing_tool kotlinc
else bash kotlin/gate.sh; fi
step "PHP package tests"
if [ ! -f php/gate.sh ]; then echo "PHP: no php/gate.sh, the package is in preparation"
elif ! command -v php >/dev/null 2>&1; then missing_tool php
else bash php/gate.sh; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ ! -f vb/gate.sh ]; then echo "Visual Basic: no vb/gate.sh, the package is in preparation"
elif ! command -v dotnet >/dev/null 2>&1; then missing_tool dotnet
else bash vb/gate.sh; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done

step "user pages: every function has plain words, pages carry the Languages line and footer (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

printf '\nGATE GREEN\n'
