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
| ada | *_i64 | the forms of this language come with its own task |
| ada | *_ratio | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| go | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
| wasm | *_ratio | the forms of this language come with its own task |
