<?php

declare(strict_types=1);

namespace RiceMath\MaterialsOptical;

/** The result of a propagate call: one entry for each output of the function. */
final readonly class Propagation
{
    /**
     * @param list<float> $values
     * @param list<float> $stdDevs
     * @param list<int> $notes
     * @param list<list<float>>|null $gradient one row for each output, or null
     */
    public function __construct(
        public array $values,
        public array $stdDevs,
        public array $notes,
        public ?array $gradient,
    ) {
    }
}
