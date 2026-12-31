#!/usr/bin/env bash
# Kotlin package gate. Run from anywhere; it works in a new clone.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
command -v kotlinc >/dev/null 2>&1 || { echo "MISSING TOOL: kotlinc" >&2; exit 1; }
fail() { echo "Kotlin gate: $1" >&2; exit 1; }
command -v javac >/dev/null 2>&1 || { echo "MISSING TOOL: javac" >&2; exit 1; }
command -v java >/dev/null 2>&1 || { echo "MISSING TOOL: java" >&2; exit 1; }
kotlin_lib="$(dirname "$(readlink -f "$(command -v kotlinc >/dev/null 2>&1 || { echo "MISSING TOOL: kotlinc" >&2; exit 1; }
stdlib="$kotlin_lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || fail "kotlin-stdlib.jar is not in $kotlin_lib"

echo "Kotlin: generated files are up to date"
python3 -I tools/gen_kotlin.py --check

echo "Kotlin: C library"
cargo build --release --offline --locked -p ricemath-materials-optical-capi
lib="$PWD/target/release/libricemath_materials_optical_capi.so"
[ -f "$lib" ] || fail "the C library was not built: $lib"

echo "Kotlin: compile"
mkdir -p target/kotlin
rm -rf target/kotlin/java target/kotlin/classes target/kotlin/tests target/kotlin/example
mkdir -p target/kotlin/java target/kotlin/classes target/kotlin/tests target/kotlin/example
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/materialsoptical/*.java
kotlinc -Werror -jvm-target 22 -cp target/kotlin/java -d target/kotlin/classes \
  kotlin/src/main/kotlin/com/ricemath/materialsoptical/kotlin/*.kt
kotlinc -Werror -jvm-target 22 -cp "target/kotlin/java:target/kotlin/classes" \
  -d target/kotlin/tests kotlin/src/test/kotlin/*.kt

cp_run="target/kotlin/tests:target/kotlin/classes:target/kotlin/java:$stdlib"
run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.materials-optical.lib="$lib" \
    -cp "$cp_run" TestMainKt "$@"
}
echo "Kotlin: tests"
run coverage
run errors
run replay tests/data/uncertain_reference.tsv
run page

echo "Kotlin: example of the page"
awk '/^```kotlin$/ { block = 1; next } block && /^```$/ { exit } block { print }' \
  kotlin/README.md > target/kotlin/example/Example.kt
awk '/^```text$/ { block = 1; next } block && /^```$/ { exit } block { print }' \
  kotlin/README.md > target/kotlin/example/expected.txt
kotlinc -Werror -jvm-target 22 -cp "target/kotlin/java:target/kotlin/classes" \
  -d target/kotlin/example target/kotlin/example/Example.kt
java --enable-native-access=ALL-UNNAMED -Dricemath.materials-optical.lib="$lib" \
  -cp "target/kotlin/example:$cp_run" ExampleKt > target/kotlin/example/actual.txt
diff -u target/kotlin/example/expected.txt target/kotlin/example/actual.txt
echo "Kotlin: ok"
