<?php

declare(strict_types=1);

namespace RiceMath\MaterialsOptical;

/** A parsed formula: number, wavelength range in um, coefficients and reference text. */
final readonly class FormulaEntry
{
    /**
     * @param list<float> $rangeUm
     * @param list<float> $coefficients
     */
    public function __construct(
        public int $formula,
        public array $rangeUm,
        public array $coefficients,
        public string $references,
    ) {
    }
}
