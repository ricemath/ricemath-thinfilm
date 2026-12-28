<?php
declare(strict_types=1);

// Shared helpers of the test programs. Any warning or deprecation is a failure.
error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): never {
    fwrite(STDERR, "FAIL: PHP message: $text ($file:$line)\n");
    exit(1);
});

require_once dirname(__DIR__) . '/src/autoload.php';

const REPO = __DIR__ . '/../..';

/** Stop with exit code 1 and a message. */
function fail(string $text): never
{
    fwrite(STDERR, "FAIL: $text\n");
    exit(1);
}

/** Fail when the condition is false. */
function check(bool $condition, string $text): void
{
    if (!$condition) {
        fail($text);
    }
}

/** Return true when a and b agree within tolerance * (1 + |b|). */
function close(float $a, float $b, float $tolerance): bool
{
    return abs($a - $b) <= $tolerance * (1.0 + abs($b));
}

/** Return the names of the C functions of the two headers, from the text of the headers. */
function header_functions(): array
{
    $names = [];
    foreach (['ricemath_thinfilm.h', 'ricemath_thinfilm_uncertain.h'] as $file) {
        $text = (string) file_get_contents(REPO . '/capi/include/' . $file);
        $text = preg_replace('~/\*.*?\*/~s', '', $text);
        preg_match_all('~^(?:int32_t|const char \*)\s*(rm_thinfilm_\w+)\(~m', (string) $text, $m);
        array_push($names, ...$m[1]);
    }
    return $names;
}

/** Return the lower camel case form of a snake case name. */
function camel(string $name): string
{
    return lcfirst(str_replace(' ', '', ucwords(str_replace('_', ' ', $name))));
}
