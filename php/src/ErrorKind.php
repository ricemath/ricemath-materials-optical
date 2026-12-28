<?php

declare(strict_types=1);

namespace RiceMath\MaterialsOptical;

/** The kind of a failed C call: the low byte of the return code. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NoValue = 2;
    case NullPointer = 3;
    case Panic = 4;
    case UnknownError = 5;

    /** Map a return code to its kind; a number that is not known gives UnknownError. */
    public static function fromCode(int $code): self
    {
        return self::tryFrom($code & 0xFF) ?? self::UnknownError;
    }
}
