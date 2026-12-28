<?php
declare(strict_types=1);

// Loader order: RICEMATH_THINFILM_LIB, php/lib/, the system search. The exception names each try.
require __DIR__ . '/common.php';

use RiceMath\Thinfilm\ErrorKind;
use RiceMath\Thinfilm\Native;
use RiceMath\Thinfilm\Thinfilm;
use RiceMath\Thinfilm\ThinfilmException;

$good = getenv('RICEMATH_THINFILM_LIB');
check($good !== false && is_file($good), 'RICEMATH_THINFILM_LIB must name the built library');

putenv('RICEMATH_THINFILM_LIB=/nonexistent/' . Native::fileName());
$order = Native::candidates();
check($order[0] === '/nonexistent/' . Native::fileName(), 'the environment variable comes first');
check(str_ends_with($order[1], '/php/lib/' . Native::fileName()) || str_contains($order[1], '/lib/'), 'php/lib/ second');
check($order[count($order) - 1] === Native::fileName(), 'the system search comes last');

Native::reset();
try {
    Thinfilm::version();
    fail('the loader found a library that is not there');
} catch (ThinfilmException $e) {
    check($e->kind === ErrorKind::LoadFailed, 'LoadFailed');
    foreach ($order as $tried) {
        check(str_contains($e->getMessage(), $tried), "the message names $tried");
    }
}

putenv('RICEMATH_THINFILM_LIB=' . $good);
Native::reset();
check(Thinfilm::version() !== '', 'the library loads from the environment variable');
echo "loader ok\n";
