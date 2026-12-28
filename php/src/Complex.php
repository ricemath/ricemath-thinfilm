<?php
declare(strict_types=1);

namespace RiceMath\Thinfilm;

/** A complex number. */
final readonly class Complex
{
    public function __construct(public float $re, public float $im)
    {
    }
}
