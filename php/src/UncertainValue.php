<?php
declare(strict_types=1);

namespace RiceMath\Thinfilm;

/** One result with its standard deviation, its note code and, for propagate calls, its gradient. */
final readonly class UncertainValue
{
    /** @param list<float> $gradient the derivatives of this result by each input */
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public array $gradient = [],
    ) {
    }

    /** Return the text of the note, or an empty text when there is no note. */
    public function noteText(): string
    {
        return $this->note === 0 ? '' : Thinfilm::uncertainNoteText($this->note);
    }
}
