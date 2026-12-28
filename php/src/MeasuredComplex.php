<?php
declare(strict_types=1);

namespace RiceMath\Thinfilm;

/** A complex value with the standard deviation of each part. */
final readonly class MeasuredComplex
{
    public function __construct(public Measured $re, public Measured $im)
    {
    }
}
