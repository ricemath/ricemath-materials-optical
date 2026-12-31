# Assistant catalog

`functions.json` describes the 46 plain public functions exported by
`pyrmathmaterialsoptical`. The exported `_f32` forms appear on the base entry.
The current Python package accepts measured values on supported plain calls;
it does not export separate `_u`, `_propagate` or `_exact` function names.

Descriptions and units follow `docs/pages/functions.md`, the formulas in `spec/`,
and the method pages. `source` is the existing bibliography work key, `derivation`,
or `definition`; it does not change the bibliography's source-read status.
For heterogeneous arrays, the unit lists correspond to the fields described in
`meaning`. Formula coefficients have formula-dependent units, not a pure-number
unit. In particular, the amplitude `a` in `tauc_lorentz` has energy units from the
formula in `spec/tauc_lorentz.yaml`: the numerator and denominator must have the
same energy power. The short function page incorrectly calls it dimensionless.
The Sellmeier resonance wavelength follows `spec/sellmeier.yaml`, which distinguishes
formula 1's wavelength from formula 2's squared wavelength.

Examples use synthetic test numbers, apart from the existing material lookup
results. Record results are objects of their fields; derivative tuples follow
the order of `outputs`. `material` and `find` return null for a missing record.
`parse_tabulated` returns a count and overwrites the supplied `out` buffer.
`whole_task` indicates that the call answers the described numerical question;
record lookup and parsing supply inputs for subsequent calls.

Run with the same C library path as the Python gate step:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathmaterialsoptical --write
PYTHONPATH=python python3 tools/check_assistant.py pyrmathmaterialsoptical --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathmaterialsoptical
```

`--write` evaluates examples and writes both the documentation catalog and
`python/pyrmathmaterialsoptical/assistant.json`. Each function occupies one JSON
line to keep both copies within the task's line budget. The checker uses the
package's declared exports to exclude imported helper functions, builds the
package's record arguments, and serializes its dataclass results by field.
It copies mutable example arguments before calling the functions.

`questions.tsv` contains 46 plain-language questions covering every function and
group. The supplied weighted search must place the expected function in its
first three results. Improve descriptions and aliases when a question fails.
The gate also reads the installed wheel's catalog with `importlib.resources` and
compares it byte for byte with the documentation. Both maturin and the fallback
wheel builder include the resource.
