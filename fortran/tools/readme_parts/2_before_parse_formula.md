### kk_eps1

```fortran
code = rm_materialsoptical_kk_eps1(energy, eps_inf, table, table_len, out, detail)
```

**In plain words:** Gives the real part of the permittivity from a table of the imaginary part, by the Kramers-Kronig integral.

**Inputs:**

- `energy`: the photon energy, in eV. Finite and greater than 0.
- `eps_inf`: no unit. Finite.
- `table`: a 2 by `table_len` array. Column `i` holds the energy in eV and the imaginary part of point `i`.
- `table_len`: the number of points. At least 2.

**Result:** The real part of the permittivity, no unit.

**It fails when:** An input is not finite; the table has fewer than 2 pairs; or the energy is not positive.

