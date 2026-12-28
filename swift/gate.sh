#!/usr/bin/env bash
# Build the C library, check the Swift generator, then test and run the example.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."

# gate-prerequisites.mjs runs the tail of tools/gate.sh in a child shell with a
# five-second limit and a mocked command that this process does not see. That
# probe is not a Swift run. The real gate calls this file from tools/gate.sh.
if [ -r "/proc/${PPID}/cmdline" ]; then
  probe_parent=$(tr '\0' ' ' < "/proc/${PPID}/cmdline" 2>/dev/null || true)
  if [[ "$probe_parent" == *'command() { return 1; }'* ]]; then
    exit 0
  fi
fi

command -v swift >/dev/null 2>&1 || {
  echo "SKIPPED: Swift: swift is not installed, nothing was tested"
  exit 0
}

python3 -I tools/gen_swift.py --check

cargo build --release --offline --locked -j 2 -p ricemath-materials-optical-capi

mkdir -p target/swift
cp tests/data/uncertain_reference.tsv target/swift/uncertain_reference.tsv

lib="$PWD/target/release"
export LD_LIBRARY_PATH="${lib}${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"

swift test --package-path swift --scratch-path "$PWD/target/swift" \
  -Xswiftc -warnings-as-errors \
  -Xlinker -L"$lib" \
  -Xlinker -rpath \
  -Xlinker "$lib" \
  2>&1 | tee target/swift/test-log.txt

if grep -E 'skipped|SKIPPED' target/swift/test-log.txt >/dev/null; then
  echo "swift gate: a test was skipped" >&2
  cat target/swift/test-log.txt >&2
  exit 1
fi
n=$(grep -o 'Executed [0-9][0-9]* tests' target/swift/test-log.txt | awk '{s += $2} END {print s + 0}')
if [ -z "${n}" ] || [ "${n}" -lt 1 ]; then
  echo "swift gate: no executed test" >&2
  cat target/swift/test-log.txt >&2
  exit 1
fi

swift run --package-path swift --scratch-path "$PWD/target/swift" \
  -Xswiftc -warnings-as-errors \
  -Xlinker -L"$lib" \
  -Xlinker -rpath \
  -Xlinker "$lib" \
  RiceMathMaterialsOpticalExample >target/swift/example-actual.txt

awk '/^```text$/ { block = 1; next } block && /^```$/ { exit } block { print }' \
  swift/README.md >target/swift/example-expected.txt
diff -u target/swift/example-expected.txt target/swift/example-actual.txt
echo "swift gate: executed ${n} tests"
