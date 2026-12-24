#!/usr/bin/env bash
# Sourced by tools/gate.sh after the Go steps.
# Ada gate begin.
# Keep all generated files outside ada/.
# Ada tools are optional; the required-tool installer need not provide them.
ada_tool_available() { command -v "$1" >/dev/null 2>&1; }
step "Ada: gate regression tests"
node --test ada/tests/gate.mjs
export ADA_BUILD_ROOT="$PWD/target/ada"
ada_before=$(find ada -type f | sort)
step "Ada: build with warnings as errors"
ada_tool_available gprbuild || fail "Ada build needs gprbuild, which is not installed"
nice -n 10 gprbuild -p -j2 -P ada/ricemath_materials_optical.gpr
step "Ada: gnatformat --check"
if ada_tool_available gprbuild && ada_tool_available gnatformat; then
  mapfile -t ada_sources < <(find ada -type f \( -name '*.ads' -o -name '*.adb' \) | sort)
  nice -n 10 gnatformat --no-project --check "${ada_sources[@]}"
else
  echo "SKIPPED: gnatformat"
fi
step "Ada: gnatcheck"
if ada_tool_available gprbuild && ada_tool_available gnatcheck; then
  nice -n 10 gnatcheck -o="$ADA_BUILD_ROOT/gnatcheck.out" -P ada/ricemath_materials_optical.gpr -U -rules -from=ada/gnatcheck.rules
else
  echo "SKIPPED: gnatcheck"
fi
step "Ada: gnatprove level 2 silver on SPARK units"
if ada_tool_available gprbuild && ada_tool_available gnatprove; then
  nice -n 10 gnatprove -P ada/ricemath_materials_optical.gpr -j2 --level=2 --mode=silver --checks-as-errors=on --warnings=error
else
  echo "SKIPPED: gnatprove"
fi
step "Ada: AUnit tests for Float and Long_Float"
# AUnit and gprbuild are required here: a missing tool fails the gate.
ada_tool_available gprbuild || fail "Ada AUnit tests need gprbuild, which is not installed"
ada_tool_available gprls || fail "Ada AUnit tests need gprls, which is not installed"
ada_aunit_on_path() {
  local dir
  local IFS=:
  for dir in ${GPR_PROJECT_PATH:-}; do
    [ -f "$dir/aunit.gpr" ] && return 0
  done
  return 1
}
if ! ada_aunit_on_path; then
  GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr:/usr/local/share/gpr:$HOME/.local/share/gpr"
  export GPR_PROJECT_PATH
fi
# gprls does not make the output folders of the project; in a clean checkout they are absent.
mkdir -p "$ADA_BUILD_ROOT/tests" "$ADA_BUILD_ROOT/bin"
gprls -P ada/tests/tests.gpr -s >/dev/null 2>&1 || fail "Ada AUnit tests need the AUnit project (aunit.gpr), which is not on GPR_PROJECT_PATH"
aunit_root="$PWD/target/ada-aunit"
rm -rf "$aunit_root"
ADA_BUILD_ROOT="$aunit_root" nice -n 10 gprbuild -p -j2 -P ada/tests/tests.gpr || fail "Ada AUnit tests did not build"
# The program runs from the repository root, where the fixture paths are relative to.
timeout 60 "$aunit_root/bin/run_tests" || fail "Ada AUnit tests failed or crashed"
[ "$ada_before" = "$(find ada -type f | sort)" ] || fail "Ada build left files under ada/"
# Ada gate end.
