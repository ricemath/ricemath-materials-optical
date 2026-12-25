# Methods: complex

## Complex

The type `Complex<T>` holds `re` and `im` (two numbers of type T). The methods are definitions. With z = re + i im:

- `new(re, im)` and `real(re)`: the pair (re, im) and the pair (re, 0).
- `conj`: (re, -im).
- `norm_sqr`: re*re + im*im, two roundings, no overflow guard.
- `abs`: the modulus, `re.hypot(im)`, which does not overflow in the middle of the calculation.
- `scale(s)`: (re*s, im*s).
- `is_finite`: true when `re` and `im` are both finite.

Range and errors: any value of T; no method returns an error.
