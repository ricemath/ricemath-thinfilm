<?php
declare(strict_types=1);

// Each C function of the headers needs a call in php/src/ or a line in php/not-in-this-package.tsv.
require __DIR__ . '/common.php';

$names = header_functions();
check(count($names) > 0, 'no function found in the C headers');

$source = '';
foreach (glob(dirname(__DIR__) . '/src/*.php') ?: [] as $file) {
    $source .= (string) file_get_contents($file);
}
$excluded = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    if ($line === '' || $line[0] === '#') {
        continue;
    }
    $parts = explode("\t", $line);
    check(count($parts) === 2 && trim($parts[1]) !== '', "bad line in not-in-this-package.tsv: $line");
    check(in_array($parts[0], $names, true), "{$parts[0]} in not-in-this-package.tsv is not in the headers");
    $excluded[$parts[0]] = $parts[1];
}
$missing = [];
foreach ($names as $name) {
    if (!str_contains($source, "->$name(") && !isset($excluded[$name])) {
        $missing[] = $name;
    }
}
if ($missing !== []) {
    fail('no PHP call and no line in not-in-this-package.tsv for: ' . implode(', ', $missing));
}
echo 'coverage ok: ', count($names), ' C functions, ', count($excluded), " left out\n";
