# COBOL steps of the gate, sourced by tools/gate.sh (it defines step, fail, require_tool, $J).
require_tool cobc
test "$(cobc --version | sed -n '1s/^cobc (GnuCOBOL) \([0-9]*\)\..*/\1/p')" -ge 3 || fail "cobc must be GnuCOBOL 3 or later"

step "COBOL: release build of the C library"
cargo build --offline --locked $J --release -p ricemath-materials-optical-capi
mkdir -p target/cobol
COBOL_LINK="-L$PWD/target/release -Q -Wl,--no-as-needed -lricemath_materials_optical_capi -Q -Wl,-rpath,$PWD/target/release"

step "COBOL: copybooks match the header"
python3 -I cobol/tools/check_copybooks.py

step "COBOL: fixture replay (f64 and f32)"
cobc -x -free -I cobol/copybooks -o target/cobol/replay cobol/test/replay.cob $COBOL_LINK
target/cobol/replay

step "COBOL: every other function and rejected input"
cobc -x -free -fstatic-call -I cobol/copybooks -o target/cobol/calls cobol/test/calls.cob $COBOL_LINK
target/cobol/calls

step "COBOL: the example of cobol/README.md, output as on the page"
cobc -x -free -fstatic-call -I cobol/copybooks -o target/cobol/quickstart cobol/example/quickstart.cob $COBOL_LINK
LC_ALL=C target/cobol/quickstart > target/cobol/example-actual.txt
awk '
  $0 == "<!-- expected output of cobol/example/quickstart.cob -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' cobol/README.md > target/cobol/example-expected.txt
test -s target/cobol/example-expected.txt
diff -u target/cobol/example-expected.txt target/cobol/example-actual.txt
awk '
  block && $0 == "```" { exit }
  block { print }
  $0 == "```cobol" { block = 1 }
' cobol/README.md | diff -u cobol/example/quickstart.cob -

step "COBOL: -U entries are generated and current"
python3 -I cobol/tools/gen_uncertain.py --check

step "COBOL: uncertainty example and reference agreement"
cobc -x -free -fstatic-call -I cobol/copybooks -o target/cobol/uncertain-example cobol/example/uncertain.cob $COBOL_LINK
target/cobol/uncertain-example
cobc -x -free -fstatic-call -I cobol/copybooks -o target/cobol/uncertain cobol/test/uncertain.cob $COBOL_LINK
target/cobol/uncertain
