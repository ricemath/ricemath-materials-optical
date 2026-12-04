function out = wavelength_um(energy_ev)
% WAVELENGTH_UM Wavelength in um from photon energy in eV.
%
%   out = ricemath.materialsoptical.wavelength_um(energy_ev)
%
% Inputs:
%   energy_ev - real array, scalar or the common size; unit: eV
%
% Outputs:
%   out - real array, in the input shape; a single input gives
%   a single result and calls the _f32 export.
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('wavelength_um', energy_ev);
end
