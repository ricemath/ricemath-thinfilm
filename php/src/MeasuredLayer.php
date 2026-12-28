<?php
declare(strict_types=1);

namespace RiceMath\Thinfilm;

/** A layer with a standard deviation on each number. */
final readonly class MeasuredLayer
{
    public function __construct(public MeasuredComplex $index, public Measured $thickness)
    {
    }
}
