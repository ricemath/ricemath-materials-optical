<?php

declare(strict_types=1);

// Coverage: each C function of the headers has a call in the wrapper or a line in the tsv.
// Usage: php coverage.php [header folder] [wrapper file] [tsv file]

require __DIR__ . '/bootstrap.php';

$headers = $argv[1] ?? repo_root() . '/capi/include';
$wrapper = $argv[2] ?? repo_root() . '/php/src/MaterialsOptical.php';
$tsv = $argv[3] ?? repo_root() . '/php/not-in-this-package.tsv';

$names = header_names($headers);
check(count($names) > 0, 'no function name found in the headers of ' . $headers);
$code = file_get_contents($wrapper);
check($code !== false, "cannot read $wrapper");
$excluded = [];
foreach (file($tsv, FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
    $parts = explode("\t", $line);
    check(count($parts) === 2 && trim($parts[1]) !== '', "bad line in $tsv: $line");
    $excluded[$parts[0]] = $parts[1];
}
$missing = [];
foreach ($names as $name) {
    if (!str_contains($code, '->' . $name . '(') && !str_contains($code, "'" . $name . "'")
        && !isset($excluded[$name])) {
        $missing[] = $name;
    }
}
if ($missing !== []) {
    fail('no PHP call and no line in not-in-this-package.tsv for: ' . implode(', ', $missing));
}
echo 'coverage: ' . count($names) . ' functions of the headers, ' . count($excluded) . " not in this package\n";
