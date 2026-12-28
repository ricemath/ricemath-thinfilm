<?php
declare(strict_types=1);

// Replay tests/data/uncertain_reference.tsv, the data of the Java ReplayTest, with its tolerances:
// the value is equal to the plain call, std dev and gradient agree within 1e-9 * (1 + |x|).
require __DIR__ . '/common.php';

use RiceMath\Thinfilm\Complex;
use RiceMath\Thinfilm\Layer;
use RiceMath\Thinfilm\Measured;
use RiceMath\Thinfilm\MeasuredComplex;
use RiceMath\Thinfilm\MeasuredLayer;
use RiceMath\Thinfilm\Thinfilm;
use RiceMath\Thinfilm\Uncertain;

/** @return list<float> */
function numbers(string $text): array
{
    return array_map('floatval', explode(';', $text));
}

/** Component number $part of a plain result. */
function component(mixed $result, int $part): float
{
    if (is_float($result)) {
        return $result;
    }
    if ($result instanceof Complex) {
        return $part === 0 ? $result->re : $result->im;
    }
    return (float) $result[$part];
}

/**
 * Build the arguments of the plain call and of the measured call from the flat input numbers.
 *
 * @return array{0: list<mixed>, 1: list<mixed>, 2: ?float}
 */
function arguments(string $method, int $polarization, array $values, array $spread): array
{
    $plain = [];
    $measured = [];
    $lead = null;
    $at = 0;
    foreach ((new ReflectionMethod(Thinfilm::class, $method))->getParameters() as $p) {
        $type = (string) $p->getType();
        if ($p->getName() === 'polarization') {
            $lead = $polarization;
            $plain[] = $measured[] = $polarization;
        } elseif ($p->getName() === 'pairs' || $p->getName() === 'order') {
            $lead = $p->getName() === 'pairs' ? 4 : 4.0;
            $plain[] = $measured[] = $lead;
        } elseif ($type === 'float') {
            $plain[] = $values[$at];
            $measured[] = new Measured($values[$at], $spread[$at]);
            $at++;
        } elseif ($type === Complex::class) {
            $plain[] = new Complex($values[$at], $values[$at + 1]);
            $measured[] = new MeasuredComplex(
                new Measured($values[$at], $spread[$at]),
                new Measured($values[$at + 1], $spread[$at + 1]),
            );
            $at += 2;
        } elseif ($type === Layer::class) {
            $plain[] = new Layer(new Complex($values[$at], $values[$at + 1]), $values[$at + 2]);
            $measured[] = new MeasuredLayer(
                new MeasuredComplex(
                    new Measured($values[$at], $spread[$at]),
                    new Measured($values[$at + 1], $spread[$at + 1]),
                ),
                new Measured($values[$at + 2], $spread[$at + 2]),
            );
            $at += 3;
        } else {
            fail("$method: unexpected parameter type $type");
        }
    }
    check($at === count($values), "$method: used $at of " . count($values) . ' inputs');
    return [$plain, $measured, $lead];
}

$replayed = 0;
$measuredRows = 0;
$functions = [];
foreach (file(REPO . '/tests/data/uncertain_reference.tsv', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) as $row) {
    if ($row[0] === '#') {
        continue;
    }
    $f = explode("\t", $row);
    $name = camel($f[0]);
    $part = (int) $f[1];
    $values = numbers($f[3]);
    $spread = numbers($f[4]);
    $rho = (float) $f[5];
    $gradient = numbers($f[6]);
    $expected = (float) $f[7];
    [$plainArgs, $measuredArgs, $lead] = arguments($name, $f[2] === 'P' ? 1 : 0, $values, $spread);
    $what = "$name $f[1] $f[2] rho $f[5]";
    $plain = component(Thinfilm::$name(...$plainArgs), $part);

    $n = count($values);
    $matrix = null;
    if ($rho !== 0.0) {
        $matrix = [];
        for ($i = 0; $i < $n * $n; $i++) {
            $matrix[] = intdiv($i, $n) === $i % $n ? 1.0 : $rho;
        }
    }
    $propagated = Uncertain::{$name . 'Propagate'}(...[...($lead === null ? [] : [$lead]), $values, $spread, $matrix]);
    $one = $propagated[$part];
    check($one->value === $plain, "$what value");
    check(close($one->stdDev, $expected, 1e-9), "$what stdDev {$one->stdDev} expected $expected");
    check(count($one->gradient) === count($gradient), "$what gradient length");
    foreach ($gradient as $i => $g) {
        check(close($one->gradient[$i], $g, 1e-9), "$what gradient $i");
    }
    if ($rho === 0.0) {
        $m = Uncertain::{$name . 'Measured'}(...$measuredArgs)[$part];
        check($m->value === $plain, "$what measured value");
        check(close($m->stdDev, $expected, 1e-9), "$what measured stdDev");
        $measuredRows++;
    }
    $functions[$name] = true;
    $replayed++;
}
check($replayed >= 70, "replayed only $replayed rows");

$without = [];
foreach (get_class_methods(Thinfilm::class) as $method) {
    if (!isset($functions[$method]) && !str_ends_with($method, 'F32')
        && !in_array($method, ['version', 'errorKind', 'errorKindName', 'uncertainNoteText'], true)) {
        $without[] = $method;
    }
}
echo "replay ok: $replayed rows through propagate, $measuredRows through measured, "
    . count($functions) . " functions\n";
echo 'float: no replay data (the reference file has double values only), so no F32 method is replayed', "\n";
echo 'no replay row for ', count($without), ' functions (the reference file does not cover them): ',
    implode(', ', $without), "\n";
