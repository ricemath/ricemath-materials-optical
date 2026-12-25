Plan: 1) remove 'Status: implemented.' and 'Row X writes this module' / 'Task X' from src/ doc comments, incl. src/materials.rs:48. 2) add tools/check_user_text.py + self-test, step in tools/gate.sh. 3) run check + focused tests. Why: user pages must not show internal task/row names.
- committed src comment rewrite; next tools/check_user_text.py
- lint fixed for check_user_text; running focused tests
- last: checker + gate step + src comments done; focused tests green; stopping
