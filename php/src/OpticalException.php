<?php

declare(strict_types=1);

namespace RiceMath\MaterialsOptical;

use FFI\CData;

/** A failed call of the C library, with the fields of the C error detail. */
final class OpticalException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly int $detailCode,
        public readonly int $set,
        public readonly int $expected,
        public readonly int $found,
        public readonly int $index,
        public readonly float $expectedValue,
        public readonly float $foundValue,
        public readonly string $field,
        public readonly string $reason,
    ) {
        parent::__construct($kind->name . ': ' . $field . ': ' . $reason);
    }

    /** Make an exception from a return code and the filled C error detail. */
    public static function fromDetail(int $code, CData $detail): self
    {
        return new self(
            ErrorKind::fromCode($code),
            $detail->code,
            $detail->set,
            $detail->expected,
            $detail->found,
            $detail->index,
            $detail->expected_value,
            $detail->found_value,
            Internal::text($detail->field, 32),
            Internal::text($detail->reason, 128),
        );
    }

    /** Make an exception for a fault that the C library did not report. */
    public static function local(string $field, string $reason): self
    {
        return new self(ErrorKind::InvalidInput, 0, 0, 0, 0, 0, 0.0, 0.0, $field, $reason);
    }
}
