<?php

declare(strict_types=1);

namespace RiceMath\MaterialsOptical;

/** A material record: name, formula number, coefficients, range in um and references. */
final readonly class Material
{
    /**
     * @param list<float> $coefficients
     * @param list<float> $rangeUm
     */
    public function __construct(
        public string $name,
        public int $formula,
        public array $coefficients,
        public array $rangeUm,
        public string $references,
    ) {
    }
}
