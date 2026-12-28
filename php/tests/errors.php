<?php
declare(strict_types=1);

// Errors: the kind, the fields of the C detail and the checks before the call.
require __DIR__ . '/common.php';

use RiceMath\Thinfilm\Complex;
use RiceMath\Thinfilm\ErrorKind;
use RiceMath\Thinfilm\Layer;
use RiceMath\Thinfilm\Measured;
use RiceMath\Thinfilm\Thinfilm;
use RiceMath\Thinfilm\ThinfilmException;
use RiceMath\Thinfilm\Uncertain;

try {
    Thinfilm::brewsterAngle(-1.0, 1.5);
    fail('no exception for a negative index');
} catch (ThinfilmException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'kind is InvalidInput');
    check($e->field === 'incident', 'field is incident, got ' . $e->field);
    check($e->position() === 0, 'position 0, got ' . $e->position());
    check($e->status === 1 + 256, 'status code ' . $e->status);
    check($e->getMessage() !== '', 'a reason');
}
try {
    Thinfilm::brewsterAngleF32(1.0, -2.0);
    fail('no exception for the float form');
} catch (ThinfilmException $e) {
    check($e->kind === ErrorKind::InvalidInput && $e->position() === 1, 'float form fails at argument 1');
}
try {
    Thinfilm::chromaticity([1.0, 2.0]);
    fail('no exception for a short vector');
} catch (ThinfilmException $e) {
    check($e->kind === ErrorKind::BadArgument, 'BadArgument for a short vector');
}
try {
    Thinfilm::tristimulus([1.0, 2.0], [1.0], [1.0, 2.0], [1.0, 2.0]);
    fail('no exception for lists of different length');
} catch (ThinfilmException $e) {
    check($e->kind === ErrorKind::BadArgument, 'BadArgument for lists of different length');
}
try {
    Uncertain::brewsterAnglePropagate([1.0, 1.5], [0.001, -0.001]);
    fail('no exception for a negative standard deviation');
} catch (ThinfilmException $e) {
    check($e->kind === ErrorKind::BadStdDev, 'BadStdDev, got ' . $e->kind->name);
}
try {
    Uncertain::brewsterAngleMeasured(new Measured(1.0, 0.0), new Measured(-1.5, 0.0));
    fail('no exception for a measured input');
} catch (ThinfilmException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'InvalidInput for a measured input');
}
$value = Thinfilm::stackReflectance(0, 1.0, [new Layer(new Complex(1.38, 0.0), 99.6)], new Complex(1.5, 0.0), 550.0, 0.0);
check($value > 0.0 && $value < 0.05, 'a coated stack reflects less than 5 percent');
check(Thinfilm::version() !== '', 'version text');
check(Thinfilm::errorKindName(1) !== '', 'kind name');
echo "errors ok\n";
