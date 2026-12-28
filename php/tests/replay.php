<?php

declare(strict_types=1);

// Replay: the rows of tests/data/uncertain_reference.tsv, as the Java ReplayTest reads them.
// Usage: php replay.php [reference table]

require __DIR__ . '/bootstrap.php';

use RiceMath\MaterialsOptical\MaterialsOptical;
use RiceMath\MaterialsOptical\Measured;

$table = $argv[1] ?? repo_root() . '/tests/data/uncertain_reference.tsv';
$lines = file($table, FILE_IGNORE_NEW_LINES);
check($lines !== false, "cannot read $table");

/** Turn a snake_case name into lowerCamelCase. */
function camel(string $name): string
{
    return lcfirst(str_replace(' ', '', ucwords(str_replace('_', ' ', $name))));
}

/** Read one component of a measured result. */
function component(object $out, int $index): object
{
    return match (true) {
        $out instanceof RiceMath\MaterialsOptical\MeasuredOut => $out,
        $out instanceof RiceMath\MaterialsOptical\MeasuredComplexOut => [$out->re, $out->im][$index],
        default => [$out->n, $out->dn, $out->d2n][$index],
    };
}

$replayed = 0;
$functions = [];
foreach ($lines as $line) {
    if ($line === '' || str_starts_with($line, '#') || str_starts_with($line, 'function')) {
        continue;
    }
    $f = explode("\t", $line);
    if (!str_ends_with($f[0], '_u')) {
        continue;
    }
    $base = camel(substr($f[0], 0, -2));
    if (!method_exists(MaterialsOptical::class, $base . 'Measured')) {
        continue;
    }
    $args = array_map('floatval', explode(',', $f[2]));
    $sd = array_map('floatval', explode(',', $f[3]));
    $measured = [];
    foreach ($args as $i => $value) {
        $measured[] = new Measured($value, $sd[$i]);
    }
    $k = (int) $f[4];
    $tol = (float) $f[8];
    $lead = [];
    if ($base === 'refractiveIndex') {
        $lead = [MaterialsOptical::material((int) $f[1])];
        check($lead[0] !== null, 'built-in material ' . $f[1]);
    }
    $out = component(MaterialsOptical::{$base . 'Measured'}(...$lead, ...$measured), $k);
    check(($out->note & 0xFF) !== 2, $f[0] . ' available');
    close((float) $f[5], $out->value, $tol, $f[0] . ' value');
    close((float) $f[7], $out->stdDev, $tol, $f[0] . ' stdDev');
    $propagated = MaterialsOptical::{$base . 'Propagate'}(...$lead, ...[$args, $sd, null, true]);
    close((float) $f[5], $propagated->values[$k], $tol, $f[0] . ' propagate value');
    close((float) $f[7], $propagated->stdDevs[$k], $tol, $f[0] . ' propagate stdDev');
    $gradient = array_map('floatval', explode(',', $f[6]));
    check(count($propagated->gradient[$k]) === count($gradient), $f[0] . ' gradient length');
    foreach ($gradient as $i => $expected) {
        close($expected, $propagated->gradient[$k][$i], $tol, $f[0] . ' gradient ' . $i);
    }
    $functions[$base] = true;
    ++$replayed;
}
check($replayed >= 10, "rows replayed: $replayed");

// The same inputs in float: each F32 form agrees with the double form at 1e-5.
$pairs = [
    ['photonEnergyEv', [0.8]],
    ['wavelengthUm', [1.5]],
    ['conrady', [0.8, 1.5, 0.01, 0.001]],
    ['groupIndex', [0.8, 1.5, -0.1]],
    ['abbeNumber', [1.52, 1.53, 1.51]],
];
foreach ($pairs as [$name, $inputs]) {
    $double = MaterialsOptical::{$name}(...$inputs);
    $single = MaterialsOptical::{$name . 'F32'}(...$inputs);
    close($double, $single, 1e-5, $name . ' float');
    $functions[$name] = true;
}

// Known values of plain calls.
$drude = MaterialsOptical::drude(1.0, 1.0, 2.0, 1.0);
close(-1.0, $drude->re, 1e-12, 'drude re');
close(2.0, $drude->im, 1e-12, 'drude im');
close(2.0, MaterialsOptical::abbeNumber(2.0, 1.5, 1.0), 1e-12, 'abbe number');
$silica = MaterialsOptical::find('fused_silica');
check($silica !== null && $silica->name === 'fused_silica', 'find fused_silica');
close(1.458462, MaterialsOptical::refractiveIndex($silica, 0.5876), 1e-6, 'fused silica index');
check(MaterialsOptical::find('no such material') === null, 'find gives null for an unknown name');
$rows = MaterialsOptical::parseTabulated("DATA:\n  - type: tabulated n\n    data: |\n      1 1.5\n      3 2.5\n");
check(count($rows) === 2 && $rows[1][1] === 2.5, 'parseTabulated rows');
foreach (['drude', 'abbeNumber', 'refractiveIndex', 'find', 'parseTabulated'] as $name) {
    $functions[$name] = true;
}

$names = [];
foreach (header_names(repo_root() . '/capi/include') as $name) {
    $base = preg_replace('/^rm_materials_?optical_/', '', $name);
    $base = camel(preg_replace('/(_f32)?(_u|_propagate)?$/', '', $base));
    $names[$base] = true;
}
foreach (array_keys($names) as $name) {
    if (!isset($functions[$name])) {
        echo "NO REPLAY DATA: $name: the reference table has no row for it\n";
    }
}
echo "replay: $replayed rows compared at the tolerance of the table\n";
