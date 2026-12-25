# Methods: loader

## parse_formula

Calculates: the first formula entry of the text of a refractiveindex.info YAML file: the formula number (1 to 9), the wavelength range, up to 17 coefficients and the references text.

Steps the code does: it takes REFERENCES: as the first line that starts with `REFERENCES:`, then the DATA: block; it finds the first item whose type starts with `formula `, reads `wavelength_range:` (2 numbers, 0 < lo < hi) and `coefficients:` (1 to 17 finite numbers, then zeros). A text with a fault is `InvalidInput` named `text`.

Range and errors: `InvalidInput` named `text`. The file layout comes from the database documentation, which nobody read here (see the gap list).

## parse_tabulated

Calculates: the rows [lambda, n, k] of the first `tabulated nk` or `tabulated n` item of the text.

Steps the code does: it finds the item and its `data:` line, validates every following more-indented line (3 numbers, or 2 numbers with k = 0), checks that the wavelengths strictly increase and that there is at least 1 row, and then writes the rows into `out` and returns the count. A text fault is `InvalidInput` named `text`; an `out` that is too short is `InvalidInput` named `out`.

Range and errors: as above. The file layout comes from the database documentation, which nobody read here (see the gap list).
