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
java -XX:-UsePerfData --enable-native-access=ALL-UNNAMED \
  -Dricemath.materials-optical.lib="$PWD/target/release/libricemath_materials_optical_capi.so" \
  -cp target/java com.ricemath.materialsoptical.UncertainTest
java -XX:-UsePerfData --enable-native-access=ALL-UNNAMED \
  -Dricemath.materials-optical.lib="$PWD/target/release/libricemath_materials_optical_capi.so" \
  -cp target/java com.ricemath.materialsoptical.ReplayTest tests/data/uncertain_reference.tsv
javadoc -J-XX:-UsePerfData --release 22 -Xdoclint:all -Werror -quiet -d target/java-doc \
  java/src/main/java/com/ricemath/materialsoptical/*.java
java -XX:-UsePerfData --enable-native-access=ALL-UNNAMED \
  -Dricemath.materials-optical.lib="$PWD/target/release/libricemath_materials_optical_capi.so" \
  -cp target/java com.ricemath.materialsoptical.Example > target/java/example-actual.txt
awk '/^```text$/ { block = 1; next } block && /^```$/ { exit } block { print }' \
  java/README.md > target/java/example-expected.txt
diff -u target/java/example-expected.txt target/java/example-actual.txt

step "Java: jar with the C library, replay from the jar, pom.xml"
# The jar holds the library of this platform only; the replay sets no property and no library path.
case "$(uname -s)" in
  Linux) java_os=linux; java_lib=libricemath_materials_optical_capi.so ;;
  Darwin) java_os=macos; java_lib=libricemath_materials_optical_capi.dylib ;;
  *) java_os=windows; java_lib=ricemath_materials_optical_capi.dll ;;
esac
case "$(uname -m)" in
  x86_64|amd64) java_arch=x86_64 ;;
  arm64|aarch64) java_arch=aarch64 ;;
  *) fail "Java jar: unsupported machine $(uname -m)" ;;
esac
java_stage=target/java-jar-stage
java_jar=target/java-jar/ricemath-materials-optical.jar
mkdir -p target/java-jar target/java-main "$java_stage/native/$java_os-$java_arch"
javac -J-XX:-UsePerfData --release 22 -Xlint:all -Werror -d target/java-main \
  java/src/main/java/com/ricemath/materialsoptical/*.java
cp "target/release/$java_lib" "$java_stage/native/$java_os-$java_arch/$java_lib"
jar --create --file "$java_jar" -C target/java-main . -C "$java_stage" native
jar --list --file "$java_jar" | grep -qx "native/$java_os-$java_arch/$java_lib" \
  || fail "Java jar: the library is not in the jar"
env -u RICEMATH_MATERIALS_OPTICAL_LIB java -XX:-UsePerfData --enable-native-access=ALL-UNNAMED \
  -cp "$java_jar:target/java" com.ricemath.materialsoptical.BindingTest
python3 -I java/check_pom.py java/pom.xml Cargo.toml
