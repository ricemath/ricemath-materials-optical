# Language coverage

Each language folder of this library has the same functions as the C header. This page lists the
functions that a language cannot have, with the reason that you can read. A function that is not
here and not in `tools/language_gaps.txt` is in the language. A function in the gap list is not
written yet. The check `tools/check_language_functions.py` runs in the gate and compares the
header, the C library and each language folder.

| language | function | reason |
| --- | --- | --- |
| ada | drude_propagate | the name is Oscillator.Drude (Measured inputs, with Corr for correlation and gradients in the result) |
| ada | drude_u | the name is Oscillator.Drude (Measured inputs, independent by default) |
