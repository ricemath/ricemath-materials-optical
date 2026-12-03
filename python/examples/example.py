#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Print the C example's calculations and one error through the Python package."""

import sys

import ricemath_materials_optical as api

# Test coefficients, not a material fit; wavelengths in micrometres.
n = api.sellmeier(2.0, 0.0, [[1.25, 1.0]])
sys.stdout.write(f"Sellmeier n={n:.15g}\n")
n = api.conrady(2.0, 1.5, 0.25, 0.0)
sys.stdout.write(f"Conrady n={n:.15g}\n")
eps = api.drude(1.0, 1.0, 2.0, 1.0)
sys.stdout.write(f"Drude eps={eps.re:.15g} + i {eps.im:.15g}\n")
n = api.group_index(2.0, 1.5, -0.1)
sys.stdout.write(f"Group index={n:.15g}\n")
energy = api.photon_energy_ev_f32(2.0)
sys.stdout.write(f"Photon energy f32={energy:.6g} eV\n")
try:
    api.photon_energy_ev(0.0)
except api.InvalidInputError as error:
    sys.stdout.write(
        f"Failure code={error.status} kind={error.kind.value} name={error.kind_name} "
        f"position={error.position} field={error.name} reason={error.reason}\n",
    )
