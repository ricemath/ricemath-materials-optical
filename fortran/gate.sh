# Fortran steps of the gate, sourced by tools/gate.sh (it defines step, fail, require_tool, $J).
for tool in gfortran fpm; do
  require_tool "$tool"
done

step "Fortran: generated files match the C header"
python3 -I fortran/tools/gen_binding.py --check

step "Fortran: fpm test (fixture replay, f64 and f32; rejected input)"
cargo build --offline --locked $J --release -p ricemath-materials-optical-capi
FORTRAN_LINK="-L$PWD/target/release -Wl,-rpath,$PWD/target/release"
FORTRAN_FLAGS="-std=f2018 -Wall -Wextra -Werror -Wno-compare-reals -Wno-unused-dummy-argument -Wno-uninitialized -Wno-maybe-uninitialized -fcheck=all -ffree-line-length-none"
fpm test --directory fortran --compiler gfortran --flag "$FORTRAN_FLAGS" --link-flag "$FORTRAN_LINK"

step "Fortran: the example of fortran/README.md, output as on the page"
mkdir -p target/fortran
fpm run --directory fortran --compiler gfortran --flag "$FORTRAN_FLAGS" --link-flag "$FORTRAN_LINK" --example quickstart > target/fortran/example-actual.txt
awk '
  $0 == "<!-- expected output of fortran/example/quickstart.f90 -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' fortran/README.md > target/fortran/example-expected.txt
test -s target/fortran/example-expected.txt
grep -E '^(fused|invalid)' target/fortran/example-actual.txt | diff -u target/fortran/example-expected.txt -
# The program on the page is the program that ran.
awk '
  block && $0 == "```" { exit }
  block { print }
  $0 == "```fortran" { block = 1 }
' fortran/README.md | diff -u fortran/example/quickstart.f90 -
