# Sourced by tools/gate.sh after the C shared library build.
step "Java: required tools, release 22, lint, replay and documentation"
for java_tool in javac java javadoc jar; do require_tool "$java_tool"; done
mkdir -p target/java target/java-doc
javac -J-XX:-UsePerfData --release 22 -Xlint:all -Werror -d target/java \
  java/src/main/java/com/ricemath/materialsoptical/*.java \
  java/src/test/java/com/ricemath/materialsoptical/*.java
java -XX:-UsePerfData --enable-native-access=ALL-UNNAMED \
  -Dricemath.materials-optical.lib="$PWD/target/release/libricemath_materials_optical_capi.so" \
  -cp target/java com.ricemath.materialsoptical.BindingTest
java -XX:-UsePerfData --enable-native-access=ALL-UNNAMED -cp target/java \
  com.ricemath.materialsoptical.LoaderTest
javadoc -J-XX:-UsePerfData --release 22 -Xdoclint:all -Werror -quiet -d target/java-doc \
  java/src/main/java/com/ricemath/materialsoptical/*.java
java -XX:-UsePerfData --enable-native-access=ALL-UNNAMED \
  -Dricemath.materials-optical.lib="$PWD/target/release/libricemath_materials_optical_capi.so" \
  -cp target/java com.ricemath.materialsoptical.Example > target/java/example-actual.txt
awk '/^```text$/ { block = 1; next } block && /^```$/ { exit } block { print }' \
  java/README.md > target/java/example-expected.txt
diff -u target/java/example-expected.txt target/java/example-actual.txt
