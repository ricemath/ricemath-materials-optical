<?php

declare(strict_types=1);

namespace RiceMath\MaterialsOptical;

use FFI;
use FFI\CData;

/**
 * Helpers of the generated class. Not part of the public interface.
 *
 * @internal
 */
final class Internal
{
    /** Return the loaded FFI object. */
    public static function ffi(): FFI
    {
        return Loader::ffi();
    }

    /** Make an empty C error detail. */
    public static function detail(FFI $ffi): CData
    {
        return $ffi->new('RmMaterialsopticalErrorDetail');
    }

    /** Throw when the return code is not 0. */
    public static function check(int $code, CData $detail): void
    {
        if ($code !== 0) {
            throw OpticalException::fromDetail($code, $detail);
        }
    }

    /** Read a text from a char array that ends at the first 0 byte. */
    public static function text(CData $chars, int $size): string
    {
        $raw = FFI::string($chars, $size);
        $end = strpos($raw, "\0");
        return $end === false ? $raw : substr($raw, 0, $end);
    }

    /** Copy a text into a byte buffer (at least one byte). */
    public static function bytes(FFI $ffi, string $text): CData
    {
        $length = strlen($text);
        $buffer = $ffi->new('uint8_t[' . max($length, 1) . ']');
        if ($length > 0) {
            FFI::memcpy($buffer, $text, $length);
        }
        return $buffer;
    }

    /** Copy a list of numbers into a C array (at least one item). */
    public static function values(FFI $ffi, string $type, array $values): CData
    {
        $buffer = $ffi->new($type . '[' . max(count($values), 1) . ']');
        $position = 0;
        foreach ($values as $value) {
            $buffer[$position++] = (float) $value;
        }
        return $buffer;
    }

    /** Copy a list of rows into a C array of rows (at least one row). */
    public static function rows(FFI $ffi, string $type, array $rows, int $width): CData
    {
        $buffer = $ffi->new($type . '[' . max(count($rows), 1) . '][' . $width . ']');
        $position = 0;
        foreach ($rows as $row) {
            if (!is_array($row) || count($row) !== $width) {
                throw OpticalException::local('rows', 'each row must be a list of ' . $width . ' numbers');
            }
            $column = 0;
            foreach ($row as $value) {
                $buffer[$position][$column++] = (float) $value;
            }
            ++$position;
        }
        return $buffer;
    }

    /** Copy a list of exactly $width numbers into a C array. */
    public static function fixed(FFI $ffi, string $type, array $values, int $width): CData
    {
        if (count($values) !== $width) {
            throw OpticalException::local('values', 'the list must have ' . $width . ' numbers');
        }
        return self::values($ffi, $type, $values);
    }

    /** Make a C measured input. */
    public static function measured(FFI $ffi, string $type, Measured $measured): CData
    {
        $record = $ffi->new($type);
        $record->value = $measured->value;
        $record->std_dev = $measured->stdDev;
        return $record;
    }

    /** Make a C complex input. */
    public static function complexIn(FFI $ffi, string $type, Complex $number): CData
    {
        $record = $ffi->new($type);
        $record->re = $number->re;
        $record->im = $number->im;
        return $record;
    }

    /** Make a C material record. The second item holds the buffers that it points to. */
    public static function materialIn(FFI $ffi, Material $material): array
    {
        $name = self::bytes($ffi, $material->name);
        $references = self::bytes($ffi, $material->references);
        $coefficients = self::values($ffi, 'double', $material->coefficients);
        $record = $ffi->new('RmMaterialsopticalMaterial');
        $record->name = $ffi->cast('const uint8_t *', $name);
        $record->name_len = strlen($material->name);
        $record->formula = $material->formula;
        $record->coefficients = $ffi->cast('const double *', $coefficients);
        $record->coefficients_len = count($material->coefficients);
        $record->range_um[0] = $material->rangeUm[0];
        $record->range_um[1] = $material->rangeUm[1];
        $record->references = $ffi->cast('const uint8_t *', $references);
        $record->references_len = strlen($material->references);
        return [$record, [$name, $references, $coefficients]];
    }

    /** Copy a C material record. */
    public static function material(CData $record): Material
    {
        $coefficients = [];
        for ($i = 0; $i < $record->coefficients_len; ++$i) {
            $coefficients[] = $record->coefficients[$i];
        }
        return new Material(
            self::pointerText($record->name, $record->name_len),
            $record->formula,
            $coefficients,
            [$record->range_um[0], $record->range_um[1]],
            self::pointerText($record->references, $record->references_len),
        );
    }

    /** Copy a C formula entry. */
    public static function formulaEntry(CData $record): FormulaEntry
    {
        $coefficients = [];
        for ($i = 0; $i < $record->count; ++$i) {
            $coefficients[] = $record->coefficients[$i];
        }
        return new FormulaEntry(
            $record->formula,
            [$record->range_um[0], $record->range_um[1]],
            $coefficients,
            self::pointerText($record->references, $record->references_len),
        );
    }

    /** Copy the rows that a table parse wrote. */
    public static function tableRows(CData $rows, int $written): array
    {
        $list = [];
        for ($i = 0; $i < $written; ++$i) {
            $list[] = [$rows[$i][0], $rows[$i][1], $rows[$i][2]];
        }
        return $list;
    }

    /** Copy bytes that a C pointer borrows. */
    public static function pointerText(?CData $pointer, int $length): string
    {
        return $length === 0 || $pointer === null ? '' : FFI::string($pointer, $length);
    }

    /** Make a flat C matrix from a matrix (list of rows) or a flat list; null stays null. */
    public static function matrix(FFI $ffi, ?array $corr, int $size): ?CData
    {
        if ($corr === null) {
            return null;
        }
        $flat = [];
        foreach ($corr as $item) {
            if (is_array($item)) {
                array_push($flat, ...$item);
            } else {
                $flat[] = $item;
            }
        }
        if (count($flat) !== $size * $size) {
            throw OpticalException::local('corr', 'the matrix must have ' . $size . ' rows of ' . $size);
        }
        return self::values($ffi, 'double', $flat);
    }

    /** Call a propagate function of the C library. */
    public static function propagate(
        string $function,
        array $values,
        array $stdDevs,
        ?array $corr,
        array $options,
    ): Propagation {
        $outputs = $options['outputs'];
        $withGradient = $options['gradient'] ?? false;
        $material = $options['material'] ?? null;
        $count = count($values);
        if ($count !== count($stdDevs)) {
            throw OpticalException::local('std_dev', 'values and std_devs need the same length');
        }
        $ffi = self::ffi();
        $detail = self::detail($ffi);
        $arguments = [];
        $keep = null;
        if ($material !== null) {
            $keep = self::materialIn($ffi, $material);
            $arguments[] = FFI::addr($keep[0]);
        }
        $outValue = self::values($ffi, 'double', array_fill(0, $outputs, 0.0));
        $outStd = self::values($ffi, 'double', array_fill(0, $outputs, 0.0));
        $outNote = $ffi->new('int32_t[' . $outputs . ']');
        $outGrad = self::values($ffi, 'double', array_fill(0, $outputs * max($count, 1), 0.0));
        array_push(
            $arguments,
            self::values($ffi, 'double', $values),
            self::values($ffi, 'double', $stdDevs),
            self::matrix($ffi, $corr, $count),
            $outValue,
            $outStd,
            $outNote,
            $withGradient ? $outGrad : null,
            FFI::addr($detail),
        );
        self::check($ffi->{$function}(...$arguments), $detail);
        $result = ['values' => [], 'std' => [], 'notes' => [], 'gradient' => []];
        for ($k = 0; $k < $outputs; ++$k) {
            $result['values'][] = $outValue[$k];
            $result['std'][] = $outStd[$k];
            $result['notes'][] = $outNote[$k];
            $row = [];
            for ($j = 0; $j < $count; ++$j) {
                $row[] = $outGrad[$k * $count + $j];
            }
            $result['gradient'][] = $row;
        }
        return new Propagation(
            $result['values'],
            $result['std'],
            $result['notes'],
            $withGradient ? $result['gradient'] : null,
        );
    }
}
