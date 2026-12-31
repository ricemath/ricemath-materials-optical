# Number forms tool: a space is not an open bracket

- tools/gen_number_forms.py: `closing` counted a space as an open bracket. Fixed the string to "([{". Added `--self-test`, run by tools/gate.d/12-number-forms.sh before `--check`.
- Made files changed by the write mode: none (no module has a list in docs/number-forms/ on this base).
