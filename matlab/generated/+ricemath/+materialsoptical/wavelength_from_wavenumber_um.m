function out = wavelength_from_wavenumber_um(wavenumber_per_cm)
% WAVELENGTH_FROM_WAVENUMBER_UM Wavelength in um from wavenumber per cm.
%
%   out = ricemath.materialsoptical.wavelength_from_wavenumber_um(wavenumber_per_cm)
%
% Inputs:
%   wavenumber_per_cm - real array, scalar or the common size; unit: 1/cm
%
% Outputs:
%   out - real array, in the input shape; a single input gives
%   a single result and calls the _f32 export.
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('wavelength_from_wavenumber_um', wavenumber_per_cm);
end
