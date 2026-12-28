<?php
declare(strict_types=1);

namespace RiceMath\Thinfilm;

/** The one exception of the package. It has the fields of the C error detail. */
final class ThinfilmException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        string $reason,
        public readonly string $field = '',
        public readonly int $status = 0,
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
    ) {
        parent::__construct($reason);
    }

    /** Return the zero-based C argument position, or -1 when it is absent. */
    public function position(): int
    {
        return ($this->status >> 8) - 1;
    }
}
