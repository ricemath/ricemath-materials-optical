<?php

declare(strict_types=1);

namespace RiceMath\MaterialsOptical;

use FFI\CData;

/** A measured result. Read note first: a note that is not 0 qualifies the standard deviation. */
final readonly class MeasuredOut
{
    public function __construct(public float $value, public float $stdDev, public int $note)
    {
    }

    /** Copy a C result record. */
    public static function fromC(CData $out): self
    {
        return new self($out->value, $out->std_dev, $out->note);
    }

    /** Tell if the standard deviation can be used (note 0). */
    public function isClean(): bool
    {
        return $this->note === 0;
    }

    /** Return the text of the note from the C library. */
    public function noteText(): string
    {
        return MaterialsOptical::noteText($this->note);
    }
}
