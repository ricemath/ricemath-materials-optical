# COBOL

GnuCOBOL 3 or later calls the C library by name. Copy `cobol/copybooks/ricematherr.cpy` and
`ricemathrec.cpy` into working storage for the status codes and records, and link the C library
with `-lricemath_materials_optical_capi`.

## Plain calls

A plain call passes numbers by value and the result by reference, then reads the status:

```cobol
call "rm_materialsoptical_photon_energy_ev" using by value wavelength
    by reference energy by value nullp returning status
```

`cobol/test/replay.cob` replays every fixture row through these calls.

## Uncertain inputs

Add `copy "ricemathunc.cpy"` to working storage and `copy "ricemathuncp.cpy"` at the end of the
procedure division. Build with `cobc -x -free -fstatic-call`: the C names are longer than a dynamic
CALL accepts. Each `-U` entry names a C `_propagate` function, for example
`RM-ABSORPTION-COEFFICIENT-U`, with its input count `-N` and output count `-K`.

Give one value and one standard deviation per input, in the order of the plain call:

```cobol
move RM-ABSORPTION-COEFFICIENT-U to RM-U-SYM
move 0.01 to RM-U-VALUE(1)
move 0.001 to RM-U-STD-DEV(1)
move 0.8 to RM-U-VALUE(2)
move 0.02 to RM-U-STD-DEV(2)
perform RM-CALL-U
```

The result is in `RM-U-OUT-VALUE`, `RM-U-OUT-STD-DEV`, `RM-U-OUT-NOTE` and `RM-U-OUT-GRAD`
(row-major, one row of `-N` entries per output). `RM-U-STATUS` is the C status; on a failure the
outputs are unchanged and `RM-DETAIL-FIELD` names the input, or `std_dev`.
For correlated inputs move `"Y"` to `RM-U-USE-CORR` and fill `RM-U-CORR` (row-major, unit
diagonal); the default is independent inputs. A deviation of zero marks an exact input.

Note access: check `RM-U-OUT-NOTE` of every output before you use its std_dev. A note is
`kind + 256 * (input position)`: kind `RM-NOTE-NEAR-LIMIT` (1) qualifies the result,
`RM-NOTE-UNAVAILABLE` (2) withdraws it. Move the note to `RM-U-NOTE-IN`, `perform RM-NOTE-TEXT`
and read `RM-U-NOTE-TEXT`, for example `near_limit: ... (input 1)`.
`cobol/example/uncertain.cob` shows both calls and the note text.

Plain calls do not change: their names, arguments, results and errors are as in the section above.
