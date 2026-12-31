# Language function parity

- New check `tools/check_language_functions.py`: each language folder has each function of the C header, or a row in `docs/language-coverage.md`, or a line in `tools/language_gaps.txt`. It also compares the header with the names of the compiled C library. A gate step in `tools/gate.d/` runs it.
