<?php

declare(strict_types=1);

error_reporting(E_ALL);
set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
    fwrite(STDERR, "PHP message ($level): $message in $file:$line\n");
    exit(1);
});

require __DIR__ . '/autoload.php';

/** Fail the test program with a message. */
function fail(string $message): never
{
    fwrite(STDERR, "FAIL: $message\n");
    exit(1);
}

/** Check a condition. */
function check(bool $condition, string $message): void
{
    if (!$condition) {
        fail($message);
    }
}

/** Check that two numbers agree at a relative tolerance with an absolute floor. */
function close(float $expected, float $actual, float $tolerance, string $name): void
{
    $limit = max(1e-13, $tolerance * abs($expected));
    check(abs($expected - $actual) <= $limit, "$name: expected $expected, got $actual");
}

/** Read the C function names of the headers in a folder. */
function header_names(string $folder): array
{
    $names = [];
    foreach (['ricemath_materialsoptical.h', 'ricemath_materials_optical_uncertain.h'] as $file) {
        $text = file_get_contents($folder . '/' . $file);
        if ($text === false) {
            fail("cannot read $folder/$file");
        }
        preg_match_all('/^(?:int32_t|const char \*) ?(rm_\w+)\(/m', $text, $found);
        array_push($names, ...$found[1]);
    }
    return $names;
}

/** Return the root folder of the repository. */
function repo_root(): string
{
    return dirname(__DIR__, 2);
}
