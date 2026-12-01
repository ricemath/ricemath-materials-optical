"""The built-in material coefficients of ricemath-materials-optical (release 0.1).

Data rule (ricemathplan file 32, table B): only coefficients that a published paper gives
for one material, under the formula numbers of the refractiveindex.info database (CC0 1.0),
and no manufacturer datasheet (the `specs` shelf). Each record names its paper.

PROVENANCE WARNING: the refractiveindex.info database and the papers were NOT on disk when
the seed was made, and nothing was downloaded. The seed author typed these coefficients
from memory of the papers and of the CC0 database files (`read: none`). Before the first
publish, the owner (or a row with the files) compares every value with the CC0 YAML file of
the database and with the paper (release checklist, PLAN.md section "Data"). The check
`spot_check` below only finds gross typing errors: it compares each model with an index
value that the seed author also recalls (tolerance 3e-3).

Formula numbers and coefficient order follow the refractiveindex.info files: C1, C2, ...
Wavelengths are in micrometres.
"""

from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True)
class Material:
    """One built-in record."""

    name: str
    formula: int
    coefficients: tuple[float, ...]
    range_um: tuple[float, float]
    references: str
    spot: tuple[float, float]


MALITSON_DODGE_1972 = (
    "I. H. Malitson and M. J. Dodge. Refractive index and birefringence of synthetic "
    "sapphire, J. Opt. Soc. Am. 62, 1405 (1972)"
)
DODGE_1984 = (
    "M. J. Dodge. Refractive properties of magnesium fluoride, Appl. Opt. 23, 1980-1985 "
    "(1984)"
)

MATERIALS: list[Material] = [
    Material(
        "fused_silica", 1,
        (0.0, 0.6961663, 0.0684043, 0.4079426, 0.1162414, 0.8974794, 9.896161),
        (0.21, 6.7),
        "I. H. Malitson. Interspecimen comparison of the refractive index of fused silica, "
        "J. Opt. Soc. Am. 55, 1205-1209 (1965)",
        (0.5876, 1.4585),
    ),
    Material(
        "sapphire_ordinary", 1,
        (0.0, 1.4313493, 0.0726631, 0.65054713, 0.1193242, 5.3414021, 18.028251),
        (0.2, 5.0), MALITSON_DODGE_1972, (0.5876, 1.7682),
    ),
    Material(
        "sapphire_extraordinary", 1,
        (0.0, 1.5039759, 0.0740288, 0.55069141, 0.1216529, 6.5927379, 20.072248),
        (0.2, 5.0), MALITSON_DODGE_1972, (0.5876, 1.7601),
    ),
    Material(
        "calcium_fluoride", 1,
        (0.0, 0.5675888, 0.050263605, 0.4710914, 0.1003909, 3.8484723, 34.64904),
        (0.23, 9.7),
        "I. H. Malitson. A redetermination of some optical properties of calcium fluoride, "
        "Appl. Opt. 2, 1103-1107 (1963)",
        (0.5876, 1.4338),
    ),
    Material(
        "barium_fluoride", 1,
        (0.0, 0.643356, 0.057789, 0.506762, 0.10968, 3.8261, 46.3864),
        (0.27, 10.3),
        "I. H. Malitson. Refractive properties of barium fluoride, J. Opt. Soc. Am. 54, "
        "628-632 (1964)",
        (0.5876, 1.4741),
    ),
    Material(
        "magnesium_fluoride_ordinary", 1,
        (0.0, 0.48755108, 0.04338408, 0.39875031, 0.09461442, 2.3120353, 23.793604),
        (0.2, 7.0), DODGE_1984, (0.5876, 1.3777),
    ),
    Material(
        "magnesium_fluoride_extraordinary", 1,
        (0.0, 0.41344023, 0.03684262, 0.50497499, 0.09076162, 2.4904862, 23.771995),
        (0.2, 7.0), DODGE_1984, (0.5876, 1.3895),
    ),
    Material(
        "zinc_selenide", 1,
        (0.0, 4.45813734, 0.200859853, 0.467216334, 0.391371166, 2.8956629, 47.1362108),
        (0.54, 18.2),
        "J. Connolly, B. diBenedetto and R. Donadio. Specifications of Raytran material, "
        "Proc. SPIE 181, 141-144 (1979)",
        (0.6328, 2.5907),
    ),
    Material(
        "silicon", 1,
        (0.0, 10.6684293, 0.301516485, 0.0030434748, 1.13475115, 1.54133408, 1104.0),
        (1.36, 11.0),
        "C. D. Salzberg and J. J. Villa. Infrared refractive indexes of silicon, germanium "
        "and modified selenium glass, J. Opt. Soc. Am. 47, 244-246 (1957)",
        (1.55, 3.4757),
    ),
    Material(
        "diamond", 1,
        (0.0, 0.3306, 0.175, 4.3356, 0.106),
        (0.225, 0.644),
        "F. Peter. Ueber Brechungsindizes und Absorptionskonstanten des Diamanten zwischen "
        "644 und 226 mu, Z. Phys. 15, 358-368 (1923)",
        (0.5893, 2.4175),
    ),
    Material(
        "yttrium_aluminium_garnet", 2,
        (0.0, 2.282, 0.01185, 3.27644, 282.734),
        (0.4, 5.0),
        "D. E. Zelmon, D. L. Small and R. Page. Refractive-index measurements of undoped "
        "yttrium aluminum garnet from 0.4 to 5.0 um, Appl. Opt. 37, 4933-4935 (1998)",
        (0.6328, 1.8295),
    ),
    Material(
        "air_ciddor", 6,
        (0.0, 0.05792105, 238.0185, 0.00167917, 57.362),
        (0.23, 1.69),
        "P. E. Ciddor. Refractive index of air: new equations for the visible and near "
        "infrared, Appl. Opt. 35, 1566-1573 (1996)",
        (0.5876, 1.000277),
    ),
    Material(
        "air_peck_reeder", 6,
        (8.06051e-05, 0.0248099, 132.274, 0.000174557, 39.32957),
        (0.23, 1.69),
        "E. R. Peck and K. Reeder. Dispersion of air, J. Opt. Soc. Am. 62, 958-962 (1972)",
        (0.5876, 1.000277),
    ),
]
