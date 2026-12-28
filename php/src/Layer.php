<?php
declare(strict_types=1);

namespace RiceMath\Thinfilm;

/** One layer: complex index (no unit) and thickness (your length unit). */
final readonly class Layer
{
    public function __construct(public Complex $index, public float $thickness)
    {
    }
}
