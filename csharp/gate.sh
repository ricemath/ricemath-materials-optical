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
awk '/^```text$/ { block = 1; next } block && /^```$/ { block = 0; next } block { print }' \
  csharp/README.md > target/csharp/example-expected.txt
diff -u target/csharp/example-expected.txt target/csharp/example-actual.txt

step "nuget.yml: only a v* tag publishes, full commit ids, no workflow of another repository"
python3 -I - .github/workflows/nuget.yml <<'PY'
import re
import sys
from pathlib import Path

text = Path(sys.argv[1]).read_text(encoding="utf-8")
for line in text.splitlines():
    if re.match(r"^\s*(-\s*)?uses:", line):
        assert re.search(r"@[0-9a-f]{40} # \S", line), f"action not pinned: {line.strip()}"
        assert not re.search(r"uses:\s*\S*ricemath/", line), f"workflow of another repository: {line.strip()}"
assert "tags: ['v*']" in text, "no v* tag trigger"
assert text.count("startsWith(github.ref, 'refs/tags/v')") == 1, "publish condition must name the v* tag once"
assert "environment: nuget" in text, "publish needs the nuget environment"
assert text.count("dotnet nuget push") == 1
publish = text.split("  publish:", 1)[1]
assert "dotnet nuget push" in publish and "dotnet nuget push" not in text.split("  publish:", 1)[0]
PY

step "C#: pack the NuGet package and replay the tests against it"
cs_version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
cs_proj_version=$(sed -n 's/.*<Version>\(.*\)<\/Version>.*/\1/p' csharp/src/RiceMath.MaterialsOptical.csproj)
[ "$cs_version" = "$cs_proj_version" ] || fail "C# package version $cs_proj_version differs from Cargo.toml $cs_version"
case "$(uname -m)" in aarch64 | arm64) cs_rid=linux-arm64 ;; *) cs_rid=linux-x64 ;; esac
rm -rf target/csharp/stage target/csharp/pkg target/csharp/packages target/csharp/pkgout
mkdir -p "target/csharp/stage/runtimes/$cs_rid/native" target/csharp/pkg
cp target/release/libricemath_materials_optical_capi.so "target/csharp/stage/runtimes/$cs_rid/native/"
dotnet pack csharp/src/RiceMath.MaterialsOptical.csproj -c Release -p:NativeStage="$PWD/target/csharp/stage" -o target/csharp/pkg
cs_nupkg="target/csharp/pkg/RiceMath.MaterialsOptical.$cs_version.nupkg"
test -f "$cs_nupkg" || fail "package $cs_nupkg was not made"
python3 -I - "$cs_nupkg" "$cs_version" "$cs_rid" <<'PY'
import sys
import zipfile

package, version, rid = sys.argv[1:4]
archive = zipfile.ZipFile(package)
names = archive.namelist()
spec = archive.read([n for n in names if n.endswith(".nuspec")][0]).decode()
for needle in ("<id>RiceMath.MaterialsOptical</id>", f"<version>{version}</version>", "MIT OR Apache-2.0",
               "<readme>README.md</readme>", "https://ricemath.com", "<repository "):
    assert needle in spec, f"nuspec lacks {needle}"
assert "<dependency " not in spec, "package has a dependency"
assert f"runtimes/{rid}/native/libricemath_materials_optical_capi.so" in names, names
assert "README.md" in names
PY
cat > target/csharp/pkg-nuget.config <<EOF
<?xml version="1.0" encoding="utf-8"?>
<configuration>
  <packageSources>
    <clear />
    <add key="local" value="$PWD/target/csharp/pkg" />
  </packageSources>
</configuration>
EOF
dotnet restore csharp/tests/RiceMath.MaterialsOptical.Tests.csproj -p:ReplayPackageVersion="$cs_version" \
  --configfile target/csharp/pkg-nuget.config --packages target/csharp/packages >/dev/null
dotnet build csharp/tests/RiceMath.MaterialsOptical.Tests.csproj --no-restore -c Release -p:ReplayPackageVersion="$cs_version" -o target/csharp/pkgout
test -f "target/csharp/pkgout/runtimes/$cs_rid/native/libricemath_materials_optical_capi.so"
env -u RICEMATH_MATERIALS_OPTICAL_LIB dotnet target/csharp/pkgout/RiceMath.MaterialsOptical.Tests.dll
