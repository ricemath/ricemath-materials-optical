Plan: add 42 UDF rows to excel-xll/src/udf_list.h (X-macro, shape token), expand them in xll.c with one body macro per shape (direct call of the C export), add excel-xll/tests/replay.c (included by harness.c because the gate compiles harness.c only), and extend harness.c (registration count, header export check, replay call).
Why: the gate cannot be edited; replay compares every f64 R line bit by bit through GetProcAddress pointers.
Done: all three edits and replay.c written. This session could not run cargo, gcc, wine or the gate (every such call needed approval and was refused), so nothing was compiled or run.
Open: first gate run may show -Werror, clang-tidy or cppcheck findings, and replay differences (for example a table capacity above 341 rows). Fix those first.
