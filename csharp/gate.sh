# Sourced by tools/gate.sh after the C shared library build.
step "C#: build, format, replay tests and example"
require_tool dotnet
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
mkdir -p target/csharp
dotnet restore csharp/tests/RiceMath.MaterialsOptical.Tests.csproj --configfile csharp/nuget.config >/dev/null
dotnet build csharp/tests/RiceMath.MaterialsOptical.Tests.csproj --no-restore -c Release -o target/csharp/out
dotnet format csharp/tests/RiceMath.MaterialsOptical.Tests.csproj --verify-no-changes --no-restore
RICEMATH_MATERIALS_OPTICAL_LIB="$PWD/target/release/libricemath_materials_optical_capi.so" \
  dotnet target/csharp/out/RiceMath.MaterialsOptical.Tests.dll
RICEMATH_MATERIALS_OPTICAL_LIB="$PWD/target/release/libricemath_materials_optical_capi.so" \
  dotnet target/csharp/out/RiceMath.MaterialsOptical.Tests.dll --example > target/csharp/example-actual.txt
awk '/^```text$/ { block = 1; next } block && /^```$/ { exit } block { print }' \
  csharp/README.md > target/csharp/example-expected.txt
diff -u target/csharp/example-expected.txt target/csharp/example-actual.txt
