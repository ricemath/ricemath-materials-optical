package com.ricemath.materialsoptical;

import java.lang.foreign.Arena;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.ArrayList;
import java.util.List;

/**
 * Lower-level uncertainty propagation. Each method passes arrays to the matching C function ending
 * _propagate. The inputs are in the argument order of the plain function. The correlation matrix is
 * row-major, N by N; when it is omitted the inputs are independent (identity correlation).
 */
public final class MaterialsOpticalUncertain {
    private static final MemoryLayout[] POINTERS = {
        ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS,
        ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS
    };

    private MaterialsOpticalUncertain() {}

    /**
     * Propagates uncertainty through absorption_coefficient (2 inputs, 1 outputs).
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult absorptionCoefficientPropagate(double[] value, double[] stdDev, double[] corr) {
        return run("absorption_coefficient", new String[] {"k", "lambda"}, 1, null, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through absorption_coefficient with independent inputs.
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult absorptionCoefficientPropagate(double[] value, double[] stdDev) {
        return absorptionCoefficientPropagate(value, stdDev, null);
    }

    /**
     * Propagates uncertainty through extinction_coefficient (2 inputs, 1 outputs).
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult extinctionCoefficientPropagate(double[] value, double[] stdDev, double[] corr) {
        return run("extinction_coefficient", new String[] {"alpha", "lambda"}, 1, null, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through extinction_coefficient with independent inputs.
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult extinctionCoefficientPropagate(double[] value, double[] stdDev) {
        return extinctionCoefficientPropagate(value, stdDev, null);
    }

    /**
     * Propagates uncertainty through photon_energy_ev (1 inputs, 1 outputs).
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult photonEnergyEvPropagate(double[] value, double[] stdDev, double[] corr) {
        return run("photon_energy_ev", new String[] {"lambda_um"}, 1, null, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through photon_energy_ev with independent inputs.
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult photonEnergyEvPropagate(double[] value, double[] stdDev) {
        return photonEnergyEvPropagate(value, stdDev, null);
    }

    /**
     * Propagates uncertainty through wavelength_um (1 inputs, 1 outputs).
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult wavelengthUmPropagate(double[] value, double[] stdDev, double[] corr) {
        return run("wavelength_um", new String[] {"energy_ev"}, 1, null, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through wavelength_um with independent inputs.
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult wavelengthUmPropagate(double[] value, double[] stdDev) {
        return wavelengthUmPropagate(value, stdDev, null);
    }

    /**
     * Propagates uncertainty through wavenumber_per_cm (1 inputs, 1 outputs).
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult wavenumberPerCmPropagate(double[] value, double[] stdDev, double[] corr) {
        return run("wavenumber_per_cm", new String[] {"lambda_um"}, 1, null, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through wavenumber_per_cm with independent inputs.
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult wavenumberPerCmPropagate(double[] value, double[] stdDev) {
        return wavenumberPerCmPropagate(value, stdDev, null);
    }

    /**
     * Propagates uncertainty through wavelength_from_wavenumber_um (1 inputs, 1 outputs).
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult wavelengthFromWavenumberUmPropagate(double[] value, double[] stdDev, double[] corr) {
        return run("wavelength_from_wavenumber_um", new String[] {"wavenumber_per_cm"}, 1, null, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through wavelength_from_wavenumber_um with independent inputs.
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult wavelengthFromWavenumberUmPropagate(double[] value, double[] stdDev) {
        return wavelengthFromWavenumberUmPropagate(value, stdDev, null);
    }

    /**
     * Propagates uncertainty through frequency_thz (1 inputs, 1 outputs).
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult frequencyThzPropagate(double[] value, double[] stdDev, double[] corr) {
        return run("frequency_thz", new String[] {"lambda_um"}, 1, null, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through frequency_thz with independent inputs.
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult frequencyThzPropagate(double[] value, double[] stdDev) {
        return frequencyThzPropagate(value, stdDev, null);
    }

    /**
     * Propagates uncertainty through wavelength_from_frequency_um (1 inputs, 1 outputs).
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult wavelengthFromFrequencyUmPropagate(double[] value, double[] stdDev, double[] corr) {
        return run("wavelength_from_frequency_um", new String[] {"frequency_thz"}, 1, null, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through wavelength_from_frequency_um with independent inputs.
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult wavelengthFromFrequencyUmPropagate(double[] value, double[] stdDev) {
        return wavelengthFromFrequencyUmPropagate(value, stdDev, null);
    }

    /**
     * Propagates uncertainty through permittivity_from_nk (2 inputs, 2 outputs).
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult permittivityFromNkPropagate(double[] value, double[] stdDev, double[] corr) {
        return run("permittivity_from_nk", new String[] {"n", "k"}, 2, null, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through permittivity_from_nk with independent inputs.
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult permittivityFromNkPropagate(double[] value, double[] stdDev) {
        return permittivityFromNkPropagate(value, stdDev, null);
    }

    /**
     * Propagates uncertainty through nk_from_permittivity (2 inputs, 2 outputs).
     *
     * @param value the nominal inputs, eps.re and eps.im
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult nkFromPermittivityPropagate(double[] value, double[] stdDev, double[] corr) {
        return run("nk_from_permittivity", new String[] {"eps_re", "eps_im"}, 2, null, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through nk_from_permittivity with independent inputs.
     *
     * @param value the nominal inputs, eps.re and eps.im
     * @param stdDev the standard deviations of the inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult nkFromPermittivityPropagate(double[] value, double[] stdDev) {
        return nkFromPermittivityPropagate(value, stdDev, null);
    }

    /**
     * Propagates uncertainty through drude (4 inputs, 2 outputs).
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult drudePropagate(double[] value, double[] stdDev, double[] corr) {
        return run("drude", new String[] {"omega", "eps_inf", "omega_p", "gamma"}, 2, null, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through drude with independent inputs.
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult drudePropagate(double[] value, double[] stdDev) {
        return drudePropagate(value, stdDev, null);
    }

    /**
     * Propagates uncertainty through tauc_lorentz (6 inputs, 2 outputs).
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult taucLorentzPropagate(double[] value, double[] stdDev, double[] corr) {
        return run("tauc_lorentz", new String[] {"energy", "eps_inf", "a", "e0", "c", "eg"}, 2, null, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through tauc_lorentz with independent inputs.
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult taucLorentzPropagate(double[] value, double[] stdDev) {
        return taucLorentzPropagate(value, stdDev, null);
    }

    /**
     * Propagates uncertainty through conrady (4 inputs, 1 outputs).
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult conradyPropagate(double[] value, double[] stdDev, double[] corr) {
        return run("conrady", new String[] {"lambda", "a", "b", "c"}, 1, null, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through conrady with independent inputs.
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult conradyPropagate(double[] value, double[] stdDev) {
        return conradyPropagate(value, stdDev, null);
    }

    /**
     * Propagates uncertainty through conrady_derivatives (4 inputs, 3 outputs).
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult conradyDerivativesPropagate(double[] value, double[] stdDev, double[] corr) {
        return run("conrady_derivatives", new String[] {"lambda", "a", "b", "c"}, 3, null, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through conrady_derivatives with independent inputs.
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult conradyDerivativesPropagate(double[] value, double[] stdDev) {
        return conradyDerivativesPropagate(value, stdDev, null);
    }

    /**
     * Propagates uncertainty through group_index (3 inputs, 1 outputs).
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult groupIndexPropagate(double[] value, double[] stdDev, double[] corr) {
        return run("group_index", new String[] {"lambda", "n", "dn_dlambda"}, 1, null, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through group_index with independent inputs.
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult groupIndexPropagate(double[] value, double[] stdDev) {
        return groupIndexPropagate(value, stdDev, null);
    }

    /**
     * Propagates uncertainty through group_velocity_dispersion (2 inputs, 1 outputs).
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult groupVelocityDispersionPropagate(double[] value, double[] stdDev, double[] corr) {
        return run("group_velocity_dispersion", new String[] {"lambda", "d2n_dlambda2"}, 1, null, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through group_velocity_dispersion with independent inputs.
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult groupVelocityDispersionPropagate(double[] value, double[] stdDev) {
        return groupVelocityDispersionPropagate(value, stdDev, null);
    }

    /**
     * Propagates uncertainty through dispersion_parameter (2 inputs, 1 outputs).
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult dispersionParameterPropagate(double[] value, double[] stdDev, double[] corr) {
        return run("dispersion_parameter", new String[] {"lambda", "d2n_dlambda2"}, 1, null, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through dispersion_parameter with independent inputs.
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult dispersionParameterPropagate(double[] value, double[] stdDev) {
        return dispersionParameterPropagate(value, stdDev, null);
    }

    /**
     * Propagates uncertainty through abbe_number (3 inputs, 1 outputs).
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult abbeNumberPropagate(double[] value, double[] stdDev, double[] corr) {
        return run("abbe_number", new String[] {"n_d", "n_f", "n_c"}, 1, null, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through abbe_number with independent inputs.
     *
     * @param value the nominal inputs
     * @param stdDev the standard deviations of the inputs
     * @return the outputs, gradients and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult abbeNumberPropagate(double[] value, double[] stdDev) {
        return abbeNumberPropagate(value, stdDev, null);
    }

    /**
     * Propagates uncertainty through refractive_index for a material; the input is the wavelength in um.
     *
     * @param material the material record
     * @param value the nominal inputs (one wavelength)
     * @param stdDev the standard deviations of the inputs
     * @param corr the row-major correlation matrix, or null for independent inputs
     * @return the output, gradient and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult refractiveIndexPropagate(MaterialsOptical.Material material,
            double[] value, double[] stdDev, double[] corr) {
        return run("refractive_index", new String[] {"lambda_um"}, 1, material, value, stdDev, corr);
    }

    /**
     * Propagates uncertainty through refractive_index with independent inputs.
     *
     * @param material the material record
     * @param value the nominal inputs (one wavelength)
     * @param stdDev the standard deviations of the inputs
     * @return the output, gradient and warnings
     * @throws UncertaintyException when the library rejects the inputs
     */
    public static PropagationResult refractiveIndexPropagate(MaterialsOptical.Material material,
            double[] value, double[] stdDev) {
        return refractiveIndexPropagate(material, value, stdDev, null);
    }

    private static PropagationResult run(String function, String[] names, int k,
            MaterialsOptical.Material material, double[] value, double[] stdDev, double[] corr) {
        int n = names.length;
        if (value.length != n || stdDev.length != n) {
            throw new UncertaintyException(UncertaintyException.Kind.INVALID_INPUT, "value",
                    "expected " + n + " inputs and standard deviations, found " + value.length + " and "
                    + stdDev.length, null);
        }
        if (corr != null && corr.length != n * n) {
            throw new UncertaintyException(UncertaintyException.Kind.INVALID_INPUT, "corr",
                    "expected " + n * n + " correlation entries, found " + corr.length, null);
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment outValue = arena.allocate(k * 8L, 8);
            MemorySegment outStd = arena.allocate(k * 8L, 8);
            MemorySegment outNote = arena.allocate(k * 4L, 4);
            MemorySegment outGrad = arena.allocate(k * n * 8L, 8);
            MemorySegment detail = arena.allocate(208, 8);
            List<Object> args = new ArrayList<>();
            List<MemoryLayout> layouts = new ArrayList<>();
            if (material != null) {
                args.add(Native.material(arena, material));
                layouts.add(ValueLayout.ADDRESS);
            }
            args.add(Native.array(arena, value, n, true));
            args.add(Native.array(arena, stdDev, n, true));
            args.add(corr == null ? MemorySegment.NULL : Native.array(arena, corr, n * n, true));
            args.add(outValue);
            args.add(outStd);
            args.add(outNote);
            args.add(outGrad);
            args.add(detail);
            int offset = material == null ? 0 : 1;
            for (int i = offset; i < POINTERS.length + offset; i++) layouts.add(ValueLayout.ADDRESS);
            int code = (int) Native.callSymbol("rm_materials_optical_" + function + "_propagate",
                    ValueLayout.JAVA_INT, layouts.toArray(new MemoryLayout[0]), args.toArray());
            try {
                OpticalException.check(code, detail);
            } catch (OpticalException error) {
                throw convert(error);
            }
            List<UncertainOutput> outputs = new ArrayList<>();
            for (int i = 0; i < k; i++) {
                outputs.add(output(names, n, i, outValue, outStd, outNote, outGrad));
            }
            return new PropagationResult(function, outputs);
        }
    }

    private static UncertainOutput output(String[] names, int n, int i, MemorySegment outValue,
            MemorySegment outStd, MemorySegment outNote, MemorySegment outGrad) {
        int note = outNote.getAtIndex(ValueLayout.JAVA_INT, i);
        int kind = note & 255;
        int position = (note >> 8) - 1;
        String input = position >= 0 && position < names.length ? names[position] : "";
        double[] gradient = new double[n];
        for (int j = 0; j < n; j++) gradient[j] = outGrad.getAtIndex(ValueLayout.JAVA_DOUBLE, (long) i * n + j);
        Warning warning = kind == 1 ? new Warning("near_limit", input) : null;
        return new UncertainOutput(outValue.getAtIndex(ValueLayout.JAVA_DOUBLE, i),
                outStd.getAtIndex(ValueLayout.JAVA_DOUBLE, i), gradient, warning, kind == 2 ? input : null);
    }

    private static UncertaintyException convert(OpticalException error) {
        UncertaintyException.Kind kind = switch (error.kind) {
            case INVALID_INPUT -> "std_dev".equals(error.field)
                    ? UncertaintyException.Kind.STD_DEV : UncertaintyException.Kind.INVALID_INPUT;
            case NO_VALUE -> UncertaintyException.Kind.NO_VALUE;
            default -> UncertaintyException.Kind.LIBRARY;
        };
        return new UncertaintyException(kind, error.field, error.reason, error);
    }
}
