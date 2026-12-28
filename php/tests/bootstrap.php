<?php

declare(strict_types=1);

error_reporting(E_ALL);
set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
    fwrite(STDERR, "PHP message ($level): $message in $file:$line\n");
    exit(1);
});

spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\MaterialsOptical\\';
    if (str_starts_with($class, $prefix)) {
        require __DIR__ . '/../src/' . substr($class, strlen($prefix)) . '.php';
    }
});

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
