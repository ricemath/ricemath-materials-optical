# Worker notes: MATOPT-SVERIF-FIX-R3-1-D3-BOUNDARY-CASES (revision 2)
Goal: fix the clippy errors the review found (identical match arms, items after statements) in the sverif test so tools/gate.sh is GREEN.
Plan: run clippy on the sverif test, fix each error in tests/sverif.rs or tests/sverif/boundary_cases.rs, then run the gate.
