Port the optical and oscillator modules to the existing generic Ada API.
Read the repository plan and existing replay helpers before changing code.
Write replay tests first, preserve Rust input checks, and use Ada elementary functions.
Run focused Ada checks and the full project gate; record any remaining scope here.
Tests first: the Ada build failed because the optical package did not exist. Added the optical API and reusable scalar validation and complex-result checks; next format and run AUnit.
Optical replay and inverse-property tests are written for both precisions. The focused AUnit build is running; remaining oscillator functions require a continuation under the 400-line cap.
Continuation required: port drude, lorentz, drude_lorentz and tauc_lorentz, Smith division and Tauc integral helpers; replay values and tauc_lorentz data in both precisions and port oscillator property tests. All 22 AUnit tests pass.
- 2026-12-15T09:15:51Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: ada/src/ricemath_materials_optical-checks.ads, ada/src/ricemath_materials_optical-optical.adb, ada/src/ricemath_materials_optical-optical.ads, ada/tests/optical_tests.adb, ada/tests/optical_tests.ads, ada/tests/run_tests.adb, docs/worker-notes/demand-eed33c790f5348daac8ed5e7f3847b25.md.
The full gate is still running; no additional source changes are planned. Optical fixtures and properties pass for Float and Long_Float.
Full gate stopped at Go staticcheck because the default cache is read-only. Rerun with XDG_CACHE_HOME under target; no repository configuration changes.
- 2026-12-15T09:18:52Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: ada/src/ricemath_materials_optical-checks.ads, ada/src/ricemath_materials_optical-optical.adb, ada/src/ricemath_materials_optical-optical.ads, ada/tests/optical_tests.adb, ada/tests/optical_tests.ads, ada/tests/run_tests.adb, docs/worker-notes/demand-eed33c790f5348daac8ed5e7f3847b25.md.
The gate rerun uses a writable cache and is still running. The optical port and its tests remain unchanged.
Go tests then failed to obtain VCS status. Rerun the gate with process-local GOFLAGS=-buildvcs=false as Go directs, and retain the writable cache.
- 2026-12-15T09:20:23Z launcher: no commit for 60 s; 543 s elapsed. Files changed so far: ada/src/ricemath_materials_optical-checks.ads, ada/src/ricemath_materials_optical-optical.adb, ada/src/ricemath_materials_optical-optical.ads, ada/tests/optical_tests.adb, ada/tests/optical_tests.ads, ada/tests/run_tests.adb, docs/worker-notes/demand-eed33c790f5348daac8ed5e7f3847b25.md.
Ada-only gate found a runner formatting issue; formatted the runner. SPARK proved all 8 checks and all 22 AUnit tests passed. Isolating the unrelated Go README build failure with TMPDIR=/tmp.
Final: optical is complete with both-precision replay and properties; oscillator needs the continuation described above. Ada gate passes; full gate is blocked by the existing Go README example VCS-status failure and did not reach GATE GREEN.
