<?php

declare(strict_types=1);

namespace RiceMath\MaterialsOptical;

use FFI\CData;

/** A measured complex result: real and imaginary part. */
final readonly class MeasuredComplexOut
{
    public function __construct(public MeasuredOut $re, public MeasuredOut $im)
    {
    }

    /** Copy a C result record. */
    public static function fromC(CData $out): self
    {
        return new self(MeasuredOut::fromC($out->re), MeasuredOut::fromC($out->im));
    }
}
