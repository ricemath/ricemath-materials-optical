<?php

declare(strict_types=1);

// Page: php/README.md is a finished page, and its table names each wrapper method of the headers.
// Usage: php page.php

require __DIR__ . '/bootstrap.php';

$page = file_get_contents(repo_root() . '/php/README.md');
check($page !== false, 'cannot read php/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says in preparation');
check(str_contains($page, '## Release notes'), 'the page has no Release notes section');
$install = strpos($page, 'composer require ricemath/materials-optical:0.1.2');
$source = strpos($page, 'If the registry does not have this version, build it from the source:');
check($install !== false && $source !== false && $install < $source, 'the Packagist install command must precede source build steps');
foreach (['Maven Central', 'Packagist', 'NuGet'] as $word) {
    $position = strpos($page, $word);
    if ($position !== false) {
        $line = substr($page, (int) strrpos(substr($page, 0, $position), "\n"), 200);
        check(preg_match('/not on|is not|no /i', $line) === 1, "the page may not claim $word");
    }
}
$begin = strpos($page, '<!-- BEGIN generated: functions -->');
$end = strpos($page, '<!-- END generated: functions -->');
check($begin !== false && $end !== false && $begin < $end, 'the markers of the table are missing');
$table = substr($page, $begin, $end - $begin);

/** Return the wrapper method of a C function name. */
function method_of(string $name): string
{
    $base = preg_replace('/^rm_materials_?optical_/', '', $name);
    $tail = '';
    if (str_ends_with($base, '_propagate')) {
        $base = substr($base, 0, -10);
        $tail = 'Propagate';
    } elseif (str_ends_with($base, '_u')) {
        $base = substr($base, 0, -2);
        $tail = 'Measured';
    }
    return lcfirst(str_replace(' ', '', ucwords(str_replace('_', ' ', $base)))) . $tail;
}

$excluded = [];
foreach (file(repo_root() . '/php/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) as $line) {
    $parts = explode("\t", $line);
    check(count($parts) === 2 && trim($parts[1]) !== '', 'bad exception: ' . $line);
    $excluded[$parts[0]] = $parts[1];
}
$missing = [];
foreach (header_names(repo_root() . '/capi/include') as $name) {
    if (!isset($excluded[$name]) && !str_contains($table, '`' . method_of($name) . '`')) {
        $missing[] = $name;
    }
}
check($missing === [], 'the table of the page has no line for: ' . implode(', ', $missing));
foreach ($excluded as $name => $reason) {
    check(preg_match('/^\| `' . preg_quote($name, '/') . '` \|.*' . preg_quote($reason, '/') . '/m', $table) === 1,
        'the table has no line and reason for ' . $name);
}
check(preg_match('/```php\n.*?\n```/s', $page) === 1, 'the page has no PHP example');
check(preg_match('/Output:\n\n```text\n.*?\n```/s', $page) === 1, 'the page has no output of the example');
echo "page: ok\n";
