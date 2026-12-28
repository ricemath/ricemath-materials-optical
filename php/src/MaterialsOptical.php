<?php

// Made by tools/gen_php.py from the C headers. DO NOT EDIT.

declare(strict_types=1);

namespace RiceMath\MaterialsOptical;

use FFI;

/** One static method for each function of the C library. */
final class MaterialsOptical
{
    /**
     * Brendel-Bormann permittivity; all frequencies use one common unit. C function: rm_materialsoptical_brendel_bormann.
     */
    public static function brendelBormann(float $omega, float $omegaP, float $f0, float $gamma0, array $oscillators): Complex
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $oscillatorsC = Internal::rows($ffi, 'double', $oscillators, 4);
        $out = $ffi->new('RmMaterialsopticalComplex');
        Internal::check($ffi->rm_materialsoptical_brendel_bormann($omega, $omegaP, $f0, $gamma0, $ffi->cast('const double (*)[4]', $oscillatorsC), count($oscillators), FFI::addr($out), FFI::addr($detail)), $detail);
        return new Complex($out->re, $out->im);
    }

    /**
     * Brendel-Bormann permittivity; all frequencies use one common unit. C function: rm_materialsoptical_brendel_bormann_f32.
     */
    public static function brendelBormannF32(float $omega, float $omegaP, float $f0, float $gamma0, array $oscillators): Complex
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $oscillatorsC = Internal::rows($ffi, 'float', $oscillators, 4);
        $out = $ffi->new('RmMaterialsopticalComplex_f32');
        Internal::check($ffi->rm_materialsoptical_brendel_bormann_f32($omega, $omegaP, $f0, $gamma0, $ffi->cast('const float (*)[4]', $oscillatorsC), count($oscillators), FFI::addr($out), FFI::addr($detail)), $detail);
        return new Complex($out->re, $out->im);
    }

    /**
     * Cauchy index with power terms `[coefficient, power]`. C function: rm_materialsoptical_cauchy.
     */
    public static function cauchy(float $lambda, float $a, array $terms): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $termsC = Internal::rows($ffi, 'double', $terms, 2);
        $out = $ffi->new('double');
        Internal::check($ffi->rm_materialsoptical_cauchy($lambda, $a, $ffi->cast('const double (*)[2]', $termsC), count($terms), FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Cauchy index with power terms `[coefficient, power]`. C function: rm_materialsoptical_cauchy_f32.
     */
    public static function cauchyF32(float $lambda, float $a, array $terms): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $termsC = Internal::rows($ffi, 'float', $terms, 2);
        $out = $ffi->new('float');
        Internal::check($ffi->rm_materialsoptical_cauchy_f32($lambda, $a, $ffi->cast('const float (*)[2]', $termsC), count($terms), FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Conrady index. C function: rm_materialsoptical_conrady.
     */
    public static function conrady(float $lambda, float $a, float $b, float $c): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('double');
        Internal::check($ffi->rm_materialsoptical_conrady($lambda, $a, $b, $c, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Conrady index. C function: rm_materialsoptical_conrady_f32.
     */
    public static function conradyF32(float $lambda, float $a, float $b, float $c): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('float');
        Internal::check($ffi->rm_materialsoptical_conrady_f32($lambda, $a, $b, $c, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Herzberger index from six coefficients. C function: rm_materialsoptical_herzberger.
     */
    public static function herzberger(float $lambda, array $c): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $cC = Internal::fixed($ffi, 'double', $c, 6);
        $out = $ffi->new('double');
        Internal::check($ffi->rm_materialsoptical_herzberger($lambda, $ffi->cast('const double (*)[6]', FFI::addr($cC)), FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Herzberger index from six coefficients. C function: rm_materialsoptical_herzberger_f32.
     */
    public static function herzbergerF32(float $lambda, array $c): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $cC = Internal::fixed($ffi, 'float', $c, 6);
        $out = $ffi->new('float');
        Internal::check($ffi->rm_materialsoptical_herzberger_f32($lambda, $ffi->cast('const float (*)[6]', FFI::addr($cC)), FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Cauchy index and wavelength derivatives `[n, dn, d2n]`. C function: rm_materialsoptical_cauchy_derivatives.
     */
    public static function cauchyDerivatives(float $lambda, float $a, array $terms): array
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $termsC = Internal::rows($ffi, 'double', $terms, 2);
        $out = $ffi->new('double[3]');
        Internal::check($ffi->rm_materialsoptical_cauchy_derivatives($lambda, $a, $ffi->cast('const double (*)[2]', $termsC), count($terms), FFI::addr($out), FFI::addr($detail)), $detail);
        return [$out[0], $out[1], $out[2]];
    }

    /**
     * Cauchy index and wavelength derivatives `[n, dn, d2n]`. C function: rm_materialsoptical_cauchy_derivatives_f32.
     */
    public static function cauchyDerivativesF32(float $lambda, float $a, array $terms): array
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $termsC = Internal::rows($ffi, 'float', $terms, 2);
        $out = $ffi->new('float[3]');
        Internal::check($ffi->rm_materialsoptical_cauchy_derivatives_f32($lambda, $a, $ffi->cast('const float (*)[2]', $termsC), count($terms), FFI::addr($out), FFI::addr($detail)), $detail);
        return [$out[0], $out[1], $out[2]];
    }

    /**
     * Conrady index and wavelength derivatives `[n, dn, d2n]`. C function: rm_materialsoptical_conrady_derivatives.
     */
    public static function conradyDerivatives(float $lambda, float $a, float $b, float $c): array
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('double[3]');
        Internal::check($ffi->rm_materialsoptical_conrady_derivatives($lambda, $a, $b, $c, FFI::addr($out), FFI::addr($detail)), $detail);
        return [$out[0], $out[1], $out[2]];
    }

    /**
     * Conrady index and wavelength derivatives `[n, dn, d2n]`. C function: rm_materialsoptical_conrady_derivatives_f32.
     */
    public static function conradyDerivativesF32(float $lambda, float $a, float $b, float $c): array
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('float[3]');
        Internal::check($ffi->rm_materialsoptical_conrady_derivatives_f32($lambda, $a, $b, $c, FFI::addr($out), FFI::addr($detail)), $detail);
        return [$out[0], $out[1], $out[2]];
    }

    /**
     * Herzberger index and wavelength derivatives `[n, dn, d2n]`. C function: rm_materialsoptical_herzberger_derivatives.
     */
    public static function herzbergerDerivatives(float $lambda, array $c): array
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $cC = Internal::fixed($ffi, 'double', $c, 6);
        $out = $ffi->new('double[3]');
        Internal::check($ffi->rm_materialsoptical_herzberger_derivatives($lambda, $ffi->cast('const double (*)[6]', FFI::addr($cC)), FFI::addr($out), FFI::addr($detail)), $detail);
        return [$out[0], $out[1], $out[2]];
    }

    /**
     * Herzberger index and wavelength derivatives `[n, dn, d2n]`. C function: rm_materialsoptical_herzberger_derivatives_f32.
     */
    public static function herzbergerDerivativesF32(float $lambda, array $c): array
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $cC = Internal::fixed($ffi, 'float', $c, 6);
        $out = $ffi->new('float[3]');
        Internal::check($ffi->rm_materialsoptical_herzberger_derivatives_f32($lambda, $ffi->cast('const float (*)[6]', FFI::addr($cC)), FFI::addr($out), FFI::addr($detail)), $detail);
        return [$out[0], $out[1], $out[2]];
    }

    /**
     * Group index. C function: rm_materialsoptical_group_index.
     */
    public static function groupIndex(float $lambda, float $n, float $dnDlambda): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('double');
        Internal::check($ffi->rm_materialsoptical_group_index($lambda, $n, $dnDlambda, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Group index. C function: rm_materialsoptical_group_index_f32.
     */
    public static function groupIndexF32(float $lambda, float $n, float $dnDlambda): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('float');
        Internal::check($ffi->rm_materialsoptical_group_index_f32($lambda, $n, $dnDlambda, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Group velocity dispersion. C function: rm_materialsoptical_group_velocity_dispersion.
     */
    public static function groupVelocityDispersion(float $lambda, float $d2nDlambda2): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('double');
        Internal::check($ffi->rm_materialsoptical_group_velocity_dispersion($lambda, $d2nDlambda2, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Group velocity dispersion. C function: rm_materialsoptical_group_velocity_dispersion_f32.
     */
    public static function groupVelocityDispersionF32(float $lambda, float $d2nDlambda2): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('float');
        Internal::check($ffi->rm_materialsoptical_group_velocity_dispersion_f32($lambda, $d2nDlambda2, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Dispersion parameter. C function: rm_materialsoptical_dispersion_parameter.
     */
    public static function dispersionParameter(float $lambda, float $d2nDlambda2): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('double');
        Internal::check($ffi->rm_materialsoptical_dispersion_parameter($lambda, $d2nDlambda2, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Dispersion parameter. C function: rm_materialsoptical_dispersion_parameter_f32.
     */
    public static function dispersionParameterF32(float $lambda, float $d2nDlambda2): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('float');
        Internal::check($ffi->rm_materialsoptical_dispersion_parameter_f32($lambda, $d2nDlambda2, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Abbe number. C function: rm_materialsoptical_abbe_number.
     */
    public static function abbeNumber(float $nD, float $nF, float $nC): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('double');
        Internal::check($ffi->rm_materialsoptical_abbe_number($nD, $nF, $nC, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Abbe number. C function: rm_materialsoptical_abbe_number_f32.
     */
    public static function abbeNumberF32(float $nD, float $nF, float $nC): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('float');
        Internal::check($ffi->rm_materialsoptical_abbe_number_f32($nD, $nF, $nC, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Gas refractivity form with terms `[b, c]`. C function: rm_materialsoptical_gas.
     */
    public static function gas(float $lambda, float $a, array $terms): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $termsC = Internal::rows($ffi, 'double', $terms, 2);
        $out = $ffi->new('double');
        Internal::check($ffi->rm_materialsoptical_gas($lambda, $a, $ffi->cast('const double (*)[2]', $termsC), count($terms), FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Gas refractivity form with terms `[b, c]`. C function: rm_materialsoptical_gas_f32.
     */
    public static function gasF32(float $lambda, float $a, array $terms): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $termsC = Internal::rows($ffi, 'float', $terms, 2);
        $out = $ffi->new('float');
        Internal::check($ffi->rm_materialsoptical_gas_f32($lambda, $a, $ffi->cast('const float (*)[2]', $termsC), count($terms), FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Retro form with four coefficients. C function: rm_materialsoptical_retro.
     */
    public static function retro(float $lambda, array $c): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $cC = Internal::fixed($ffi, 'double', $c, 4);
        $out = $ffi->new('double');
        Internal::check($ffi->rm_materialsoptical_retro($lambda, $ffi->cast('const double (*)[4]', FFI::addr($cC)), FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Retro form with four coefficients. C function: rm_materialsoptical_retro_f32.
     */
    public static function retroF32(float $lambda, array $c): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $cC = Internal::fixed($ffi, 'float', $c, 4);
        $out = $ffi->new('float');
        Internal::check($ffi->rm_materialsoptical_retro_f32($lambda, $ffi->cast('const float (*)[4]', FFI::addr($cC)), FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Exotic form with six coefficients. C function: rm_materialsoptical_exotic.
     */
    public static function exotic(float $lambda, array $c): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $cC = Internal::fixed($ffi, 'double', $c, 6);
        $out = $ffi->new('double');
        Internal::check($ffi->rm_materialsoptical_exotic($lambda, $ffi->cast('const double (*)[6]', FFI::addr($cC)), FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Exotic form with six coefficients. C function: rm_materialsoptical_exotic_f32.
     */
    public static function exoticF32(float $lambda, array $c): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $cC = Internal::fixed($ffi, 'float', $c, 6);
        $out = $ffi->new('float');
        Internal::check($ffi->rm_materialsoptical_exotic_f32($lambda, $ffi->cast('const float (*)[6]', FFI::addr($cC)), FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Gas form and wavelength derivatives `[n, dn, d2n]`. C function: rm_materialsoptical_gas_derivatives.
     */
    public static function gasDerivatives(float $lambda, float $a, array $terms): array
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $termsC = Internal::rows($ffi, 'double', $terms, 2);
        $out = $ffi->new('double[3]');
        Internal::check($ffi->rm_materialsoptical_gas_derivatives($lambda, $a, $ffi->cast('const double (*)[2]', $termsC), count($terms), FFI::addr($out), FFI::addr($detail)), $detail);
        return [$out[0], $out[1], $out[2]];
    }

    /**
     * Gas form and wavelength derivatives `[n, dn, d2n]`. C function: rm_materialsoptical_gas_derivatives_f32.
     */
    public static function gasDerivativesF32(float $lambda, float $a, array $terms): array
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $termsC = Internal::rows($ffi, 'float', $terms, 2);
        $out = $ffi->new('float[3]');
        Internal::check($ffi->rm_materialsoptical_gas_derivatives_f32($lambda, $a, $ffi->cast('const float (*)[2]', $termsC), count($terms), FFI::addr($out), FFI::addr($detail)), $detail);
        return [$out[0], $out[1], $out[2]];
    }

    /**
     * Retro form and wavelength derivatives `[n, dn, d2n]`. C function: rm_materialsoptical_retro_derivatives.
     */
    public static function retroDerivatives(float $lambda, array $c): array
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $cC = Internal::fixed($ffi, 'double', $c, 4);
        $out = $ffi->new('double[3]');
        Internal::check($ffi->rm_materialsoptical_retro_derivatives($lambda, $ffi->cast('const double (*)[4]', FFI::addr($cC)), FFI::addr($out), FFI::addr($detail)), $detail);
        return [$out[0], $out[1], $out[2]];
    }

    /**
     * Retro form and wavelength derivatives `[n, dn, d2n]`. C function: rm_materialsoptical_retro_derivatives_f32.
     */
    public static function retroDerivativesF32(float $lambda, array $c): array
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $cC = Internal::fixed($ffi, 'float', $c, 4);
        $out = $ffi->new('float[3]');
        Internal::check($ffi->rm_materialsoptical_retro_derivatives_f32($lambda, $ffi->cast('const float (*)[4]', FFI::addr($cC)), FFI::addr($out), FFI::addr($detail)), $detail);
        return [$out[0], $out[1], $out[2]];
    }

    /**
     * Exotic form and wavelength derivatives `[n, dn, d2n]`. C function: rm_materialsoptical_exotic_derivatives.
     */
    public static function exoticDerivatives(float $lambda, array $c): array
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $cC = Internal::fixed($ffi, 'double', $c, 6);
        $out = $ffi->new('double[3]');
        Internal::check($ffi->rm_materialsoptical_exotic_derivatives($lambda, $ffi->cast('const double (*)[6]', FFI::addr($cC)), FFI::addr($out), FFI::addr($detail)), $detail);
        return [$out[0], $out[1], $out[2]];
    }

    /**
     * Exotic form and wavelength derivatives `[n, dn, d2n]`. C function: rm_materialsoptical_exotic_derivatives_f32.
     */
    public static function exoticDerivativesF32(float $lambda, array $c): array
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $cC = Internal::fixed($ffi, 'float', $c, 6);
        $out = $ffi->new('float[3]');
        Internal::check($ffi->rm_materialsoptical_exotic_derivatives_f32($lambda, $ffi->cast('const float (*)[6]', FFI::addr($cC)), FFI::addr($out), FFI::addr($detail)), $detail);
        return [$out[0], $out[1], $out[2]];
    }

    /**
     * Parse the first formula from UTF-8 bytes; references borrow text. C function: rm_materialsoptical_parse_formula.
     */
    public static function parseFormula(string $text): FormulaEntry
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $textC = Internal::bytes($ffi, $text);
        $out = $ffi->new('RmMaterialsopticalFormulaEntry');
        Internal::check($ffi->rm_materialsoptical_parse_formula($textC, strlen($text), FFI::addr($out), FFI::addr($detail)), $detail);
        return Internal::formulaEntry($out);
    }

    /**
     * Parse the first formula from UTF-8 bytes; references borrow text. C function: rm_materialsoptical_parse_formula_f32.
     */
    public static function parseFormulaF32(string $text): FormulaEntry
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $textC = Internal::bytes($ffi, $text);
        $out = $ffi->new('RmMaterialsopticalFormulaEntry_f32');
        Internal::check($ffi->rm_materialsoptical_parse_formula_f32($textC, strlen($text), FFI::addr($out), FFI::addr($detail)), $detail);
        return Internal::formulaEntry($out);
    }

    /**
     * Parse UTF-8 table bytes into caller rows and write their count. C function: rm_materialsoptical_parse_tabulated.
     */
    public static function parseTabulated(string $text): array
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $textC = Internal::bytes($ffi, $text);
        $capacity = substr_count($text, "\n") + 1;
        $out = $ffi->new('double[' . $capacity . '][3]');
        $written = $ffi->new('size_t');
        Internal::check($ffi->rm_materialsoptical_parse_tabulated($textC, strlen($text), $ffi->cast('double (*)[3]', $out), $capacity, FFI::addr($written), FFI::addr($detail)), $detail);
        return Internal::tableRows($out, $written->cdata);
    }

    /**
     * Parse UTF-8 table bytes into caller rows and write their count. C function: rm_materialsoptical_parse_tabulated_f32.
     */
    public static function parseTabulatedF32(string $text): array
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $textC = Internal::bytes($ffi, $text);
        $capacity = substr_count($text, "\n") + 1;
        $out = $ffi->new('float[' . $capacity . '][3]');
        $written = $ffi->new('size_t');
        Internal::check($ffi->rm_materialsoptical_parse_tabulated_f32($textC, strlen($text), $ffi->cast('float (*)[3]', $out), $capacity, FFI::addr($written), FFI::addr($detail)), $detail);
        return Internal::tableRows($out, $written->cdata);
    }

    /**
     * Refractive index n + i k from permittivity. C function: rm_materialsoptical_nk_from_permittivity.
     */
    public static function nkFromPermittivity(Complex $eps): Complex
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $epsC = Internal::complexIn($ffi, 'RmMaterialsopticalComplex', $eps);
        $out = $ffi->new('RmMaterialsopticalComplex');
        Internal::check($ffi->rm_materialsoptical_nk_from_permittivity($epsC, FFI::addr($out), FFI::addr($detail)), $detail);
        return new Complex($out->re, $out->im);
    }

    /**
     * Refractive index n + i k from permittivity. C function: rm_materialsoptical_nk_from_permittivity_f32.
     */
    public static function nkFromPermittivityF32(Complex $eps): Complex
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $epsC = Internal::complexIn($ffi, 'RmMaterialsopticalComplex_f32', $eps);
        $out = $ffi->new('RmMaterialsopticalComplex_f32');
        Internal::check($ffi->rm_materialsoptical_nk_from_permittivity_f32($epsC, FFI::addr($out), FFI::addr($detail)), $detail);
        return new Complex($out->re, $out->im);
    }

    /**
     * Permittivity from n and k. C function: rm_materialsoptical_permittivity_from_nk.
     */
    public static function permittivityFromNk(float $n, float $k): Complex
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('RmMaterialsopticalComplex');
        Internal::check($ffi->rm_materialsoptical_permittivity_from_nk($n, $k, FFI::addr($out), FFI::addr($detail)), $detail);
        return new Complex($out->re, $out->im);
    }

    /**
     * Permittivity from n and k. C function: rm_materialsoptical_permittivity_from_nk_f32.
     */
    public static function permittivityFromNkF32(float $n, float $k): Complex
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('RmMaterialsopticalComplex_f32');
        Internal::check($ffi->rm_materialsoptical_permittivity_from_nk_f32($n, $k, FFI::addr($out), FFI::addr($detail)), $detail);
        return new Complex($out->re, $out->im);
    }

    /**
     * Absorption coefficient in inverse wavelength units. C function: rm_materialsoptical_absorption_coefficient.
     */
    public static function absorptionCoefficient(float $k, float $lambda): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('double');
        Internal::check($ffi->rm_materialsoptical_absorption_coefficient($k, $lambda, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Absorption coefficient in inverse wavelength units. C function: rm_materialsoptical_absorption_coefficient_f32.
     */
    public static function absorptionCoefficientF32(float $k, float $lambda): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('float');
        Internal::check($ffi->rm_materialsoptical_absorption_coefficient_f32($k, $lambda, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Photon energy in eV from wavelength in um. C function: rm_materialsoptical_photon_energy_ev.
     */
    public static function photonEnergyEv(float $lambdaUm): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('double');
        Internal::check($ffi->rm_materialsoptical_photon_energy_ev($lambdaUm, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Photon energy in eV from wavelength in um. C function: rm_materialsoptical_photon_energy_ev_f32.
     */
    public static function photonEnergyEvF32(float $lambdaUm): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('float');
        Internal::check($ffi->rm_materialsoptical_photon_energy_ev_f32($lambdaUm, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Wavelength in um from photon energy in eV. C function: rm_materialsoptical_wavelength_um.
     */
    public static function wavelengthUm(float $energyEv): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('double');
        Internal::check($ffi->rm_materialsoptical_wavelength_um($energyEv, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Wavelength in um from photon energy in eV. C function: rm_materialsoptical_wavelength_um_f32.
     */
    public static function wavelengthUmF32(float $energyEv): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('float');
        Internal::check($ffi->rm_materialsoptical_wavelength_um_f32($energyEv, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Extinction coefficient from absorption and wavelength. C function: rm_materialsoptical_extinction_coefficient.
     */
    public static function extinctionCoefficient(float $alpha, float $lambda): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('double');
        Internal::check($ffi->rm_materialsoptical_extinction_coefficient($alpha, $lambda, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Extinction coefficient from absorption and wavelength. C function: rm_materialsoptical_extinction_coefficient_f32.
     */
    public static function extinctionCoefficientF32(float $alpha, float $lambda): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('float');
        Internal::check($ffi->rm_materialsoptical_extinction_coefficient_f32($alpha, $lambda, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Wavenumber per cm from wavelength in um. C function: rm_materialsoptical_wavenumber_per_cm.
     */
    public static function wavenumberPerCm(float $lambdaUm): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('double');
        Internal::check($ffi->rm_materialsoptical_wavenumber_per_cm($lambdaUm, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Wavenumber per cm from wavelength in um. C function: rm_materialsoptical_wavenumber_per_cm_f32.
     */
    public static function wavenumberPerCmF32(float $lambdaUm): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('float');
        Internal::check($ffi->rm_materialsoptical_wavenumber_per_cm_f32($lambdaUm, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Wavelength in um from wavenumber per cm. C function: rm_materialsoptical_wavelength_from_wavenumber_um.
     */
    public static function wavelengthFromWavenumberUm(float $wavenumberPerCm): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('double');
        Internal::check($ffi->rm_materialsoptical_wavelength_from_wavenumber_um($wavenumberPerCm, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Wavelength in um from wavenumber per cm. C function: rm_materialsoptical_wavelength_from_wavenumber_um_f32.
     */
    public static function wavelengthFromWavenumberUmF32(float $wavenumberPerCm): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('float');
        Internal::check($ffi->rm_materialsoptical_wavelength_from_wavenumber_um_f32($wavenumberPerCm, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Frequency in THz from wavelength in um. C function: rm_materialsoptical_frequency_thz.
     */
    public static function frequencyThz(float $lambdaUm): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('double');
        Internal::check($ffi->rm_materialsoptical_frequency_thz($lambdaUm, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Frequency in THz from wavelength in um. C function: rm_materialsoptical_frequency_thz_f32.
     */
    public static function frequencyThzF32(float $lambdaUm): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('float');
        Internal::check($ffi->rm_materialsoptical_frequency_thz_f32($lambdaUm, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Wavelength in um from frequency in THz. C function: rm_materialsoptical_wavelength_from_frequency_um.
     */
    public static function wavelengthFromFrequencyUm(float $frequencyThz): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('double');
        Internal::check($ffi->rm_materialsoptical_wavelength_from_frequency_um($frequencyThz, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Wavelength in um from frequency in THz. C function: rm_materialsoptical_wavelength_from_frequency_um_f32.
     */
    public static function wavelengthFromFrequencyUmF32(float $frequencyThz): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('float');
        Internal::check($ffi->rm_materialsoptical_wavelength_from_frequency_um_f32($frequencyThz, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Drude permittivity. C function: rm_materialsoptical_drude.
     */
    public static function drude(float $omega, float $epsInf, float $omegaP, float $gamma): Complex
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('RmMaterialsopticalComplex');
        Internal::check($ffi->rm_materialsoptical_drude($omega, $epsInf, $omegaP, $gamma, FFI::addr($out), FFI::addr($detail)), $detail);
        return new Complex($out->re, $out->im);
    }

    /**
     * Drude permittivity. C function: rm_materialsoptical_drude_f32.
     */
    public static function drudeF32(float $omega, float $epsInf, float $omegaP, float $gamma): Complex
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('RmMaterialsopticalComplex_f32');
        Internal::check($ffi->rm_materialsoptical_drude_f32($omega, $epsInf, $omegaP, $gamma, FFI::addr($out), FFI::addr($detail)), $detail);
        return new Complex($out->re, $out->im);
    }

    /**
     * Tauc-Lorentz permittivity. C function: rm_materialsoptical_tauc_lorentz.
     */
    public static function taucLorentz(float $energy, float $epsInf, float $a, float $e0, float $c, float $eg): Complex
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('RmMaterialsopticalComplex');
        Internal::check($ffi->rm_materialsoptical_tauc_lorentz($energy, $epsInf, $a, $e0, $c, $eg, FFI::addr($out), FFI::addr($detail)), $detail);
        return new Complex($out->re, $out->im);
    }

    /**
     * Tauc-Lorentz permittivity. C function: rm_materialsoptical_tauc_lorentz_f32.
     */
    public static function taucLorentzF32(float $energy, float $epsInf, float $a, float $e0, float $c, float $eg): Complex
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('RmMaterialsopticalComplex_f32');
        Internal::check($ffi->rm_materialsoptical_tauc_lorentz_f32($energy, $epsInf, $a, $e0, $c, $eg, FFI::addr($out), FFI::addr($detail)), $detail);
        return new Complex($out->re, $out->im);
    }

    /**
     * Oscillator permittivity with triples. C function: rm_materialsoptical_lorentz.
     */
    public static function lorentz(float $omega, float $epsInf, array $oscillators): Complex
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $oscillatorsC = Internal::rows($ffi, 'double', $oscillators, 3);
        $out = $ffi->new('RmMaterialsopticalComplex');
        Internal::check($ffi->rm_materialsoptical_lorentz($omega, $epsInf, $ffi->cast('const double (*)[3]', $oscillatorsC), count($oscillators), FFI::addr($out), FFI::addr($detail)), $detail);
        return new Complex($out->re, $out->im);
    }

    /**
     * Oscillator permittivity with triples. C function: rm_materialsoptical_lorentz_f32.
     */
    public static function lorentzF32(float $omega, float $epsInf, array $oscillators): Complex
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $oscillatorsC = Internal::rows($ffi, 'float', $oscillators, 3);
        $out = $ffi->new('RmMaterialsopticalComplex_f32');
        Internal::check($ffi->rm_materialsoptical_lorentz_f32($omega, $epsInf, $ffi->cast('const float (*)[3]', $oscillatorsC), count($oscillators), FFI::addr($out), FFI::addr($detail)), $detail);
        return new Complex($out->re, $out->im);
    }

    /**
     * Oscillator permittivity with triples. C function: rm_materialsoptical_drude_lorentz.
     */
    public static function drudeLorentz(float $omega, float $omegaP, float $f0, float $gamma0, array $oscillators): Complex
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $oscillatorsC = Internal::rows($ffi, 'double', $oscillators, 3);
        $out = $ffi->new('RmMaterialsopticalComplex');
        Internal::check($ffi->rm_materialsoptical_drude_lorentz($omega, $omegaP, $f0, $gamma0, $ffi->cast('const double (*)[3]', $oscillatorsC), count($oscillators), FFI::addr($out), FFI::addr($detail)), $detail);
        return new Complex($out->re, $out->im);
    }

    /**
     * Oscillator permittivity with triples. C function: rm_materialsoptical_drude_lorentz_f32.
     */
    public static function drudeLorentzF32(float $omega, float $omegaP, float $f0, float $gamma0, array $oscillators): Complex
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $oscillatorsC = Internal::rows($ffi, 'float', $oscillators, 3);
        $out = $ffi->new('RmMaterialsopticalComplex_f32');
        Internal::check($ffi->rm_materialsoptical_drude_lorentz_f32($omega, $omegaP, $f0, $gamma0, $ffi->cast('const float (*)[3]', $oscillatorsC), count($oscillators), FFI::addr($out), FFI::addr($detail)), $detail);
        return new Complex($out->re, $out->im);
    }

    /**
     * Index model; derivatives return `[n, dn, d2n]`. C function: rm_materialsoptical_polynomial.
     */
    public static function polynomial(float $lambda, float $a, array $terms): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $termsC = Internal::rows($ffi, 'double', $terms, 2);
        $out = $ffi->new('double');
        Internal::check($ffi->rm_materialsoptical_polynomial($lambda, $a, $ffi->cast('const double (*)[2]', $termsC), count($terms), FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Index model; derivatives return `[n, dn, d2n]`. C function: rm_materialsoptical_polynomial_f32.
     */
    public static function polynomialF32(float $lambda, float $a, array $terms): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $termsC = Internal::rows($ffi, 'float', $terms, 2);
        $out = $ffi->new('float');
        Internal::check($ffi->rm_materialsoptical_polynomial_f32($lambda, $a, $ffi->cast('const float (*)[2]', $termsC), count($terms), FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Index model; derivatives return `[n, dn, d2n]`. C function: rm_materialsoptical_polynomial_derivatives.
     */
    public static function polynomialDerivatives(float $lambda, float $a, array $terms): array
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $termsC = Internal::rows($ffi, 'double', $terms, 2);
        $out = $ffi->new('double[3]');
        Internal::check($ffi->rm_materialsoptical_polynomial_derivatives($lambda, $a, $ffi->cast('const double (*)[2]', $termsC), count($terms), FFI::addr($out), FFI::addr($detail)), $detail);
        return [$out[0], $out[1], $out[2]];
    }

    /**
     * Index model; derivatives return `[n, dn, d2n]`. C function: rm_materialsoptical_polynomial_derivatives_f32.
     */
    public static function polynomialDerivativesF32(float $lambda, float $a, array $terms): array
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $termsC = Internal::rows($ffi, 'float', $terms, 2);
        $out = $ffi->new('float[3]');
        Internal::check($ffi->rm_materialsoptical_polynomial_derivatives_f32($lambda, $a, $ffi->cast('const float (*)[2]', $termsC), count($terms), FFI::addr($out), FFI::addr($detail)), $detail);
        return [$out[0], $out[1], $out[2]];
    }

    /**
     * Index model; derivatives return `[n, dn, d2n]`. C function: rm_materialsoptical_sellmeier.
     */
    public static function sellmeier(float $lambda, float $a, array $terms): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $termsC = Internal::rows($ffi, 'double', $terms, 2);
        $out = $ffi->new('double');
        Internal::check($ffi->rm_materialsoptical_sellmeier($lambda, $a, $ffi->cast('const double (*)[2]', $termsC), count($terms), FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Index model; derivatives return `[n, dn, d2n]`. C function: rm_materialsoptical_sellmeier_f32.
     */
    public static function sellmeierF32(float $lambda, float $a, array $terms): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $termsC = Internal::rows($ffi, 'float', $terms, 2);
        $out = $ffi->new('float');
        Internal::check($ffi->rm_materialsoptical_sellmeier_f32($lambda, $a, $ffi->cast('const float (*)[2]', $termsC), count($terms), FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Index model; derivatives return `[n, dn, d2n]`. C function: rm_materialsoptical_sellmeier2.
     */
    public static function sellmeier2(float $lambda, float $a, array $terms): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $termsC = Internal::rows($ffi, 'double', $terms, 2);
        $out = $ffi->new('double');
        Internal::check($ffi->rm_materialsoptical_sellmeier2($lambda, $a, $ffi->cast('const double (*)[2]', $termsC), count($terms), FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Index model; derivatives return `[n, dn, d2n]`. C function: rm_materialsoptical_sellmeier2_f32.
     */
    public static function sellmeier2F32(float $lambda, float $a, array $terms): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $termsC = Internal::rows($ffi, 'float', $terms, 2);
        $out = $ffi->new('float');
        Internal::check($ffi->rm_materialsoptical_sellmeier2_f32($lambda, $a, $ffi->cast('const float (*)[2]', $termsC), count($terms), FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Index model; derivatives return `[n, dn, d2n]`. C function: rm_materialsoptical_sellmeier_derivatives.
     */
    public static function sellmeierDerivatives(float $lambda, float $a, array $terms): array
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $termsC = Internal::rows($ffi, 'double', $terms, 2);
        $out = $ffi->new('double[3]');
        Internal::check($ffi->rm_materialsoptical_sellmeier_derivatives($lambda, $a, $ffi->cast('const double (*)[2]', $termsC), count($terms), FFI::addr($out), FFI::addr($detail)), $detail);
        return [$out[0], $out[1], $out[2]];
    }

    /**
     * Index model; derivatives return `[n, dn, d2n]`. C function: rm_materialsoptical_sellmeier_derivatives_f32.
     */
    public static function sellmeierDerivativesF32(float $lambda, float $a, array $terms): array
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $termsC = Internal::rows($ffi, 'float', $terms, 2);
        $out = $ffi->new('float[3]');
        Internal::check($ffi->rm_materialsoptical_sellmeier_derivatives_f32($lambda, $a, $ffi->cast('const float (*)[2]', $termsC), count($terms), FFI::addr($out), FFI::addr($detail)), $detail);
        return [$out[0], $out[1], $out[2]];
    }

    /**
     * Formula 4 with 17 coefficients. C function: rm_materialsoptical_formula4.
     */
    public static function formula4(float $lambda, array $c): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $cC = Internal::fixed($ffi, 'double', $c, 17);
        $out = $ffi->new('double');
        Internal::check($ffi->rm_materialsoptical_formula4($lambda, $ffi->cast('const double (*)[17]', FFI::addr($cC)), FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Formula 4 with 17 coefficients. C function: rm_materialsoptical_formula4_f32.
     */
    public static function formula4F32(float $lambda, array $c): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $cC = Internal::fixed($ffi, 'float', $c, 17);
        $out = $ffi->new('float');
        Internal::check($ffi->rm_materialsoptical_formula4_f32($lambda, $ffi->cast('const float (*)[17]', FFI::addr($cC)), FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Formula 4 with 17 coefficients. C function: rm_materialsoptical_formula4_derivatives.
     */
    public static function formula4Derivatives(float $lambda, array $c): array
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $cC = Internal::fixed($ffi, 'double', $c, 17);
        $out = $ffi->new('double[3]');
        Internal::check($ffi->rm_materialsoptical_formula4_derivatives($lambda, $ffi->cast('const double (*)[17]', FFI::addr($cC)), FFI::addr($out), FFI::addr($detail)), $detail);
        return [$out[0], $out[1], $out[2]];
    }

    /**
     * Formula 4 with 17 coefficients. C function: rm_materialsoptical_formula4_derivatives_f32.
     */
    public static function formula4DerivativesF32(float $lambda, array $c): array
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $cC = Internal::fixed($ffi, 'float', $c, 17);
        $out = $ffi->new('float[3]');
        Internal::check($ffi->rm_materialsoptical_formula4_derivatives_f32($lambda, $ffi->cast('const float (*)[17]', FFI::addr($cC)), FFI::addr($out), FFI::addr($detail)), $detail);
        return [$out[0], $out[1], $out[2]];
    }

    /**
     * Evaluate a numbered formula. C function: rm_materialsoptical_evaluate.
     */
    public static function evaluate(int $formula, array $coefficients, float $lambda): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $coefficientsC = Internal::values($ffi, 'double', $coefficients);
        $out = $ffi->new('double');
        Internal::check($ffi->rm_materialsoptical_evaluate($formula, $coefficientsC, count($coefficients), $lambda, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Evaluate a numbered formula. C function: rm_materialsoptical_evaluate_f32.
     */
    public static function evaluateF32(int $formula, array $coefficients, float $lambda): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $coefficientsC = Internal::values($ffi, 'float', $coefficients);
        $out = $ffi->new('float');
        Internal::check($ffi->rm_materialsoptical_evaluate_f32($formula, $coefficientsC, count($coefficients), $lambda, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Look up a built-in material; absent records have present = 0. C function: rm_materialsoptical_material.
     */
    public static function material(int $index): ?Material
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('RmMaterialsopticalOptionalMaterial');
        Internal::check($ffi->rm_materialsoptical_material($index, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->present === 0 ? null : Internal::material($out->value);
    }

    /**
     * Look up a built-in material; absent records have present = 0. C function: rm_materialsoptical_material_f32.
     */
    public static function materialF32(int $index): ?Material
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $out = $ffi->new('RmMaterialsopticalOptionalMaterial');
        Internal::check($ffi->rm_materialsoptical_material_f32($index, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->present === 0 ? null : Internal::material($out->value);
    }

    /**
     * Find a material by exact UTF-8 name; absent records have present = 0. C function: rm_materialsoptical_find.
     */
    public static function find(string $name): ?Material
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $nameC = Internal::bytes($ffi, $name);
        $out = $ffi->new('RmMaterialsopticalOptionalMaterial');
        Internal::check($ffi->rm_materialsoptical_find($nameC, strlen($name), FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->present === 0 ? null : Internal::material($out->value);
    }

    /**
     * Find a material by exact UTF-8 name; absent records have present = 0. C function: rm_materialsoptical_find_f32.
     */
    public static function findF32(string $name): ?Material
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $nameC = Internal::bytes($ffi, $name);
        $out = $ffi->new('RmMaterialsopticalOptionalMaterial');
        Internal::check($ffi->rm_materialsoptical_find_f32($nameC, strlen($name), FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->present === 0 ? null : Internal::material($out->value);
    }

    /**
     * Evaluate a material record at a wavelength in micrometres. C function: rm_materialsoptical_refractive_index.
     */
    public static function refractiveIndex(Material $material, float $lambdaUm): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        [$materialC, $materialKeep] = Internal::materialIn($ffi, $material);
        $out = $ffi->new('double');
        Internal::check($ffi->rm_materialsoptical_refractive_index(FFI::addr($materialC), $lambdaUm, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Evaluate a material record at a wavelength in micrometres. C function: rm_materialsoptical_refractive_index_f32.
     */
    public static function refractiveIndexF32(Material $material, float $lambdaUm): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        [$materialC, $materialKeep] = Internal::materialIn($ffi, $material);
        $out = $ffi->new('float');
        Internal::check($ffi->rm_materialsoptical_refractive_index_f32(FFI::addr($materialC), $lambdaUm, FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Interpolate wavelength, n, k triples. C function: rm_materialsoptical_interpolate_nk.
     */
    public static function interpolateNk(float $lambda, array $table): Complex
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $tableC = Internal::rows($ffi, 'double', $table, 3);
        $out = $ffi->new('RmMaterialsopticalComplex');
        Internal::check($ffi->rm_materialsoptical_interpolate_nk($lambda, $ffi->cast('const double (*)[3]', $tableC), count($table), FFI::addr($out), FFI::addr($detail)), $detail);
        return new Complex($out->re, $out->im);
    }

    /**
     * Interpolate wavelength, n, k triples. C function: rm_materialsoptical_interpolate_nk_f32.
     */
    public static function interpolateNkF32(float $lambda, array $table): Complex
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $tableC = Internal::rows($ffi, 'float', $table, 3);
        $out = $ffi->new('RmMaterialsopticalComplex_f32');
        Internal::check($ffi->rm_materialsoptical_interpolate_nk_f32($lambda, $ffi->cast('const float (*)[3]', $tableC), count($table), FFI::addr($out), FFI::addr($detail)), $detail);
        return new Complex($out->re, $out->im);
    }

    /**
     * Kramers-Kronig real permittivity from energy, eps2 pairs. C function: rm_materialsoptical_kk_eps1.
     */
    public static function kkEps1(float $energy, float $epsInf, array $table): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $tableC = Internal::rows($ffi, 'double', $table, 2);
        $out = $ffi->new('double');
        Internal::check($ffi->rm_materialsoptical_kk_eps1($energy, $epsInf, $ffi->cast('const double (*)[2]', $tableC), count($table), FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Kramers-Kronig real permittivity from energy, eps2 pairs. C function: rm_materialsoptical_kk_eps1_f32.
     */
    public static function kkEps1F32(float $energy, float $epsInf, array $table): float
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $tableC = Internal::rows($ffi, 'float', $table, 2);
        $out = $ffi->new('float');
        Internal::check($ffi->rm_materialsoptical_kk_eps1_f32($energy, $epsInf, $ffi->cast('const float (*)[2]', $tableC), count($table), FFI::addr($out), FFI::addr($detail)), $detail);
        return $out->cdata;
    }

    /**
     * Extract the low-byte error kind. C function: rm_materialsoptical_error_kind.
     */
    public static function errorKind(int $code): int
    {
        $ffi = Internal::ffi();
        return $ffi->rm_materialsoptical_error_kind($code);
    }

    /**
     * Static nul-terminated name of an error kind. C function: rm_materialsoptical_error_kind_name.
     */
    public static function errorKindName(int $code): string
    {
        $ffi = Internal::ffi();
        return $ffi->rm_materialsoptical_error_kind_name($code);
    }

    /**
     * Static nul-terminated crate version. C function: rm_materialsoptical_version.
     */
    public static function version(): string
    {
        $ffi = Internal::ffi();
        return $ffi->rm_materialsoptical_version();
    }

    /**
     * Static nul-terminated text for a note; unknown notes give "unknown note". C function: rm_materials_optical_note_text.
     */
    public static function noteText(int $note): string
    {
        $ffi = Internal::ffi();
        return $ffi->rm_materials_optical_note_text($note);
    }

    /**
     * Propagated uncertainty of `absorption_coefficient(k, lambda)`. C function: rm_materials_optical_absorption_coefficient_propagate.
     */
    public static function absorptionCoefficientPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Propagation
    {
        return Internal::propagate('rm_materials_optical_absorption_coefficient_propagate', $values, $stdDevs, $corr, ['outputs' => 1, 'gradient' => $gradient]);
    }

    /**
     * Propagated uncertainty of `extinction_coefficient(alpha, lambda)`. C function: rm_materials_optical_extinction_coefficient_propagate.
     */
    public static function extinctionCoefficientPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Propagation
    {
        return Internal::propagate('rm_materials_optical_extinction_coefficient_propagate', $values, $stdDevs, $corr, ['outputs' => 1, 'gradient' => $gradient]);
    }

    /**
     * Propagated uncertainty of `photon_energy_ev(lambda_um)`. C function: rm_materials_optical_photon_energy_ev_propagate.
     */
    public static function photonEnergyEvPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Propagation
    {
        return Internal::propagate('rm_materials_optical_photon_energy_ev_propagate', $values, $stdDevs, $corr, ['outputs' => 1, 'gradient' => $gradient]);
    }

    /**
     * Propagated uncertainty of `wavelength_um(energy_ev)`. C function: rm_materials_optical_wavelength_um_propagate.
     */
    public static function wavelengthUmPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Propagation
    {
        return Internal::propagate('rm_materials_optical_wavelength_um_propagate', $values, $stdDevs, $corr, ['outputs' => 1, 'gradient' => $gradient]);
    }

    /**
     * Propagated uncertainty of `wavenumber_per_cm(lambda_um)`. C function: rm_materials_optical_wavenumber_per_cm_propagate.
     */
    public static function wavenumberPerCmPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Propagation
    {
        return Internal::propagate('rm_materials_optical_wavenumber_per_cm_propagate', $values, $stdDevs, $corr, ['outputs' => 1, 'gradient' => $gradient]);
    }

    /**
     * Propagated uncertainty of `wavelength_from_wavenumber_um(wavenumber_per_cm)`. C function: rm_materials_optical_wavelength_from_wavenumber_um_propagate.
     */
    public static function wavelengthFromWavenumberUmPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Propagation
    {
        return Internal::propagate('rm_materials_optical_wavelength_from_wavenumber_um_propagate', $values, $stdDevs, $corr, ['outputs' => 1, 'gradient' => $gradient]);
    }

    /**
     * Propagated uncertainty of `frequency_thz(lambda_um)`. C function: rm_materials_optical_frequency_thz_propagate.
     */
    public static function frequencyThzPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Propagation
    {
        return Internal::propagate('rm_materials_optical_frequency_thz_propagate', $values, $stdDevs, $corr, ['outputs' => 1, 'gradient' => $gradient]);
    }

    /**
     * Propagated uncertainty of `wavelength_from_frequency_um(frequency_thz)`. C function: rm_materials_optical_wavelength_from_frequency_um_propagate.
     */
    public static function wavelengthFromFrequencyUmPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Propagation
    {
        return Internal::propagate('rm_materials_optical_wavelength_from_frequency_um_propagate', $values, $stdDevs, $corr, ['outputs' => 1, 'gradient' => $gradient]);
    }

    /**
     * Propagated uncertainty of `permittivity_from_nk(n, k)`; outputs are re, im. C function: rm_materials_optical_permittivity_from_nk_propagate.
     */
    public static function permittivityFromNkPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Propagation
    {
        return Internal::propagate('rm_materials_optical_permittivity_from_nk_propagate', $values, $stdDevs, $corr, ['outputs' => 2, 'gradient' => $gradient]);
    }

    /**
     * Propagated uncertainty of `nk_from_permittivity(eps)`; inputs are eps.re and eps.im, outputs are n, k. C function: rm_materials_optical_nk_from_permittivity_propagate.
     */
    public static function nkFromPermittivityPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Propagation
    {
        return Internal::propagate('rm_materials_optical_nk_from_permittivity_propagate', $values, $stdDevs, $corr, ['outputs' => 2, 'gradient' => $gradient]);
    }

    /**
     * Propagated uncertainty of `drude`; outputs `re` and `im`. C function: rm_materials_optical_drude_propagate.
     */
    public static function drudePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Propagation
    {
        return Internal::propagate('rm_materials_optical_drude_propagate', $values, $stdDevs, $corr, ['outputs' => 2, 'gradient' => $gradient]);
    }

    /**
     * Propagated uncertainty of `tauc_lorentz`; outputs `re` and `im`. C function: rm_materials_optical_tauc_lorentz_propagate.
     */
    public static function taucLorentzPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Propagation
    {
        return Internal::propagate('rm_materials_optical_tauc_lorentz_propagate', $values, $stdDevs, $corr, ['outputs' => 2, 'gradient' => $gradient]);
    }

    /**
     * Propagated uncertainty of `conrady(lambda, a, b, c)`. C function: rm_materials_optical_conrady_propagate.
     */
    public static function conradyPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Propagation
    {
        return Internal::propagate('rm_materials_optical_conrady_propagate', $values, $stdDevs, $corr, ['outputs' => 1, 'gradient' => $gradient]);
    }

    /**
     * Propagated uncertainty of `conrady_derivatives`; outputs `n`, `dn` and `d2n`. C function: rm_materials_optical_conrady_derivatives_propagate.
     */
    public static function conradyDerivativesPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Propagation
    {
        return Internal::propagate('rm_materials_optical_conrady_derivatives_propagate', $values, $stdDevs, $corr, ['outputs' => 3, 'gradient' => $gradient]);
    }

    /**
     * Propagated uncertainty of `group_index(lambda, n, dn_dlambda)`. C function: rm_materials_optical_group_index_propagate.
     */
    public static function groupIndexPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Propagation
    {
        return Internal::propagate('rm_materials_optical_group_index_propagate', $values, $stdDevs, $corr, ['outputs' => 1, 'gradient' => $gradient]);
    }

    /**
     * Propagated uncertainty of `group_velocity_dispersion(lambda, d2n_dlambda2)`. C function: rm_materials_optical_group_velocity_dispersion_propagate.
     */
    public static function groupVelocityDispersionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Propagation
    {
        return Internal::propagate('rm_materials_optical_group_velocity_dispersion_propagate', $values, $stdDevs, $corr, ['outputs' => 1, 'gradient' => $gradient]);
    }

    /**
     * Propagated uncertainty of `dispersion_parameter(lambda, d2n_dlambda2)`. C function: rm_materials_optical_dispersion_parameter_propagate.
     */
    public static function dispersionParameterPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Propagation
    {
        return Internal::propagate('rm_materials_optical_dispersion_parameter_propagate', $values, $stdDevs, $corr, ['outputs' => 1, 'gradient' => $gradient]);
    }

    /**
     * Propagated uncertainty of `abbe_number(n_d, n_f, n_c)`. C function: rm_materials_optical_abbe_number_propagate.
     */
    public static function abbeNumberPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Propagation
    {
        return Internal::propagate('rm_materials_optical_abbe_number_propagate', $values, $stdDevs, $corr, ['outputs' => 1, 'gradient' => $gradient]);
    }

    /**
     * Propagated uncertainty of refractive_index(material, lambda_um); the material comes first. C function: rm_materials_optical_refractive_index_propagate.
     */
    public static function refractiveIndexPropagate(Material $material, array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Propagation
    {
        return Internal::propagate('rm_materials_optical_refractive_index_propagate', $values, $stdDevs, $corr, ['outputs' => 1, 'gradient' => $gradient, 'material' => $material]);
    }

    /**
     * Measured `absorption_coefficient(k, lambda)`. C function: rm_materials_optical_absorption_coefficient_u.
     */
    public static function absorptionCoefficientMeasured(Measured $k, Measured $lambda): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $kC = Internal::measured($ffi, 'RmMeasured', $k);
        $lambdaC = Internal::measured($ffi, 'RmMeasured', $lambda);
        $out = $ffi->new('RmMeasuredOut');
        Internal::check($ffi->rm_materials_optical_absorption_coefficient_u($kC, $lambdaC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `absorption_coefficient(k, lambda)`. C function: rm_materials_optical_absorption_coefficient_f32_u.
     */
    public static function absorptionCoefficientF32Measured(Measured $k, Measured $lambda): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $kC = Internal::measured($ffi, 'RmMeasured_f32', $k);
        $lambdaC = Internal::measured($ffi, 'RmMeasured_f32', $lambda);
        $out = $ffi->new('RmMeasuredOut_f32');
        Internal::check($ffi->rm_materials_optical_absorption_coefficient_f32_u($kC, $lambdaC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `extinction_coefficient(alpha, lambda)`. C function: rm_materials_optical_extinction_coefficient_u.
     */
    public static function extinctionCoefficientMeasured(Measured $alpha, Measured $lambda): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $alphaC = Internal::measured($ffi, 'RmMeasured', $alpha);
        $lambdaC = Internal::measured($ffi, 'RmMeasured', $lambda);
        $out = $ffi->new('RmMeasuredOut');
        Internal::check($ffi->rm_materials_optical_extinction_coefficient_u($alphaC, $lambdaC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `extinction_coefficient(alpha, lambda)`. C function: rm_materials_optical_extinction_coefficient_f32_u.
     */
    public static function extinctionCoefficientF32Measured(Measured $alpha, Measured $lambda): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $alphaC = Internal::measured($ffi, 'RmMeasured_f32', $alpha);
        $lambdaC = Internal::measured($ffi, 'RmMeasured_f32', $lambda);
        $out = $ffi->new('RmMeasuredOut_f32');
        Internal::check($ffi->rm_materials_optical_extinction_coefficient_f32_u($alphaC, $lambdaC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `photon_energy_ev(lambda_um)`. C function: rm_materials_optical_photon_energy_ev_u.
     */
    public static function photonEnergyEvMeasured(Measured $lambdaUm): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $lambdaUmC = Internal::measured($ffi, 'RmMeasured', $lambdaUm);
        $out = $ffi->new('RmMeasuredOut');
        Internal::check($ffi->rm_materials_optical_photon_energy_ev_u($lambdaUmC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `photon_energy_ev(lambda_um)`. C function: rm_materials_optical_photon_energy_ev_f32_u.
     */
    public static function photonEnergyEvF32Measured(Measured $lambdaUm): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $lambdaUmC = Internal::measured($ffi, 'RmMeasured_f32', $lambdaUm);
        $out = $ffi->new('RmMeasuredOut_f32');
        Internal::check($ffi->rm_materials_optical_photon_energy_ev_f32_u($lambdaUmC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `wavelength_um(energy_ev)`. C function: rm_materials_optical_wavelength_um_u.
     */
    public static function wavelengthUmMeasured(Measured $energyEv): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $energyEvC = Internal::measured($ffi, 'RmMeasured', $energyEv);
        $out = $ffi->new('RmMeasuredOut');
        Internal::check($ffi->rm_materials_optical_wavelength_um_u($energyEvC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `wavelength_um(energy_ev)`. C function: rm_materials_optical_wavelength_um_f32_u.
     */
    public static function wavelengthUmF32Measured(Measured $energyEv): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $energyEvC = Internal::measured($ffi, 'RmMeasured_f32', $energyEv);
        $out = $ffi->new('RmMeasuredOut_f32');
        Internal::check($ffi->rm_materials_optical_wavelength_um_f32_u($energyEvC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `wavenumber_per_cm(lambda_um)`. C function: rm_materials_optical_wavenumber_per_cm_u.
     */
    public static function wavenumberPerCmMeasured(Measured $lambdaUm): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $lambdaUmC = Internal::measured($ffi, 'RmMeasured', $lambdaUm);
        $out = $ffi->new('RmMeasuredOut');
        Internal::check($ffi->rm_materials_optical_wavenumber_per_cm_u($lambdaUmC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `wavenumber_per_cm(lambda_um)`. C function: rm_materials_optical_wavenumber_per_cm_f32_u.
     */
    public static function wavenumberPerCmF32Measured(Measured $lambdaUm): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $lambdaUmC = Internal::measured($ffi, 'RmMeasured_f32', $lambdaUm);
        $out = $ffi->new('RmMeasuredOut_f32');
        Internal::check($ffi->rm_materials_optical_wavenumber_per_cm_f32_u($lambdaUmC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `wavelength_from_wavenumber_um(wavenumber_per_cm)`. C function: rm_materials_optical_wavelength_from_wavenumber_um_u.
     */
    public static function wavelengthFromWavenumberUmMeasured(Measured $wavenumberPerCm): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $wavenumberPerCmC = Internal::measured($ffi, 'RmMeasured', $wavenumberPerCm);
        $out = $ffi->new('RmMeasuredOut');
        Internal::check($ffi->rm_materials_optical_wavelength_from_wavenumber_um_u($wavenumberPerCmC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `wavelength_from_wavenumber_um(wavenumber_per_cm)`. C function: rm_materials_optical_wavelength_from_wavenumber_um_f32_u.
     */
    public static function wavelengthFromWavenumberUmF32Measured(Measured $wavenumberPerCm): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $wavenumberPerCmC = Internal::measured($ffi, 'RmMeasured_f32', $wavenumberPerCm);
        $out = $ffi->new('RmMeasuredOut_f32');
        Internal::check($ffi->rm_materials_optical_wavelength_from_wavenumber_um_f32_u($wavenumberPerCmC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `frequency_thz(lambda_um)`. C function: rm_materials_optical_frequency_thz_u.
     */
    public static function frequencyThzMeasured(Measured $lambdaUm): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $lambdaUmC = Internal::measured($ffi, 'RmMeasured', $lambdaUm);
        $out = $ffi->new('RmMeasuredOut');
        Internal::check($ffi->rm_materials_optical_frequency_thz_u($lambdaUmC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `frequency_thz(lambda_um)`. C function: rm_materials_optical_frequency_thz_f32_u.
     */
    public static function frequencyThzF32Measured(Measured $lambdaUm): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $lambdaUmC = Internal::measured($ffi, 'RmMeasured_f32', $lambdaUm);
        $out = $ffi->new('RmMeasuredOut_f32');
        Internal::check($ffi->rm_materials_optical_frequency_thz_f32_u($lambdaUmC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `wavelength_from_frequency_um(frequency_thz)`. C function: rm_materials_optical_wavelength_from_frequency_um_u.
     */
    public static function wavelengthFromFrequencyUmMeasured(Measured $frequencyThz): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $frequencyThzC = Internal::measured($ffi, 'RmMeasured', $frequencyThz);
        $out = $ffi->new('RmMeasuredOut');
        Internal::check($ffi->rm_materials_optical_wavelength_from_frequency_um_u($frequencyThzC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `wavelength_from_frequency_um(frequency_thz)`. C function: rm_materials_optical_wavelength_from_frequency_um_f32_u.
     */
    public static function wavelengthFromFrequencyUmF32Measured(Measured $frequencyThz): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $frequencyThzC = Internal::measured($ffi, 'RmMeasured_f32', $frequencyThz);
        $out = $ffi->new('RmMeasuredOut_f32');
        Internal::check($ffi->rm_materials_optical_wavelength_from_frequency_um_f32_u($frequencyThzC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `permittivity_from_nk(n, k)`. C function: rm_materials_optical_permittivity_from_nk_u.
     */
    public static function permittivityFromNkMeasured(Measured $n, Measured $k): MeasuredComplexOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $nC = Internal::measured($ffi, 'RmMeasured', $n);
        $kC = Internal::measured($ffi, 'RmMeasured', $k);
        $out = $ffi->new('RmMeasuredComplexOut');
        Internal::check($ffi->rm_materials_optical_permittivity_from_nk_u($nC, $kC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredComplexOut::fromC($out);
    }

    /**
     * Measured `permittivity_from_nk(n, k)`. C function: rm_materials_optical_permittivity_from_nk_f32_u.
     */
    public static function permittivityFromNkF32Measured(Measured $n, Measured $k): MeasuredComplexOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $nC = Internal::measured($ffi, 'RmMeasured_f32', $n);
        $kC = Internal::measured($ffi, 'RmMeasured_f32', $k);
        $out = $ffi->new('RmMeasuredComplexOut_f32');
        Internal::check($ffi->rm_materials_optical_permittivity_from_nk_f32_u($nC, $kC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredComplexOut::fromC($out);
    }

    /**
     * Measured `nk_from_permittivity(eps)`; inputs are eps.re and eps.im. C function: rm_materials_optical_nk_from_permittivity_u.
     */
    public static function nkFromPermittivityMeasured(Measured $epsRe, Measured $epsIm): MeasuredComplexOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $epsReC = Internal::measured($ffi, 'RmMeasured', $epsRe);
        $epsImC = Internal::measured($ffi, 'RmMeasured', $epsIm);
        $out = $ffi->new('RmMeasuredComplexOut');
        Internal::check($ffi->rm_materials_optical_nk_from_permittivity_u($epsReC, $epsImC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredComplexOut::fromC($out);
    }

    /**
     * Measured `nk_from_permittivity(eps)`; inputs are eps.re and eps.im. C function: rm_materials_optical_nk_from_permittivity_f32_u.
     */
    public static function nkFromPermittivityF32Measured(Measured $epsRe, Measured $epsIm): MeasuredComplexOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $epsReC = Internal::measured($ffi, 'RmMeasured_f32', $epsRe);
        $epsImC = Internal::measured($ffi, 'RmMeasured_f32', $epsIm);
        $out = $ffi->new('RmMeasuredComplexOut_f32');
        Internal::check($ffi->rm_materials_optical_nk_from_permittivity_f32_u($epsReC, $epsImC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredComplexOut::fromC($out);
    }

    /**
     * Measured `drude(omega, eps_inf, omega_p, gamma)`. C function: rm_materials_optical_drude_u.
     */
    public static function drudeMeasured(Measured $omega, Measured $epsInf, Measured $omegaP, Measured $gamma): MeasuredComplexOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $omegaC = Internal::measured($ffi, 'RmMeasured', $omega);
        $epsInfC = Internal::measured($ffi, 'RmMeasured', $epsInf);
        $omegaPC = Internal::measured($ffi, 'RmMeasured', $omegaP);
        $gammaC = Internal::measured($ffi, 'RmMeasured', $gamma);
        $out = $ffi->new('RmMeasuredComplexOut');
        Internal::check($ffi->rm_materials_optical_drude_u($omegaC, $epsInfC, $omegaPC, $gammaC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredComplexOut::fromC($out);
    }

    /**
     * Measured `drude(omega, eps_inf, omega_p, gamma)`. C function: rm_materials_optical_drude_f32_u.
     */
    public static function drudeF32Measured(Measured $omega, Measured $epsInf, Measured $omegaP, Measured $gamma): MeasuredComplexOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $omegaC = Internal::measured($ffi, 'RmMeasured_f32', $omega);
        $epsInfC = Internal::measured($ffi, 'RmMeasured_f32', $epsInf);
        $omegaPC = Internal::measured($ffi, 'RmMeasured_f32', $omegaP);
        $gammaC = Internal::measured($ffi, 'RmMeasured_f32', $gamma);
        $out = $ffi->new('RmMeasuredComplexOut_f32');
        Internal::check($ffi->rm_materials_optical_drude_f32_u($omegaC, $epsInfC, $omegaPC, $gammaC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredComplexOut::fromC($out);
    }

    /**
     * Measured `tauc_lorentz(energy, eps_inf, a, e0, c, eg)`. C function: rm_materials_optical_tauc_lorentz_u.
     */
    public static function taucLorentzMeasured(Measured $energy, Measured $epsInf, Measured $a, Measured $e0, Measured $c, Measured $eg): MeasuredComplexOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $energyC = Internal::measured($ffi, 'RmMeasured', $energy);
        $epsInfC = Internal::measured($ffi, 'RmMeasured', $epsInf);
        $aC = Internal::measured($ffi, 'RmMeasured', $a);
        $e0C = Internal::measured($ffi, 'RmMeasured', $e0);
        $cC = Internal::measured($ffi, 'RmMeasured', $c);
        $egC = Internal::measured($ffi, 'RmMeasured', $eg);
        $out = $ffi->new('RmMeasuredComplexOut');
        Internal::check($ffi->rm_materials_optical_tauc_lorentz_u($energyC, $epsInfC, $aC, $e0C, $cC, $egC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredComplexOut::fromC($out);
    }

    /**
     * Measured `tauc_lorentz(energy, eps_inf, a, e0, c, eg)`. C function: rm_materials_optical_tauc_lorentz_f32_u.
     */
    public static function taucLorentzF32Measured(Measured $energy, Measured $epsInf, Measured $a, Measured $e0, Measured $c, Measured $eg): MeasuredComplexOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $energyC = Internal::measured($ffi, 'RmMeasured_f32', $energy);
        $epsInfC = Internal::measured($ffi, 'RmMeasured_f32', $epsInf);
        $aC = Internal::measured($ffi, 'RmMeasured_f32', $a);
        $e0C = Internal::measured($ffi, 'RmMeasured_f32', $e0);
        $cC = Internal::measured($ffi, 'RmMeasured_f32', $c);
        $egC = Internal::measured($ffi, 'RmMeasured_f32', $eg);
        $out = $ffi->new('RmMeasuredComplexOut_f32');
        Internal::check($ffi->rm_materials_optical_tauc_lorentz_f32_u($energyC, $epsInfC, $aC, $e0C, $cC, $egC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredComplexOut::fromC($out);
    }

    /**
     * Measured `conrady(lambda, a, b, c)`. C function: rm_materials_optical_conrady_u.
     */
    public static function conradyMeasured(Measured $lambda, Measured $a, Measured $b, Measured $c): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $lambdaC = Internal::measured($ffi, 'RmMeasured', $lambda);
        $aC = Internal::measured($ffi, 'RmMeasured', $a);
        $bC = Internal::measured($ffi, 'RmMeasured', $b);
        $cC = Internal::measured($ffi, 'RmMeasured', $c);
        $out = $ffi->new('RmMeasuredOut');
        Internal::check($ffi->rm_materials_optical_conrady_u($lambdaC, $aC, $bC, $cC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `conrady(lambda, a, b, c)`. C function: rm_materials_optical_conrady_f32_u.
     */
    public static function conradyF32Measured(Measured $lambda, Measured $a, Measured $b, Measured $c): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $lambdaC = Internal::measured($ffi, 'RmMeasured_f32', $lambda);
        $aC = Internal::measured($ffi, 'RmMeasured_f32', $a);
        $bC = Internal::measured($ffi, 'RmMeasured_f32', $b);
        $cC = Internal::measured($ffi, 'RmMeasured_f32', $c);
        $out = $ffi->new('RmMeasuredOut_f32');
        Internal::check($ffi->rm_materials_optical_conrady_f32_u($lambdaC, $aC, $bC, $cC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `conrady_derivatives(lambda, a, b, c)`; fields n, dn, d2n. C function: rm_materials_optical_conrady_derivatives_u.
     */
    public static function conradyDerivativesMeasured(Measured $lambda, Measured $a, Measured $b, Measured $c): MeasuredDerivativesOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $lambdaC = Internal::measured($ffi, 'RmMeasured', $lambda);
        $aC = Internal::measured($ffi, 'RmMeasured', $a);
        $bC = Internal::measured($ffi, 'RmMeasured', $b);
        $cC = Internal::measured($ffi, 'RmMeasured', $c);
        $out = $ffi->new('RmMeasuredDerivativesOut');
        Internal::check($ffi->rm_materials_optical_conrady_derivatives_u($lambdaC, $aC, $bC, $cC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredDerivativesOut::fromC($out);
    }

    /**
     * Measured `conrady_derivatives(lambda, a, b, c)`; fields n, dn, d2n. C function: rm_materials_optical_conrady_derivatives_f32_u.
     */
    public static function conradyDerivativesF32Measured(Measured $lambda, Measured $a, Measured $b, Measured $c): MeasuredDerivativesOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $lambdaC = Internal::measured($ffi, 'RmMeasured_f32', $lambda);
        $aC = Internal::measured($ffi, 'RmMeasured_f32', $a);
        $bC = Internal::measured($ffi, 'RmMeasured_f32', $b);
        $cC = Internal::measured($ffi, 'RmMeasured_f32', $c);
        $out = $ffi->new('RmMeasuredDerivativesOut_f32');
        Internal::check($ffi->rm_materials_optical_conrady_derivatives_f32_u($lambdaC, $aC, $bC, $cC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredDerivativesOut::fromC($out);
    }

    /**
     * Measured `group_index(lambda, n, dn_dlambda)`. C function: rm_materials_optical_group_index_u.
     */
    public static function groupIndexMeasured(Measured $lambda, Measured $n, Measured $dnDlambda): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $lambdaC = Internal::measured($ffi, 'RmMeasured', $lambda);
        $nC = Internal::measured($ffi, 'RmMeasured', $n);
        $dnDlambdaC = Internal::measured($ffi, 'RmMeasured', $dnDlambda);
        $out = $ffi->new('RmMeasuredOut');
        Internal::check($ffi->rm_materials_optical_group_index_u($lambdaC, $nC, $dnDlambdaC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `group_index(lambda, n, dn_dlambda)`. C function: rm_materials_optical_group_index_f32_u.
     */
    public static function groupIndexF32Measured(Measured $lambda, Measured $n, Measured $dnDlambda): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $lambdaC = Internal::measured($ffi, 'RmMeasured_f32', $lambda);
        $nC = Internal::measured($ffi, 'RmMeasured_f32', $n);
        $dnDlambdaC = Internal::measured($ffi, 'RmMeasured_f32', $dnDlambda);
        $out = $ffi->new('RmMeasuredOut_f32');
        Internal::check($ffi->rm_materials_optical_group_index_f32_u($lambdaC, $nC, $dnDlambdaC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `group_velocity_dispersion(lambda, d2n_dlambda2)`. C function: rm_materials_optical_group_velocity_dispersion_u.
     */
    public static function groupVelocityDispersionMeasured(Measured $lambda, Measured $d2nDlambda2): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $lambdaC = Internal::measured($ffi, 'RmMeasured', $lambda);
        $d2nDlambda2C = Internal::measured($ffi, 'RmMeasured', $d2nDlambda2);
        $out = $ffi->new('RmMeasuredOut');
        Internal::check($ffi->rm_materials_optical_group_velocity_dispersion_u($lambdaC, $d2nDlambda2C, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `group_velocity_dispersion(lambda, d2n_dlambda2)`. C function: rm_materials_optical_group_velocity_dispersion_f32_u.
     */
    public static function groupVelocityDispersionF32Measured(Measured $lambda, Measured $d2nDlambda2): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $lambdaC = Internal::measured($ffi, 'RmMeasured_f32', $lambda);
        $d2nDlambda2C = Internal::measured($ffi, 'RmMeasured_f32', $d2nDlambda2);
        $out = $ffi->new('RmMeasuredOut_f32');
        Internal::check($ffi->rm_materials_optical_group_velocity_dispersion_f32_u($lambdaC, $d2nDlambda2C, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `dispersion_parameter(lambda, d2n_dlambda2)`. C function: rm_materials_optical_dispersion_parameter_u.
     */
    public static function dispersionParameterMeasured(Measured $lambda, Measured $d2nDlambda2): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $lambdaC = Internal::measured($ffi, 'RmMeasured', $lambda);
        $d2nDlambda2C = Internal::measured($ffi, 'RmMeasured', $d2nDlambda2);
        $out = $ffi->new('RmMeasuredOut');
        Internal::check($ffi->rm_materials_optical_dispersion_parameter_u($lambdaC, $d2nDlambda2C, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `dispersion_parameter(lambda, d2n_dlambda2)`. C function: rm_materials_optical_dispersion_parameter_f32_u.
     */
    public static function dispersionParameterF32Measured(Measured $lambda, Measured $d2nDlambda2): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $lambdaC = Internal::measured($ffi, 'RmMeasured_f32', $lambda);
        $d2nDlambda2C = Internal::measured($ffi, 'RmMeasured_f32', $d2nDlambda2);
        $out = $ffi->new('RmMeasuredOut_f32');
        Internal::check($ffi->rm_materials_optical_dispersion_parameter_f32_u($lambdaC, $d2nDlambda2C, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `abbe_number(n_d, n_f, n_c)`. C function: rm_materials_optical_abbe_number_u.
     */
    public static function abbeNumberMeasured(Measured $nD, Measured $nF, Measured $nC): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $nDC = Internal::measured($ffi, 'RmMeasured', $nD);
        $nFC = Internal::measured($ffi, 'RmMeasured', $nF);
        $nCC = Internal::measured($ffi, 'RmMeasured', $nC);
        $out = $ffi->new('RmMeasuredOut');
        Internal::check($ffi->rm_materials_optical_abbe_number_u($nDC, $nFC, $nCC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `abbe_number(n_d, n_f, n_c)`. C function: rm_materials_optical_abbe_number_f32_u.
     */
    public static function abbeNumberF32Measured(Measured $nD, Measured $nF, Measured $nC): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        $nDC = Internal::measured($ffi, 'RmMeasured_f32', $nD);
        $nFC = Internal::measured($ffi, 'RmMeasured_f32', $nF);
        $nCC = Internal::measured($ffi, 'RmMeasured_f32', $nC);
        $out = $ffi->new('RmMeasuredOut_f32');
        Internal::check($ffi->rm_materials_optical_abbe_number_f32_u($nDC, $nFC, $nCC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `refractive_index(material, lambda_um)`; the material comes first. C function: rm_materials_optical_refractive_index_u.
     */
    public static function refractiveIndexMeasured(Material $material, Measured $lambdaUm): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        [$materialC, $materialKeep] = Internal::materialIn($ffi, $material);
        $lambdaUmC = Internal::measured($ffi, 'RmMeasured', $lambdaUm);
        $out = $ffi->new('RmMeasuredOut');
        Internal::check($ffi->rm_materials_optical_refractive_index_u(FFI::addr($materialC), $lambdaUmC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }

    /**
     * Measured `refractive_index(material, lambda_um)`; the material comes first. C function: rm_materials_optical_refractive_index_f32_u.
     */
    public static function refractiveIndexF32Measured(Material $material, Measured $lambdaUm): MeasuredOut
    {
        $ffi = Internal::ffi();
        $detail = Internal::detail($ffi);
        [$materialC, $materialKeep] = Internal::materialIn($ffi, $material);
        $lambdaUmC = Internal::measured($ffi, 'RmMeasured_f32', $lambdaUm);
        $out = $ffi->new('RmMeasuredOut_f32');
        Internal::check($ffi->rm_materials_optical_refractive_index_f32_u(FFI::addr($materialC), $lambdaUmC, FFI::addr($out), FFI::addr($detail)), $detail);
        return MeasuredOut::fromC($out);
    }
}
