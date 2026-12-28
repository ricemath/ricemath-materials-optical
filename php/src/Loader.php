<?php

declare(strict_types=1);

namespace RiceMath\MaterialsOptical;

use FFI;

/** Loads the C library one time. Order: the variable, the folder php/lib, the system search. */
final class Loader
{
    public const ENV = 'RICEMATH_MATERIALS_OPTICAL_LIB';

    private static ?FFI $ffi = null;

    /** Return the file names of the C library for this system. */
    public static function fileNames(): array
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => ['libricemath_materials_optical_capi.dylib'],
            'Windows' => ['ricemath_materials_optical_capi.dll'],
            default => ['libricemath_materials_optical_capi.so'],
        };
    }

    /** List the places to try, in order. */
    public static function candidates(): array
    {
        $list = [];
        $env = getenv(self::ENV);
        if (is_string($env) && $env !== '') {
            $list[] = $env;
        }
        foreach (self::fileNames() as $name) {
            $list[] = dirname(__DIR__) . DIRECTORY_SEPARATOR . 'lib' . DIRECTORY_SEPARATOR . $name;
        }
        foreach (self::fileNames() as $name) {
            $list[] = $name;
        }
        return $list;
    }

    /** Return the FFI object; load it on the first call. */
    public static function ffi(): FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        if (!extension_loaded('ffi')) {
            throw new \RuntimeException(
                'The PHP extension ffi is not loaded. Enable it, and set ffi.enable to 1 or preload.',
            );
        }
        $declarations = file_get_contents(__DIR__ . DIRECTORY_SEPARATOR . 'declarations.h');
        if ($declarations === false) {
            throw new \RuntimeException('Cannot read php/src/declarations.h.');
        }
        $tried = [];
        foreach (self::candidates() as $place) {
            $isPath = str_contains($place, '/') || str_contains($place, '\\');
            if ($isPath && !is_file($place)) {
                $tried[] = $place . ' (no such file)';
                continue;
            }
            try {
                self::$ffi = FFI::cdef($declarations, $place);
                return self::$ffi;
            } catch (\FFI\Exception $error) {
                $tried[] = $place . ' (' . $error->getMessage() . ')';
            }
        }
        $message = 'Cannot load the C library. Tried: ' . implode('; ', $tried);
        throw new \RuntimeException($message);
    }
}
