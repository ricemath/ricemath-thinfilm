<?php
declare(strict_types=1);

// The page: the example runs and its output equals the output on the page; every C function is listed.
require __DIR__ . '/common.php';

$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says in preparation');
foreach (['Maven Central', 'Packagist', 'NuGet'] as $word) {
    check(!str_contains($page, $word), "the page names $word");
}
check(preg_match('~```php\n(.*?)```~s', $page, $code) === 1, 'no php example on the page');
check(preg_match('~\nOutput:\n\n```text\n(.*?)```~s', $page, $out) === 1, 'no output on the page');

$dir = REPO . '/target/php';
if (!is_dir($dir)) {
    mkdir($dir, 0777, true);
}
$file = $dir . '/example.php';
$source = str_replace("__DIR__ . '/src/", "'" . dirname(__DIR__) . '/src/', $code[1]);
file_put_contents($file, $source);
$command = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=-1 -d display_errors=1 '
    . escapeshellarg($file) . ' 2>&1';
$printed = (string) shell_exec($command);
check($printed === $out[1], "the example prints:\n$printed\nthe page says:\n{$out[1]}");

$missing = [];
$names = header_functions();
foreach ($names as $name) {
    // Number forms use the plain function's entry only when that C function exists.
    $plain = preg_replace('~_(ratio|i64)$~', '', $name);
    if (in_array($plain, $names, true)) {
        $name = $plain;
    }
    $base = preg_replace('~(_propagate)?(_f32)?(_u)?$~', '', substr($name, strlen('rm_thinfilm_')));
    $base = preg_replace('~_f32$~', '', (string) $base);
    if (!str_contains($page, '`' . camel((string) $base) . '`')) {
        $missing[] = $name;
    }
}
check($missing === [], 'not in the function table: ' . implode(', ', $missing));
echo "page ok\n";
