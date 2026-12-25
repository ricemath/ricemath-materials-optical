# Methods: materials

## material

Calculates: the record at a position of the table of the 13 built-in materials. This is a bounds-checked read: `MATERIALS.get(index)`; None when the index is 13 or more.

Range and errors: any usize; no error.

## find

Calculates: the record whose name equals the text, by the first match in table order (`==` on the name); None when no name matches.

Range and errors: any text; no error.

## refractive_index

Calculates: the refractive index of a record at a wavelength in um.

Steps the code does: checks lambda_um finite; lambda_um must be inside the range `range_um` of the record (`InvalidInput` named `lambda_um` otherwise); copies the coefficients into an array of 17; calls `evaluate` with the formula number of the record and the wavelength as f64; converts the result to T.

Range and errors: `InvalidInput` for the wavelength or the coefficient count; the errors of `evaluate`. The coefficients are those of the record; their papers were not read here (see the gap list).
