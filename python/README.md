# pyrmathmaterialsoptical

Optical refractive index and complex permittivity models (Sellmeier, Cauchy, Conrady,
Herzberger, Drude, Lorentz, Brendel-Bormann and others) for Python. The package calls the C
library of the Rust crate `ricemath-materials-optical` through ctypes; the platform wheel holds
that library, so no compiler is needed at install time.

```sh
pip install pyrmathmaterialsoptical
```

```python
import pyrmathmaterialsoptical
```

Licence: MIT OR Apache-2.0. Source and documentation:
<https://github.com/ricemath/ricemath-materials-optical-rust> (see `docs/python.md`).
