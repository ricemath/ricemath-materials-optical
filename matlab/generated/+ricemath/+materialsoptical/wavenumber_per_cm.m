function out = wavenumber_per_cm(lambda_um)
% WAVENUMBER_PER_CM Wavenumber per cm from wavelength in um.
%
%   out = ricemath.materialsoptical.wavenumber_per_cm(lambda_um)
%
% Inputs:
%   lambda_um - real array, scalar or the common size; unit: um
%
% Outputs:
%   out - real array, in the input shape; a single input gives
%   a single result and calls the _f32 export.
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('wavenumber_per_cm', lambda_um);
end
