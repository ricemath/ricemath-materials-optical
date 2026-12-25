### tauc_lorentz

```fortran
code = rm_materialsoptical_tauc_lorentz(energy, eps_inf, a, e0, c, eg, out, detail)
```

**In plain words:** Gives the permittivity of a Tauc-Lorentz material at a photon energy.

**Inputs:**

- `energy`, `e0`, `c`, `eg`: energies, in eV. Finite.
- `eps_inf`, `a`: no unit. Finite.

**Result:** The permittivity in `out`, a `rm_complex` with the parts `re` and `im`.

**It fails when:** An input is not finite; or the answer is not a number.

