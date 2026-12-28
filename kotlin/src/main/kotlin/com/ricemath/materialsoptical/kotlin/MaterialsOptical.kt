// DO NOT EDIT. Written by tools/gen_kotlin.py from the Java sources.
package com.ricemath.materialsoptical.kotlin

import com.ricemath.materialsoptical.MaterialsOptical as J
import com.ricemath.materialsoptical.OpticalException

/** Optical materials and conversions. Each function calls the Java class `MaterialsOptical`. */
object MaterialsOptical {
    /**
     * Brendel-Bormann permittivity; all frequencies use one common unit.
     * @param omega omega (flat rows for arrays)
     * @param omegaP omegaP (flat rows for arrays)
     * @param f0 f0 (flat rows for arrays)
     * @param gamma0 gamma0 (flat rows for arrays)
     * @param oscillators oscillators (flat rows for arrays)
     * @return Complex result
     *
     * C function: `rm_materialsoptical_brendel_bormann`
     */
    fun brendelBormann(omega: Double, omegaP: Double, f0: Double, gamma0: Double, oscillators: DoubleArray): Complex = J.brendelBormann(omega, omegaP, f0, gamma0, oscillators)

    /**
     * Brendel-Bormann permittivity; all frequencies use one common unit.
     * @param omega omega (flat rows for arrays)
     * @param omegaP omegaP (flat rows for arrays)
     * @param f0 f0 (flat rows for arrays)
     * @param gamma0 gamma0 (flat rows for arrays)
     * @param oscillators oscillators (flat rows for arrays)
     * @return Complex32 result
     *
     * C function: `rm_materialsoptical_brendel_bormann_f32`
     */
    fun brendelBormann(omega: Float, omegaP: Float, f0: Float, gamma0: Float, oscillators: FloatArray): Complex32 = J.brendelBormann(omega, omegaP, f0, gamma0, oscillators)

    /**
     * Cauchy index with power terms `[coefficient, power]`.
     * @param lambda lambda (flat rows for arrays)
     * @param a a (flat rows for arrays)
     * @param terms terms (flat rows for arrays)
     * @return double result
     *
     * C function: `rm_materialsoptical_cauchy`
     */
    fun cauchy(lambda: Double, a: Double, terms: DoubleArray): Double = J.cauchy(lambda, a, terms)

    /**
     * Cauchy index with power terms `[coefficient, power]`.
     * @param lambda lambda (flat rows for arrays)
     * @param a a (flat rows for arrays)
     * @param terms terms (flat rows for arrays)
     * @return float result
     *
     * C function: `rm_materialsoptical_cauchy_f32`
     */
    fun cauchy(lambda: Float, a: Float, terms: FloatArray): Float = J.cauchy(lambda, a, terms)

    /**
     * Conrady index.
     * @param lambda lambda (flat rows for arrays)
     * @param a a (flat rows for arrays)
     * @param b b (flat rows for arrays)
     * @param c c (flat rows for arrays)
     * @return double result
     *
     * C function: `rm_materialsoptical_conrady`
     */
    fun conrady(lambda: Double, a: Double, b: Double, c: Double): Double = J.conrady(lambda, a, b, c)

    /**
     * Conrady index.
     * @param lambda lambda (flat rows for arrays)
     * @param a a (flat rows for arrays)
     * @param b b (flat rows for arrays)
     * @param c c (flat rows for arrays)
     * @return float result
     *
     * C function: `rm_materialsoptical_conrady_f32`
     */
    fun conrady(lambda: Float, a: Float, b: Float, c: Float): Float = J.conrady(lambda, a, b, c)

    /**
     * Herzberger index from six coefficients.
     * @param lambda lambda (flat rows for arrays)
     * @param c c (flat rows for arrays)
     * @return double result
     *
     * C function: `rm_materialsoptical_herzberger`
     */
    fun herzberger(lambda: Double, c: DoubleArray): Double = J.herzberger(lambda, c)

    /**
     * Herzberger index from six coefficients.
     * @param lambda lambda (flat rows for arrays)
     * @param c c (flat rows for arrays)
     * @return float result
     *
     * C function: `rm_materialsoptical_herzberger_f32`
     */
    fun herzberger(lambda: Float, c: FloatArray): Float = J.herzberger(lambda, c)

    /**
     * Cauchy index and wavelength derivatives `[n, dn, d2n]`.
     * @param lambda lambda (flat rows for arrays)
     * @param a a (flat rows for arrays)
     * @param terms terms (flat rows for arrays)
     * @return Derivatives result
     *
     * C function: `rm_materialsoptical_cauchy_derivatives`
     */
    fun cauchyDerivatives(lambda: Double, a: Double, terms: DoubleArray): Derivatives = J.cauchyDerivatives(lambda, a, terms)

    /**
     * Cauchy index and wavelength derivatives `[n, dn, d2n]`.
     * @param lambda lambda (flat rows for arrays)
     * @param a a (flat rows for arrays)
     * @param terms terms (flat rows for arrays)
     * @return Derivatives32 result
     *
     * C function: `rm_materialsoptical_cauchy_derivatives_f32`
     */
    fun cauchyDerivatives(lambda: Float, a: Float, terms: FloatArray): Derivatives32 = J.cauchyDerivatives(lambda, a, terms)

    /**
     * Conrady index and wavelength derivatives `[n, dn, d2n]`.
     * @param lambda lambda (flat rows for arrays)
     * @param a a (flat rows for arrays)
     * @param b b (flat rows for arrays)
     * @param c c (flat rows for arrays)
     * @return Derivatives result
     *
     * C function: `rm_materialsoptical_conrady_derivatives`
     */
    fun conradyDerivatives(lambda: Double, a: Double, b: Double, c: Double): Derivatives = J.conradyDerivatives(lambda, a, b, c)

    /**
     * Conrady index and wavelength derivatives `[n, dn, d2n]`.
     * @param lambda lambda (flat rows for arrays)
     * @param a a (flat rows for arrays)
     * @param b b (flat rows for arrays)
     * @param c c (flat rows for arrays)
     * @return Derivatives32 result
     *
     * C function: `rm_materialsoptical_conrady_derivatives_f32`
     */
    fun conradyDerivatives(lambda: Float, a: Float, b: Float, c: Float): Derivatives32 = J.conradyDerivatives(lambda, a, b, c)

    /**
     * Herzberger index and wavelength derivatives `[n, dn, d2n]`.
     * @param lambda lambda (flat rows for arrays)
     * @param c c (flat rows for arrays)
     * @return Derivatives result
     *
     * C function: `rm_materialsoptical_herzberger_derivatives`
     */
    fun herzbergerDerivatives(lambda: Double, c: DoubleArray): Derivatives = J.herzbergerDerivatives(lambda, c)

    /**
     * Herzberger index and wavelength derivatives `[n, dn, d2n]`.
     * @param lambda lambda (flat rows for arrays)
     * @param c c (flat rows for arrays)
     * @return Derivatives32 result
     *
     * C function: `rm_materialsoptical_herzberger_derivatives_f32`
     */
    fun herzbergerDerivatives(lambda: Float, c: FloatArray): Derivatives32 = J.herzbergerDerivatives(lambda, c)

    /**
     * Group index.
     * @param lambda lambda (flat rows for arrays)
     * @param n n (flat rows for arrays)
     * @param dnDlambda dnDlambda (flat rows for arrays)
     * @return double result
     *
     * C function: `rm_materialsoptical_group_index`
     */
    fun groupIndex(lambda: Double, n: Double, dnDlambda: Double): Double = J.groupIndex(lambda, n, dnDlambda)

    /**
     * Group index.
     * @param lambda lambda (flat rows for arrays)
     * @param n n (flat rows for arrays)
     * @param dnDlambda dnDlambda (flat rows for arrays)
     * @return float result
     *
     * C function: `rm_materialsoptical_group_index_f32`
     */
    fun groupIndex(lambda: Float, n: Float, dnDlambda: Float): Float = J.groupIndex(lambda, n, dnDlambda)

    /**
     * Group velocity dispersion.
     * @param lambda lambda (flat rows for arrays)
     * @param d2nDlambda2 d2nDlambda2 (flat rows for arrays)
     * @return double result
     *
     * C function: `rm_materialsoptical_group_velocity_dispersion`
     */
    fun groupVelocityDispersion(lambda: Double, d2nDlambda2: Double): Double = J.groupVelocityDispersion(lambda, d2nDlambda2)

    /**
     * Group velocity dispersion.
     * @param lambda lambda (flat rows for arrays)
     * @param d2nDlambda2 d2nDlambda2 (flat rows for arrays)
     * @return float result
     *
     * C function: `rm_materialsoptical_group_velocity_dispersion_f32`
     */
    fun groupVelocityDispersion(lambda: Float, d2nDlambda2: Float): Float = J.groupVelocityDispersion(lambda, d2nDlambda2)

    /**
     * Dispersion parameter.
     * @param lambda lambda (flat rows for arrays)
     * @param d2nDlambda2 d2nDlambda2 (flat rows for arrays)
     * @return double result
     *
     * C function: `rm_materialsoptical_dispersion_parameter`
     */
    fun dispersionParameter(lambda: Double, d2nDlambda2: Double): Double = J.dispersionParameter(lambda, d2nDlambda2)

    /**
     * Dispersion parameter.
     * @param lambda lambda (flat rows for arrays)
     * @param d2nDlambda2 d2nDlambda2 (flat rows for arrays)
     * @return float result
     *
     * C function: `rm_materialsoptical_dispersion_parameter_f32`
     */
    fun dispersionParameter(lambda: Float, d2nDlambda2: Float): Float = J.dispersionParameter(lambda, d2nDlambda2)

    /**
     * Abbe number.
     * @param nD nD (flat rows for arrays)
     * @param nF nF (flat rows for arrays)
     * @param nC nC (flat rows for arrays)
     * @return double result
     *
     * C function: `rm_materialsoptical_abbe_number`
     */
    fun abbeNumber(nD: Double, nF: Double, nC: Double): Double = J.abbeNumber(nD, nF, nC)

    /**
     * Abbe number.
     * @param nD nD (flat rows for arrays)
     * @param nF nF (flat rows for arrays)
     * @param nC nC (flat rows for arrays)
     * @return float result
     *
     * C function: `rm_materialsoptical_abbe_number_f32`
     */
    fun abbeNumber(nD: Float, nF: Float, nC: Float): Float = J.abbeNumber(nD, nF, nC)

    /**
     * Gas refractivity form with terms `[b, c]`.
     * @param lambda lambda (flat rows for arrays)
     * @param a a (flat rows for arrays)
     * @param terms terms (flat rows for arrays)
     * @return double result
     *
     * C function: `rm_materialsoptical_gas`
     */
    fun gas(lambda: Double, a: Double, terms: DoubleArray): Double = J.gas(lambda, a, terms)

    /**
     * Gas refractivity form with terms `[b, c]`.
     * @param lambda lambda (flat rows for arrays)
     * @param a a (flat rows for arrays)
     * @param terms terms (flat rows for arrays)
     * @return float result
     *
     * C function: `rm_materialsoptical_gas_f32`
     */
    fun gas(lambda: Float, a: Float, terms: FloatArray): Float = J.gas(lambda, a, terms)

    /**
     * Retro form with four coefficients.
     * @param lambda lambda (flat rows for arrays)
     * @param c c (flat rows for arrays)
     * @return double result
     *
     * C function: `rm_materialsoptical_retro`
     */
    fun retro(lambda: Double, c: DoubleArray): Double = J.retro(lambda, c)

    /**
     * Retro form with four coefficients.
     * @param lambda lambda (flat rows for arrays)
     * @param c c (flat rows for arrays)
     * @return float result
     *
     * C function: `rm_materialsoptical_retro_f32`
     */
    fun retro(lambda: Float, c: FloatArray): Float = J.retro(lambda, c)

    /**
     * Exotic form with six coefficients.
     * @param lambda lambda (flat rows for arrays)
     * @param c c (flat rows for arrays)
     * @return double result
     *
     * C function: `rm_materialsoptical_exotic`
     */
    fun exotic(lambda: Double, c: DoubleArray): Double = J.exotic(lambda, c)

    /**
     * Exotic form with six coefficients.
     * @param lambda lambda (flat rows for arrays)
     * @param c c (flat rows for arrays)
     * @return float result
     *
     * C function: `rm_materialsoptical_exotic_f32`
     */
    fun exotic(lambda: Float, c: FloatArray): Float = J.exotic(lambda, c)

    /**
     * Gas form and wavelength derivatives `[n, dn, d2n]`.
     * @param lambda lambda (flat rows for arrays)
     * @param a a (flat rows for arrays)
     * @param terms terms (flat rows for arrays)
     * @return Derivatives result
     *
     * C function: `rm_materialsoptical_gas_derivatives`
     */
    fun gasDerivatives(lambda: Double, a: Double, terms: DoubleArray): Derivatives = J.gasDerivatives(lambda, a, terms)

    /**
     * Gas form and wavelength derivatives `[n, dn, d2n]`.
     * @param lambda lambda (flat rows for arrays)
     * @param a a (flat rows for arrays)
     * @param terms terms (flat rows for arrays)
     * @return Derivatives32 result
     *
     * C function: `rm_materialsoptical_gas_derivatives_f32`
     */
    fun gasDerivatives(lambda: Float, a: Float, terms: FloatArray): Derivatives32 = J.gasDerivatives(lambda, a, terms)

    /**
     * Retro form and wavelength derivatives `[n, dn, d2n]`.
     * @param lambda lambda (flat rows for arrays)
     * @param c c (flat rows for arrays)
     * @return Derivatives result
     *
     * C function: `rm_materialsoptical_retro_derivatives`
     */
    fun retroDerivatives(lambda: Double, c: DoubleArray): Derivatives = J.retroDerivatives(lambda, c)

    /**
     * Retro form and wavelength derivatives `[n, dn, d2n]`.
     * @param lambda lambda (flat rows for arrays)
     * @param c c (flat rows for arrays)
     * @return Derivatives32 result
     *
     * C function: `rm_materialsoptical_retro_derivatives_f32`
     */
    fun retroDerivatives(lambda: Float, c: FloatArray): Derivatives32 = J.retroDerivatives(lambda, c)

    /**
     * Exotic form and wavelength derivatives `[n, dn, d2n]`.
     * @param lambda lambda (flat rows for arrays)
     * @param c c (flat rows for arrays)
     * @return Derivatives result
     *
     * C function: `rm_materialsoptical_exotic_derivatives`
     */
    fun exoticDerivatives(lambda: Double, c: DoubleArray): Derivatives = J.exoticDerivatives(lambda, c)

    /**
     * Exotic form and wavelength derivatives `[n, dn, d2n]`.
     * @param lambda lambda (flat rows for arrays)
     * @param c c (flat rows for arrays)
     * @return Derivatives32 result
     *
     * C function: `rm_materialsoptical_exotic_derivatives_f32`
     */
    fun exoticDerivatives(lambda: Float, c: FloatArray): Derivatives32 = J.exoticDerivatives(lambda, c)

    /**
     * Parse the first formula from UTF-8 bytes; references borrow text.
     * @param text text (flat rows for arrays)
     * @return FormulaEntry result
     *
     * C function: `rm_materialsoptical_parse_formula`
     */
    fun parseFormula(text: String): FormulaEntry = J.parseFormula(text)

    /**
     * Parse the first formula from UTF-8 bytes; references borrow text.
     * @param text text (flat rows for arrays)
     * @return FormulaEntry32 result
     *
     * C function: `rm_materialsoptical_parse_formula_f32`
     */
    fun parseFormulaF32(text: String): FormulaEntry32 = J.parseFormulaF32(text)

    /**
     * Parse UTF-8 table bytes into caller rows and write their count.
     * @param text text (flat rows for arrays)
     * @param capacity capacity (flat rows for arrays)
     * @return double[] result
     *
     * C function: `rm_materialsoptical_parse_tabulated`
     */
    fun parseTabulated(text: String, capacity: Int): DoubleArray = J.parseTabulated(text, capacity)

    /**
     * Parse UTF-8 table bytes into caller rows and write their count.
     * @param text text (flat rows for arrays)
     * @param capacity capacity (flat rows for arrays)
     * @return float[] result
     *
     * C function: `rm_materialsoptical_parse_tabulated_f32`
     */
    fun parseTabulatedF32(text: String, capacity: Int): FloatArray = J.parseTabulatedF32(text, capacity)

    /**
     * Refractive index n + i k from permittivity.
     * @param eps eps (flat rows for arrays)
     * @return Complex result
     *
     * C function: `rm_materialsoptical_nk_from_permittivity`
     */
    fun nkFromPermittivity(eps: Complex): Complex = J.nkFromPermittivity(eps)

    /**
     * Refractive index n + i k from permittivity.
     * @param eps eps (flat rows for arrays)
     * @return Complex32 result
     *
     * C function: `rm_materialsoptical_nk_from_permittivity_f32`
     */
    fun nkFromPermittivity(eps: Complex32): Complex32 = J.nkFromPermittivity(eps)

    /**
     * Permittivity from n and k.
     * @param n n (flat rows for arrays)
     * @param k k (flat rows for arrays)
     * @return Complex result
     *
     * C function: `rm_materialsoptical_permittivity_from_nk`
     */
    fun permittivityFromNk(n: Double, k: Double): Complex = J.permittivityFromNk(n, k)

    /**
     * Permittivity from n and k.
     * @param n n (flat rows for arrays)
     * @param k k (flat rows for arrays)
     * @return Complex32 result
     *
     * C function: `rm_materialsoptical_permittivity_from_nk_f32`
     */
    fun permittivityFromNk(n: Float, k: Float): Complex32 = J.permittivityFromNk(n, k)

    /**
     * Absorption coefficient in inverse wavelength units.
     * @param k k (flat rows for arrays)
     * @param lambda lambda (flat rows for arrays)
     * @return double result
     *
     * C function: `rm_materialsoptical_absorption_coefficient`
     */
    fun absorptionCoefficient(k: Double, lambda: Double): Double = J.absorptionCoefficient(k, lambda)

    /**
     * Absorption coefficient in inverse wavelength units.
     * @param k k (flat rows for arrays)
     * @param lambda lambda (flat rows for arrays)
     * @return float result
     *
     * C function: `rm_materialsoptical_absorption_coefficient_f32`
     */
    fun absorptionCoefficient(k: Float, lambda: Float): Float = J.absorptionCoefficient(k, lambda)

    /**
     * Photon energy in eV from wavelength in um.
     * @param lambdaUm lambdaUm (flat rows for arrays)
     * @return double result
     *
     * C function: `rm_materialsoptical_photon_energy_ev`
     */
    fun photonEnergyEv(lambdaUm: Double): Double = J.photonEnergyEv(lambdaUm)

    /**
     * Photon energy in eV from wavelength in um.
     * @param lambdaUm lambdaUm (flat rows for arrays)
     * @return float result
     *
     * C function: `rm_materialsoptical_photon_energy_ev_f32`
     */
    fun photonEnergyEv(lambdaUm: Float): Float = J.photonEnergyEv(lambdaUm)

    /**
     * Wavelength in um from photon energy in eV.
     * @param energyEv energyEv (flat rows for arrays)
     * @return double result
     *
     * C function: `rm_materialsoptical_wavelength_um`
     */
    fun wavelengthUm(energyEv: Double): Double = J.wavelengthUm(energyEv)

    /**
     * Wavelength in um from photon energy in eV.
     * @param energyEv energyEv (flat rows for arrays)
     * @return float result
     *
     * C function: `rm_materialsoptical_wavelength_um_f32`
     */
    fun wavelengthUm(energyEv: Float): Float = J.wavelengthUm(energyEv)

    /**
     * Extinction coefficient from absorption and wavelength.
     * @param alpha alpha (flat rows for arrays)
     * @param lambda lambda (flat rows for arrays)
     * @return double result
     *
     * C function: `rm_materialsoptical_extinction_coefficient`
     */
    fun extinctionCoefficient(alpha: Double, lambda: Double): Double = J.extinctionCoefficient(alpha, lambda)

    /**
     * Extinction coefficient from absorption and wavelength.
     * @param alpha alpha (flat rows for arrays)
     * @param lambda lambda (flat rows for arrays)
     * @return float result
     *
     * C function: `rm_materialsoptical_extinction_coefficient_f32`
     */
    fun extinctionCoefficient(alpha: Float, lambda: Float): Float = J.extinctionCoefficient(alpha, lambda)

    /**
     * Wavenumber per cm from wavelength in um.
     * @param lambdaUm lambdaUm (flat rows for arrays)
     * @return double result
     *
     * C function: `rm_materialsoptical_wavenumber_per_cm`
     */
    fun wavenumberPerCm(lambdaUm: Double): Double = J.wavenumberPerCm(lambdaUm)

    /**
     * Wavenumber per cm from wavelength in um.
     * @param lambdaUm lambdaUm (flat rows for arrays)
     * @return float result
     *
     * C function: `rm_materialsoptical_wavenumber_per_cm_f32`
     */
    fun wavenumberPerCm(lambdaUm: Float): Float = J.wavenumberPerCm(lambdaUm)

    /**
     * Wavelength in um from wavenumber per cm.
     * @param wavenumberPerCm wavenumberPerCm (flat rows for arrays)
     * @return double result
     *
     * C function: `rm_materialsoptical_wavelength_from_wavenumber_um`
     */
    fun wavelengthFromWavenumberUm(wavenumberPerCm: Double): Double = J.wavelengthFromWavenumberUm(wavenumberPerCm)

    /**
     * Wavelength in um from wavenumber per cm.
     * @param wavenumberPerCm wavenumberPerCm (flat rows for arrays)
     * @return float result
     *
     * C function: `rm_materialsoptical_wavelength_from_wavenumber_um_f32`
     */
    fun wavelengthFromWavenumberUm(wavenumberPerCm: Float): Float = J.wavelengthFromWavenumberUm(wavenumberPerCm)

    /**
     * Frequency in THz from wavelength in um.
     * @param lambdaUm lambdaUm (flat rows for arrays)
     * @return double result
     *
     * C function: `rm_materialsoptical_frequency_thz`
     */
    fun frequencyThz(lambdaUm: Double): Double = J.frequencyThz(lambdaUm)

    /**
     * Frequency in THz from wavelength in um.
     * @param lambdaUm lambdaUm (flat rows for arrays)
     * @return float result
     *
     * C function: `rm_materialsoptical_frequency_thz_f32`
     */
    fun frequencyThz(lambdaUm: Float): Float = J.frequencyThz(lambdaUm)

    /**
     * Wavelength in um from frequency in THz.
     * @param frequencyThz frequencyThz (flat rows for arrays)
     * @return double result
     *
     * C function: `rm_materialsoptical_wavelength_from_frequency_um`
     */
    fun wavelengthFromFrequencyUm(frequencyThz: Double): Double = J.wavelengthFromFrequencyUm(frequencyThz)

    /**
     * Wavelength in um from frequency in THz.
     * @param frequencyThz frequencyThz (flat rows for arrays)
     * @return float result
     *
     * C function: `rm_materialsoptical_wavelength_from_frequency_um_f32`
     */
    fun wavelengthFromFrequencyUm(frequencyThz: Float): Float = J.wavelengthFromFrequencyUm(frequencyThz)

    /**
     * Drude permittivity.
     * @param omega omega (flat rows for arrays)
     * @param epsInf epsInf (flat rows for arrays)
     * @param omegaP omegaP (flat rows for arrays)
     * @param gamma gamma (flat rows for arrays)
     * @return Complex result
     *
     * C function: `rm_materialsoptical_drude`
     */
    fun drude(omega: Double, epsInf: Double, omegaP: Double, gamma: Double): Complex = J.drude(omega, epsInf, omegaP, gamma)

    /**
     * Drude permittivity.
     * @param omega omega (flat rows for arrays)
     * @param epsInf epsInf (flat rows for arrays)
     * @param omegaP omegaP (flat rows for arrays)
     * @param gamma gamma (flat rows for arrays)
     * @return Complex32 result
     *
     * C function: `rm_materialsoptical_drude_f32`
     */
    fun drude(omega: Float, epsInf: Float, omegaP: Float, gamma: Float): Complex32 = J.drude(omega, epsInf, omegaP, gamma)

    /**
     * Tauc-Lorentz permittivity.
     * @param energy energy (flat rows for arrays)
     * @param epsInf epsInf (flat rows for arrays)
     * @param a a (flat rows for arrays)
     * @param e0 e0 (flat rows for arrays)
     * @param c c (flat rows for arrays)
     * @param eg eg (flat rows for arrays)
     * @return Complex result
     *
     * C function: `rm_materialsoptical_tauc_lorentz`
     */
    fun taucLorentz(energy: Double, epsInf: Double, a: Double, e0: Double, c: Double, eg: Double): Complex = J.taucLorentz(energy, epsInf, a, e0, c, eg)

    /**
     * Tauc-Lorentz permittivity.
     * @param energy energy (flat rows for arrays)
     * @param epsInf epsInf (flat rows for arrays)
     * @param a a (flat rows for arrays)
     * @param e0 e0 (flat rows for arrays)
     * @param c c (flat rows for arrays)
     * @param eg eg (flat rows for arrays)
     * @return Complex32 result
     *
     * C function: `rm_materialsoptical_tauc_lorentz_f32`
     */
    fun taucLorentz(energy: Float, epsInf: Float, a: Float, e0: Float, c: Float, eg: Float): Complex32 = J.taucLorentz(energy, epsInf, a, e0, c, eg)

    /**
     * Oscillator permittivity with triples.
     * @param omega omega (flat rows for arrays)
     * @param epsInf epsInf (flat rows for arrays)
     * @param oscillators oscillators (flat rows for arrays)
     * @return Complex result
     *
     * C function: `rm_materialsoptical_lorentz`
     */
    fun lorentz(omega: Double, epsInf: Double, oscillators: DoubleArray): Complex = J.lorentz(omega, epsInf, oscillators)

    /**
     * Oscillator permittivity with triples.
     * @param omega omega (flat rows for arrays)
     * @param epsInf epsInf (flat rows for arrays)
     * @param oscillators oscillators (flat rows for arrays)
     * @return Complex32 result
     *
     * C function: `rm_materialsoptical_lorentz_f32`
     */
    fun lorentz(omega: Float, epsInf: Float, oscillators: FloatArray): Complex32 = J.lorentz(omega, epsInf, oscillators)

    /**
     * Oscillator permittivity with triples.
     * @param omega omega (flat rows for arrays)
     * @param omegaP omegaP (flat rows for arrays)
     * @param f0 f0 (flat rows for arrays)
     * @param gamma0 gamma0 (flat rows for arrays)
     * @param oscillators oscillators (flat rows for arrays)
     * @return Complex result
     *
     * C function: `rm_materialsoptical_drude_lorentz`
     */
    fun drudeLorentz(omega: Double, omegaP: Double, f0: Double, gamma0: Double, oscillators: DoubleArray): Complex = J.drudeLorentz(omega, omegaP, f0, gamma0, oscillators)

    /**
     * Oscillator permittivity with triples.
     * @param omega omega (flat rows for arrays)
     * @param omegaP omegaP (flat rows for arrays)
     * @param f0 f0 (flat rows for arrays)
     * @param gamma0 gamma0 (flat rows for arrays)
     * @param oscillators oscillators (flat rows for arrays)
     * @return Complex32 result
     *
     * C function: `rm_materialsoptical_drude_lorentz_f32`
     */
    fun drudeLorentz(omega: Float, omegaP: Float, f0: Float, gamma0: Float, oscillators: FloatArray): Complex32 = J.drudeLorentz(omega, omegaP, f0, gamma0, oscillators)

    /**
     * Index model; derivatives return `[n, dn, d2n]`.
     * @param lambda lambda (flat rows for arrays)
     * @param a a (flat rows for arrays)
     * @param terms terms (flat rows for arrays)
     * @return double result
     *
     * C function: `rm_materialsoptical_polynomial`
     */
    fun polynomial(lambda: Double, a: Double, terms: DoubleArray): Double = J.polynomial(lambda, a, terms)

    /**
     * Index model; derivatives return `[n, dn, d2n]`.
     * @param lambda lambda (flat rows for arrays)
     * @param a a (flat rows for arrays)
     * @param terms terms (flat rows for arrays)
     * @return float result
     *
     * C function: `rm_materialsoptical_polynomial_f32`
     */
    fun polynomial(lambda: Float, a: Float, terms: FloatArray): Float = J.polynomial(lambda, a, terms)

    /**
     * Index model; derivatives return `[n, dn, d2n]`.
     * @param lambda lambda (flat rows for arrays)
     * @param a a (flat rows for arrays)
     * @param terms terms (flat rows for arrays)
     * @return Derivatives result
     *
     * C function: `rm_materialsoptical_polynomial_derivatives`
     */
    fun polynomialDerivatives(lambda: Double, a: Double, terms: DoubleArray): Derivatives = J.polynomialDerivatives(lambda, a, terms)

    /**
     * Index model; derivatives return `[n, dn, d2n]`.
     * @param lambda lambda (flat rows for arrays)
     * @param a a (flat rows for arrays)
     * @param terms terms (flat rows for arrays)
     * @return Derivatives32 result
     *
     * C function: `rm_materialsoptical_polynomial_derivatives_f32`
     */
    fun polynomialDerivatives(lambda: Float, a: Float, terms: FloatArray): Derivatives32 = J.polynomialDerivatives(lambda, a, terms)

    /**
     * Index model; derivatives return `[n, dn, d2n]`.
     * @param lambda lambda (flat rows for arrays)
     * @param a a (flat rows for arrays)
     * @param terms terms (flat rows for arrays)
     * @return double result
     *
     * C function: `rm_materialsoptical_sellmeier`
     */
    fun sellmeier(lambda: Double, a: Double, terms: DoubleArray): Double = J.sellmeier(lambda, a, terms)

    /**
     * Index model; derivatives return `[n, dn, d2n]`.
     * @param lambda lambda (flat rows for arrays)
     * @param a a (flat rows for arrays)
     * @param terms terms (flat rows for arrays)
     * @return float result
     *
     * C function: `rm_materialsoptical_sellmeier_f32`
     */
    fun sellmeier(lambda: Float, a: Float, terms: FloatArray): Float = J.sellmeier(lambda, a, terms)

    /**
     * Index model; derivatives return `[n, dn, d2n]`.
     * @param lambda lambda (flat rows for arrays)
     * @param a a (flat rows for arrays)
     * @param terms terms (flat rows for arrays)
     * @return double result
     *
     * C function: `rm_materialsoptical_sellmeier2`
     */
    fun sellmeier2(lambda: Double, a: Double, terms: DoubleArray): Double = J.sellmeier2(lambda, a, terms)

    /**
     * Index model; derivatives return `[n, dn, d2n]`.
     * @param lambda lambda (flat rows for arrays)
     * @param a a (flat rows for arrays)
     * @param terms terms (flat rows for arrays)
     * @return float result
     *
     * C function: `rm_materialsoptical_sellmeier2_f32`
     */
    fun sellmeier2(lambda: Float, a: Float, terms: FloatArray): Float = J.sellmeier2(lambda, a, terms)

    /**
     * Index model; derivatives return `[n, dn, d2n]`.
     * @param lambda lambda (flat rows for arrays)
     * @param a a (flat rows for arrays)
     * @param terms terms (flat rows for arrays)
     * @return Derivatives result
     *
     * C function: `rm_materialsoptical_sellmeier_derivatives`
     */
    fun sellmeierDerivatives(lambda: Double, a: Double, terms: DoubleArray): Derivatives = J.sellmeierDerivatives(lambda, a, terms)

    /**
     * Index model; derivatives return `[n, dn, d2n]`.
     * @param lambda lambda (flat rows for arrays)
     * @param a a (flat rows for arrays)
     * @param terms terms (flat rows for arrays)
     * @return Derivatives32 result
     *
     * C function: `rm_materialsoptical_sellmeier_derivatives_f32`
     */
    fun sellmeierDerivatives(lambda: Float, a: Float, terms: FloatArray): Derivatives32 = J.sellmeierDerivatives(lambda, a, terms)

    /**
     * Formula 4 with 17 coefficients.
     * @param lambda lambda (flat rows for arrays)
     * @param c c (flat rows for arrays)
     * @return double result
     *
     * C function: `rm_materialsoptical_formula4`
     */
    fun formula4(lambda: Double, c: DoubleArray): Double = J.formula4(lambda, c)

    /**
     * Formula 4 with 17 coefficients.
     * @param lambda lambda (flat rows for arrays)
     * @param c c (flat rows for arrays)
     * @return float result
     *
     * C function: `rm_materialsoptical_formula4_f32`
     */
    fun formula4(lambda: Float, c: FloatArray): Float = J.formula4(lambda, c)

    /**
     * Formula 4 with 17 coefficients.
     * @param lambda lambda (flat rows for arrays)
     * @param c c (flat rows for arrays)
     * @return Derivatives result
     *
     * C function: `rm_materialsoptical_formula4_derivatives`
     */
    fun formula4Derivatives(lambda: Double, c: DoubleArray): Derivatives = J.formula4Derivatives(lambda, c)

    /**
     * Formula 4 with 17 coefficients.
     * @param lambda lambda (flat rows for arrays)
     * @param c c (flat rows for arrays)
     * @return Derivatives32 result
     *
     * C function: `rm_materialsoptical_formula4_derivatives_f32`
     */
    fun formula4Derivatives(lambda: Float, c: FloatArray): Derivatives32 = J.formula4Derivatives(lambda, c)

    /**
     * Evaluate a numbered formula.
     * @param formula formula (flat rows for arrays)
     * @param coefficients coefficients (flat rows for arrays)
     * @param lambda lambda (flat rows for arrays)
     * @return double result
     *
     * C function: `rm_materialsoptical_evaluate`
     */
    fun evaluate(formula: Int, coefficients: DoubleArray, lambda: Double): Double = J.evaluate(formula, coefficients, lambda)

    /**
     * Evaluate a numbered formula.
     * @param formula formula (flat rows for arrays)
     * @param coefficients coefficients (flat rows for arrays)
     * @param lambda lambda (flat rows for arrays)
     * @return float result
     *
     * C function: `rm_materialsoptical_evaluate_f32`
     */
    fun evaluate(formula: Int, coefficients: FloatArray, lambda: Float): Float = J.evaluate(formula, coefficients, lambda)

    /**
     * Look up a built-in material; absent records have present = 0.
     * @param index index (flat rows for arrays)
     * @return Material result (null when absent)
     *
     * C function: `rm_materialsoptical_material`
     */
    fun material(index: Long): Material? = J.material(index)

    /**
     * Look up a built-in material; absent records have present = 0.
     * @param index index (flat rows for arrays)
     * @return Material result (null when absent)
     *
     * C function: `rm_materialsoptical_material_f32`
     */
    fun materialF32(index: Long): Material? = J.materialF32(index)

    /**
     * Find a material by exact UTF-8 name; absent records have present = 0.
     * @param name name (flat rows for arrays)
     * @return Material result (null when absent)
     *
     * C function: `rm_materialsoptical_find`
     */
    fun find(name: String): Material? = J.find(name)

    /**
     * Find a material by exact UTF-8 name; absent records have present = 0.
     * @param name name (flat rows for arrays)
     * @return Material result (null when absent)
     *
     * C function: `rm_materialsoptical_find_f32`
     */
    fun findF32(name: String): Material? = J.findF32(name)

    /**
     * Evaluate a material record at a wavelength in micrometres.
     * @param material material (flat rows for arrays)
     * @param lambdaUm lambdaUm (flat rows for arrays)
     * @return double result
     *
     * C function: `rm_materialsoptical_refractive_index`
     */
    fun refractiveIndex(material: Material, lambdaUm: Double): Double = J.refractiveIndex(material, lambdaUm)

    /**
     * Evaluate a material record at a wavelength in micrometres.
     * @param material material (flat rows for arrays)
     * @param lambdaUm lambdaUm (flat rows for arrays)
     * @return float result
     *
     * C function: `rm_materialsoptical_refractive_index_f32`
     */
    fun refractiveIndex(material: Material, lambdaUm: Float): Float = J.refractiveIndex(material, lambdaUm)

    /**
     * Interpolate wavelength, n, k triples.
     * @param lambda lambda (flat rows for arrays)
     * @param table table (flat rows for arrays)
     * @return Complex result
     *
     * C function: `rm_materialsoptical_interpolate_nk`
     */
    fun interpolateNk(lambda: Double, table: DoubleArray): Complex = J.interpolateNk(lambda, table)

    /**
     * Interpolate wavelength, n, k triples.
     * @param lambda lambda (flat rows for arrays)
     * @param table table (flat rows for arrays)
     * @return Complex32 result
     *
     * C function: `rm_materialsoptical_interpolate_nk_f32`
     */
    fun interpolateNk(lambda: Float, table: FloatArray): Complex32 = J.interpolateNk(lambda, table)

    /**
     * Kramers-Kronig real permittivity from energy, eps2 pairs.
     * @param energy energy (flat rows for arrays)
     * @param epsInf epsInf (flat rows for arrays)
     * @param table table (flat rows for arrays)
     * @return double result
     *
     * C function: `rm_materialsoptical_kk_eps1`
     */
    fun kkEps1(energy: Double, epsInf: Double, table: DoubleArray): Double = J.kkEps1(energy, epsInf, table)

    /**
     * Kramers-Kronig real permittivity from energy, eps2 pairs.
     * @param energy energy (flat rows for arrays)
     * @param epsInf epsInf (flat rows for arrays)
     * @param table table (flat rows for arrays)
     * @return float result
     *
     * C function: `rm_materialsoptical_kk_eps1_f32`
     */
    fun kkEps1(energy: Float, epsInf: Float, table: FloatArray): Float = J.kkEps1(energy, epsInf, table)

    /**
     * Extracts the kind from an encoded C code.
     * @param code C code
     * @return error kind
     *
     * C function: `rm_materialsoptical_error_kind`
     */
    fun errorKind(code: Int): OpticalException.Kind = J.errorKind(code)

    /**
     * Returns the C name for a kind.
     * @param code encoded C code
     * @return kind name
     *
     * C function: `rm_materialsoptical_error_kind_name`
     */
    fun errorKindName(code: Int): String = J.errorKindName(code)

    /**
     * Returns the C library version.
     * @return semantic version
     *
     * C function: `rm_materialsoptical_version`
     */
    fun version(): String = J.version()

    /**
     * Propagates uncertainty through absorptionCoefficient with independent measured inputs.
     * @param k the measured input
     * @param lambda the measured input
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_absorption_coefficient_u`
     */
    fun absorptionCoefficient(k: Measured, lambda: Measured): UncertainResult = J.absorptionCoefficient(k, lambda).toKotlin()

    /**
     * Propagates uncertainty through extinctionCoefficient with independent measured inputs.
     * @param alpha the measured input
     * @param lambda the measured input
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_extinction_coefficient_u`
     */
    fun extinctionCoefficient(alpha: Measured, lambda: Measured): UncertainResult = J.extinctionCoefficient(alpha, lambda).toKotlin()

    /**
     * Propagates uncertainty through photonEnergyEv with independent measured inputs.
     * @param lambdaUm the measured input
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_photon_energy_ev_u`
     */
    fun photonEnergyEv(lambdaUm: Measured): UncertainResult = J.photonEnergyEv(lambdaUm).toKotlin()

    /**
     * Propagates uncertainty through wavelengthUm with independent measured inputs.
     * @param energyEv the measured input
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_wavelength_um_u`
     */
    fun wavelengthUm(energyEv: Measured): UncertainResult = J.wavelengthUm(energyEv).toKotlin()

    /**
     * Propagates uncertainty through wavenumberPerCm with independent measured inputs.
     * @param lambdaUm the measured input
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_wavenumber_per_cm_u`
     */
    fun wavenumberPerCm(lambdaUm: Measured): UncertainResult = J.wavenumberPerCm(lambdaUm).toKotlin()

    /**
     * Propagates uncertainty through wavelengthFromWavenumberUm with independent measured inputs.
     * @param wavenumberPerCm the measured input
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_wavelength_from_wavenumber_um_u`
     */
    fun wavelengthFromWavenumberUm(wavenumberPerCm: Measured): UncertainResult = J.wavelengthFromWavenumberUm(wavenumberPerCm).toKotlin()

    /**
     * Propagates uncertainty through frequencyThz with independent measured inputs.
     * @param lambdaUm the measured input
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_frequency_thz_u`
     */
    fun frequencyThz(lambdaUm: Measured): UncertainResult = J.frequencyThz(lambdaUm).toKotlin()

    /**
     * Propagates uncertainty through wavelengthFromFrequencyUm with independent measured inputs.
     * @param frequencyThz the measured input
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_wavelength_from_frequency_um_u`
     */
    fun wavelengthFromFrequencyUm(frequencyThz: Measured): UncertainResult = J.wavelengthFromFrequencyUm(frequencyThz).toKotlin()

    /**
     * Propagates uncertainty through permittivityFromNk with independent measured inputs.
     * @param n the measured input
     * @param k the measured input
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_permittivity_from_nk_u`
     */
    fun permittivityFromNk(n: Measured, k: Measured): UncertainResult = J.permittivityFromNk(n, k).toKotlin()

    /**
     * Propagates uncertainty through nkFromPermittivity with independent measured inputs.
     * @param epsRe the measured real part of the permittivity
     * @param epsIm the measured imaginary part of the permittivity
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_nk_from_permittivity_u`
     */
    fun nkFromPermittivity(epsRe: Measured, epsIm: Measured): UncertainResult = J.nkFromPermittivity(epsRe, epsIm).toKotlin()

    /**
     * Propagates uncertainty through drude with independent measured inputs.
     * @param omega the measured input
     * @param epsInf the measured input
     * @param omegaP the measured input
     * @param gamma the measured input
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_drude_u`
     */
    fun drude(omega: Measured, epsInf: Measured, omegaP: Measured, gamma: Measured): UncertainResult = J.drude(omega, epsInf, omegaP, gamma).toKotlin()

    /**
     * Propagates uncertainty through taucLorentz with independent measured inputs.
     * @param energy the measured input
     * @param epsInf the measured input
     * @param a the measured input
     * @param e0 the measured input
     * @param c the measured input
     * @param eg the measured input
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_tauc_lorentz_u`
     */
    fun taucLorentz(energy: Measured, epsInf: Measured, a: Measured, e0: Measured, c: Measured, eg: Measured): UncertainResult = J.taucLorentz(energy, epsInf, a, e0, c, eg).toKotlin()

    /**
     * Propagates uncertainty through conrady with independent measured inputs.
     * @param lambda the measured input
     * @param a the measured input
     * @param b the measured input
     * @param c the measured input
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_conrady_u`
     */
    fun conrady(lambda: Measured, a: Measured, b: Measured, c: Measured): UncertainResult = J.conrady(lambda, a, b, c).toKotlin()

    /**
     * Propagates uncertainty through conradyDerivatives with independent measured inputs.
     * @param lambda the measured input
     * @param a the measured input
     * @param b the measured input
     * @param c the measured input
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_conrady_derivatives_u`
     */
    fun conradyDerivatives(lambda: Measured, a: Measured, b: Measured, c: Measured): UncertainResult = J.conradyDerivatives(lambda, a, b, c).toKotlin()

    /**
     * Propagates uncertainty through groupIndex with independent measured inputs.
     * @param lambda the measured input
     * @param n the measured input
     * @param dnDlambda the measured input
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_group_index_u`
     */
    fun groupIndex(lambda: Measured, n: Measured, dnDlambda: Measured): UncertainResult = J.groupIndex(lambda, n, dnDlambda).toKotlin()

    /**
     * Propagates uncertainty through groupVelocityDispersion with independent measured inputs.
     * @param lambda the measured input
     * @param d2nDlambda2 the measured input
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_group_velocity_dispersion_u`
     */
    fun groupVelocityDispersion(lambda: Measured, d2nDlambda2: Measured): UncertainResult = J.groupVelocityDispersion(lambda, d2nDlambda2).toKotlin()

    /**
     * Propagates uncertainty through dispersionParameter with independent measured inputs.
     * @param lambda the measured input
     * @param d2nDlambda2 the measured input
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_dispersion_parameter_u`
     */
    fun dispersionParameter(lambda: Measured, d2nDlambda2: Measured): UncertainResult = J.dispersionParameter(lambda, d2nDlambda2).toKotlin()

    /**
     * Propagates uncertainty through abbeNumber with independent measured inputs.
     * @param nD the measured input
     * @param nF the measured input
     * @param nC the measured input
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_abbe_number_u`
     */
    fun abbeNumber(nD: Measured, nF: Measured, nC: Measured): UncertainResult = J.abbeNumber(nD, nF, nC).toKotlin()

    /**
     * Propagates uncertainty through refractiveIndex with a measured wavelength.
     * @param material the material record
     * @param lambdaUm the measured wavelength in um
     * @return the output, gradient and warnings
     *
     * C function: `rm_materials_optical_refractive_index_u`
     */
    fun refractiveIndex(material: Material, lambdaUm: Measured): UncertainResult = J.refractiveIndex(material, lambdaUm).toKotlin()
}
