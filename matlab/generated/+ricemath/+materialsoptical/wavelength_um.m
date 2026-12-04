function [out, err] = wavelength_um(energy_ev)
% WAVELENGTH_UM Wavelength in um from photon energy in eV.
%
%   out = ricemath.materialsoptical.wavelength_um(energy_ev)
%   [out, err] = ricemath.materialsoptical.wavelength_um(energy_ev)
%
% Inputs:
%   energy_ev - real array, scalar or the common size; unit: eV
%
% Outputs:
%   out - real array, in the input shape; a single input gives
%   a single result and calls the _f32 export.
%   err - [] on success; on a C status, out is [] and err holds status,
%   kind_name, message and the set fields of the detail.
%
% Errors:
%   One output throws ricemath:materialsoptical:<kind name>.
%   The message uses the Rust display words. Two outputs do not throw.
%
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [out, err] = ricemath_materialsoptical_call('wavelength_um', energy_ev);
else
    out = ricemath_materialsoptical_call('wavelength_um', energy_ev);
end
end
