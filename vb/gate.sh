#!/usr/bin/env bash
# Visual Basic: build the example and the tests over the C# assembly, run both, compare the page.
# tools/gate.sh runs this file at its end. It also works alone in a new clone.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

echo "== Visual Basic: build, tests and example"
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
cargo build --release --offline --locked -p ricemath-materials-optical-capi
lib="$PWD/target/release/libricemath_materials_optical_capi.so"
test -f "$lib"

# The replay data is in tests/fixtures and tests/data: the C# step reads the same committed files.
mkdir -p target/vb
rm -rf target/vb/nosrc target/vb/test-out target/vb/example-out
mkdir -p target/vb/nosrc
tests_proj=vb/tests/RiceMath.MaterialsOptical.Vb.Tests.vbproj
example_proj=vb/example/Example.vbproj
for proj in "$tests_proj" "$example_proj"; do
  dotnet restore "$proj" -p:RestoreSources="$PWD/target/vb/nosrc" >/dev/null
done
dotnet build "$tests_proj" --no-restore -c Release -warnaserror -o target/vb/test-out
dotnet build "$example_proj" --no-restore -c Release -warnaserror -o target/vb/example-out

RICEMATH_MATERIALS_OPTICAL_LIB="$lib" dotnet target/vb/test-out/RiceMath.MaterialsOptical.Vb.Tests.dll
RICEMATH_MATERIALS_OPTICAL_LIB="$lib" dotnet target/vb/example-out/Example.dll > target/vb/example-actual.txt

# The example and its output come from the page.
awk '/^```vb$/ { block = 1; next } block && /^```$/ { block = 0; next } block { print }' vb/README.md > target/vb/example-page.vb
awk '/^```text$/ { block = 1; next } block && /^```$/ { block = 0; next } block { print }' vb/README.md > target/vb/example-expected.txt
test -s target/vb/example-page.vb
diff -u target/vb/example-page.vb vb/example/Program.vb
diff -u target/vb/example-expected.txt target/vb/example-actual.txt
echo "Visual Basic: tests and example passed"
