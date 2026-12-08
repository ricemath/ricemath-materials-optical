# Milestone MATOPT-MS-RELEASE-7d04a3ea: Release: the next version

- MATOPT-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB | npm package @ricemath/materials-optical: ship the .wasm, load() with no argument, npm publish job (trusted publishing) | 2aea7a4ae7e7270d7762966d51cb883d10413095
- MATOPT-PYTHON-PYO3-PYRMATHMATERIALSOPTICAL | Python pyrmathmaterialsoptical by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - MATOPT-PYTHON-PYO3-PYRMATHMATERIALSOPTICAL-1 | pyo3 package python/pyo3 with module pyrmathmaterialsoptical._native_pyo3 and the error classes of _errors.py | b5ebfe1ae38801a249afcd70efa7bdfec7d23ec0
    - MATOPT-PYTHON-WHEEL-PYRMATHMATERIALSOPTICAL | Python wheel pyrmathmaterialsoptical: the Rust C library inside a platform wheel, import package pyrmathmaterialsoptical, gate step, wheel workflow | 81ce0d823014e1047218ae6bcc2836e9054473d9
  - MATOPT-PYTHON-PYO3-PYRMATHMATERIALSOPTICAL-2 | pyo3 functions with the ctypes names, signatures and defaults, the __init__ fallback, the parity test and the .pyi stubs | fa4b3e698a06539b5aa6a38f73a4af22f814a12a
  - MATOPT-PYTHON-PYO3-PYRMATHMATERIALSOPTICAL-3 | pyo3 replay with equal bits, maturin wheel switch, wheels workflow, gate wheel step and docs/python.md | a845a543f717e1a245a5bf9f10e6c9981f00a04d
