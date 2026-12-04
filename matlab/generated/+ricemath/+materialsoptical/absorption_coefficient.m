function out = absorption_coefficient(k, lambda)
% ABSORPTION_COEFFICIENT Absorption coefficient in inverse wavelength units.
%
%   out = ricemath.materialsoptical.absorption_coefficient(k, lambda)
%
% Inputs:
%   k - real array, scalar or the common size; unit: see the summary above
%   lambda - real array, scalar or the common size; unit: see the summary above
%
% Outputs:
%   out - real array, in the input shape; a single input gives
%   a single result and calls the _f32 export.
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('absorption_coefficient', k, lambda);
end
