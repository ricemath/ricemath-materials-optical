<?php

declare(strict_types=1);

// Loader: the order is the variable, then php/lib, then the system search; a fault names each try.

require __DIR__ . '/bootstrap.php';

use RiceMath\MaterialsOptical\Loader;

$real = getenv(Loader::ENV);
putenv(Loader::ENV . '=/no/such/place/library.so');
$list = Loader::candidates();
check($list[0] === '/no/such/place/library.so', 'the variable is the first place');
$name = Loader::fileNames()[0];
check(str_ends_with($list[1], 'lib' . DIRECTORY_SEPARATOR . $name), 'php/lib is the second place');
check($list[2] === $name, 'the system search is the last place');
check(count($list) === 3, 'three places');

putenv(Loader::ENV);
check(count(Loader::candidates()) === 2, 'without the variable there are two places');

// With a wrong variable and no library in php/lib, the first load must fail and name each place.
putenv(Loader::ENV . '=/no/such/place/library.so');
$libFolder = dirname(__DIR__) . '/lib/' . $name;
if (!is_file($libFolder)) {
    try {
        Loader::ffi();
        fail('a missing library must throw');
    } catch (RuntimeException $error) {
        $text = $error->getMessage();
        check(str_contains($text, '/no/such/place/library.so'), 'the message names the variable path');
        check(str_contains($text, $libFolder), 'the message names php/lib');
        check(str_contains($text, 'Tried'), 'the message says what was tried');
    }
}
if ($real !== false) {
    putenv(Loader::ENV . '=' . $real);
    check(Loader::ffi() instanceof FFI, 'the library of the variable loads');
}
echo "loader: ok\n";
