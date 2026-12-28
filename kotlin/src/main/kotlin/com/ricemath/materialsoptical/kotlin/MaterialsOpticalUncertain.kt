// DO NOT EDIT. Written by tools/gen_kotlin.py from the Java sources.
package com.ricemath.materialsoptical.kotlin

import com.ricemath.materialsoptical.MaterialsOpticalUncertain as JavaUncertain
import com.ricemath.materialsoptical.OpticalException

/** Uncertainty propagation with arrays. Each function calls the Java class `MaterialsOpticalUncertain`. */
object MaterialsOpticalUncertain {
    /**
     * Propagates uncertainty through absorption_coefficient (2 inputs, 1 outputs).
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_absorption_coefficient_propagate`
     */
    fun absorptionCoefficientPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): UncertainResult =
        if (corr == null) JavaUncertain.absorptionCoefficientPropagate(value, stdDev).toKotlin()
        else JavaUncertain.absorptionCoefficientPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through extinction_coefficient (2 inputs, 1 outputs).
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_extinction_coefficient_propagate`
     */
    fun extinctionCoefficientPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): UncertainResult =
        if (corr == null) JavaUncertain.extinctionCoefficientPropagate(value, stdDev).toKotlin()
        else JavaUncertain.extinctionCoefficientPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through photon_energy_ev (1 inputs, 1 outputs).
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_photon_energy_ev_propagate`
     */
    fun photonEnergyEvPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): UncertainResult =
        if (corr == null) JavaUncertain.photonEnergyEvPropagate(value, stdDev).toKotlin()
        else JavaUncertain.photonEnergyEvPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through wavelength_um (1 inputs, 1 outputs).
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_wavelength_um_propagate`
     */
    fun wavelengthUmPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): UncertainResult =
        if (corr == null) JavaUncertain.wavelengthUmPropagate(value, stdDev).toKotlin()
        else JavaUncertain.wavelengthUmPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through wavenumber_per_cm (1 inputs, 1 outputs).
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_wavenumber_per_cm_propagate`
     */
    fun wavenumberPerCmPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): UncertainResult =
        if (corr == null) JavaUncertain.wavenumberPerCmPropagate(value, stdDev).toKotlin()
        else JavaUncertain.wavenumberPerCmPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through wavelength_from_wavenumber_um (1 inputs, 1 outputs).
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_wavelength_from_wavenumber_um_propagate`
     */
    fun wavelengthFromWavenumberUmPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): UncertainResult =
        if (corr == null) JavaUncertain.wavelengthFromWavenumberUmPropagate(value, stdDev).toKotlin()
        else JavaUncertain.wavelengthFromWavenumberUmPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through frequency_thz (1 inputs, 1 outputs).
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_frequency_thz_propagate`
     */
    fun frequencyThzPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): UncertainResult =
        if (corr == null) JavaUncertain.frequencyThzPropagate(value, stdDev).toKotlin()
        else JavaUncertain.frequencyThzPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through wavelength_from_frequency_um (1 inputs, 1 outputs).
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_wavelength_from_frequency_um_propagate`
     */
    fun wavelengthFromFrequencyUmPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): UncertainResult =
        if (corr == null) JavaUncertain.wavelengthFromFrequencyUmPropagate(value, stdDev).toKotlin()
        else JavaUncertain.wavelengthFromFrequencyUmPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through permittivity_from_nk (2 inputs, 2 outputs).
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_permittivity_from_nk_propagate`
     */
    fun permittivityFromNkPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): UncertainResult =
        if (corr == null) JavaUncertain.permittivityFromNkPropagate(value, stdDev).toKotlin()
        else JavaUncertain.permittivityFromNkPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through nk_from_permittivity (2 inputs, 2 outputs).
     * @param value the nominal inputs, eps.re and eps.im
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_nk_from_permittivity_propagate`
     */
    fun nkFromPermittivityPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): UncertainResult =
        if (corr == null) JavaUncertain.nkFromPermittivityPropagate(value, stdDev).toKotlin()
        else JavaUncertain.nkFromPermittivityPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through drude (4 inputs, 2 outputs).
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_drude_propagate`
     */
    fun drudePropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): UncertainResult =
        if (corr == null) JavaUncertain.drudePropagate(value, stdDev).toKotlin()
        else JavaUncertain.drudePropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through tauc_lorentz (6 inputs, 2 outputs).
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_tauc_lorentz_propagate`
     */
    fun taucLorentzPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): UncertainResult =
        if (corr == null) JavaUncertain.taucLorentzPropagate(value, stdDev).toKotlin()
        else JavaUncertain.taucLorentzPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through conrady (4 inputs, 1 outputs).
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_conrady_propagate`
     */
    fun conradyPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): UncertainResult =
        if (corr == null) JavaUncertain.conradyPropagate(value, stdDev).toKotlin()
        else JavaUncertain.conradyPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through conrady_derivatives (4 inputs, 3 outputs).
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_conrady_derivatives_propagate`
     */
    fun conradyDerivativesPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): UncertainResult =
        if (corr == null) JavaUncertain.conradyDerivativesPropagate(value, stdDev).toKotlin()
        else JavaUncertain.conradyDerivativesPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through group_index (3 inputs, 1 outputs).
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_group_index_propagate`
     */
    fun groupIndexPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): UncertainResult =
        if (corr == null) JavaUncertain.groupIndexPropagate(value, stdDev).toKotlin()
        else JavaUncertain.groupIndexPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through group_velocity_dispersion (2 inputs, 1 outputs).
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_group_velocity_dispersion_propagate`
     */
    fun groupVelocityDispersionPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): UncertainResult =
        if (corr == null) JavaUncertain.groupVelocityDispersionPropagate(value, stdDev).toKotlin()
        else JavaUncertain.groupVelocityDispersionPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through dispersion_parameter (2 inputs, 1 outputs).
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_dispersion_parameter_propagate`
     */
    fun dispersionParameterPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): UncertainResult =
        if (corr == null) JavaUncertain.dispersionParameterPropagate(value, stdDev).toKotlin()
        else JavaUncertain.dispersionParameterPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through abbe_number (3 inputs, 1 outputs).
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     *
     * C function: `rm_materials_optical_abbe_number_propagate`
     */
    fun abbeNumberPropagate(value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): UncertainResult =
        if (corr == null) JavaUncertain.abbeNumberPropagate(value, stdDev).toKotlin()
        else JavaUncertain.abbeNumberPropagate(value, stdDev, corr).toKotlin()

    /**
     * Propagates uncertainty through refractive_index for a material; the input is the wavelength in um.
     * @param material the material record
     * @param value the nominal inputs (one wavelength)
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the output, gradient and warnings
     *
     * C function: `rm_materials_optical_refractive_index_propagate`
     */
    fun refractiveIndexPropagate(material: Material, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): UncertainResult =
        if (corr == null) JavaUncertain.refractiveIndexPropagate(material, value, stdDev).toKotlin()
        else JavaUncertain.refractiveIndexPropagate(material, value, stdDev, corr).toKotlin()
}
