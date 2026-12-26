# Methods: uncertain

## Measured_new

Calculates: a value with a standard deviation. `new(value, std_dev)` returns `UncertainError::BadStdDev` when the standard deviation is not finite or is less than 0; otherwise it stores both numbers.

## Measured_exact

Calculates: an exact number: the value with a standard deviation of 0.

## Measured

The plain accessors `value` and `std_dev` return the stored number and the stored standard deviation. No calculation.
