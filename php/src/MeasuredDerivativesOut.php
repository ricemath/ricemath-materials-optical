<?php

declare(strict_types=1);

namespace RiceMath\MaterialsOptical;

use FFI\CData;

/** A measured index with its first and second derivative. */
final readonly class MeasuredDerivativesOut
{
    public function __construct(
        public MeasuredOut $n,
        public MeasuredOut $dn,
        public MeasuredOut $d2n,
    ) {
    }

    /** Copy a C result record. */
    public static function fromC(CData $out): self
    {
        return new self(
            MeasuredOut::fromC($out->n),
            MeasuredOut::fromC($out->dn),
            MeasuredOut::fromC($out->d2n),
        );
    }
}
