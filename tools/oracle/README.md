# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy (the oracle environment of the
owner). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only oracle text: the input rules; per float function the method of the stub doc (route O at 200 bits, and the float mirror at 53 or 24 bits that sets the tolerance factor `k`), route S (another form, mpmath complex arithmetic, `mpmath.diff`, `mpmath.quad`), the scale of the bound and route X (numpy, scipy); the plain forms that the hard rows reject; the map of a formula number to a model. |
| `materials.py` | The 13 built-in records (paper coefficients in the CC0 database layout) and their recalled spot values (a gross typing check). Read its provenance warning. |
| `gen_fixtures.py` | The grids (test numbers and the records), the Python reader of the YAML grammar (route O of `loader`), the texts it reads, and the writer of `values.tsv`, `values_f32.tsv`, `exact.tsv` and `MANIFEST`. It stops when routes O and S differ or when the mirror has no value where the oracle has one. |

Run from the repository root (about 10 seconds):

```
nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of a file here changes its sha256 in `MANIFEST`, so the gate fails until the generator is run
again. Function rows do not run it and do not edit this directory.
