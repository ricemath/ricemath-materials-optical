function out = wavelength_from_frequency_um(frequency_thz)
% WAVELENGTH_FROM_FREQUENCY_UM Wavelength in um from frequency in THz.
%
%   out = ricemath.materialsoptical.wavelength_from_frequency_um(frequency_thz)
%
% Inputs:
%   frequency_thz - real array, scalar or the common size; unit: THz
%
% Outputs:
%   out - real array, in the input shape; a single input gives
%   a single result and calls the _f32 export.
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('wavelength_from_frequency_um', frequency_thz);
end
