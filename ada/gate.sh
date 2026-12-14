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
if ada_tool_available gprbuild; then
  nice -n 10 gprbuild -p -j2 -P ada/ricemath_materials_optical.gpr
else
  echo "SKIPPED: gprbuild"
fi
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
if ada_tool_available gprbuild && ada_tool_available gprls && gprls -P ada/tests/tests.gpr -s >/dev/null 2>&1; then
  nice -n 10 gprbuild -p -j2 -P ada/tests/tests.gpr
  timeout 60 "$ADA_BUILD_ROOT/bin/run_tests"
else
  echo "SKIPPED: AUnit"
fi
[ "$ada_before" = "$(find ada -type f | sort)" ] || fail "Ada build left files under ada/"
# Ada gate end.
