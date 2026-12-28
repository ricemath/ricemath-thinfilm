<?php
declare(strict_types=1);

namespace RiceMath\Thinfilm;

/** The kind of a library error. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NoValue = 2;
    case NullPointer = 3;
    case Panic = 4;
    case UnknownError = 5;
    case BadStdDev = 6;
    case BadCorrelation = 7;
    case Unavailable = 8;
    case LoadFailed = 100;
    case BadArgument = 101;

    /** Return the kind for a C kind number. */
    public static function fromCode(int $kind): self
    {
        return self::tryFrom($kind) ?? self::UnknownError;
    }
}
