<?php

declare(strict_types=1);

namespace RiceMath\MaterialsOptical;

/** A measured input: a value and its standard deviation (finite, not negative). */
final readonly class Measured
{
    public function __construct(public float $value, public float $stdDev)
    {
    }
}
