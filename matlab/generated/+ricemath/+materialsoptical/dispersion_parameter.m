function out = dispersion_parameter(lambda, d2n_dlambda2)
% DISPERSION_PARAMETER Dispersion parameter.
%
%   out = ricemath.materialsoptical.dispersion_parameter(lambda, d2n_dlambda2)
%
% Inputs:
%   lambda - real array, scalar or the common size; unit: see the summary above
%   d2n_dlambda2 - real array, scalar or the common size; unit: see the summary above
%
% Outputs:
%   out - real array of the input shape
%   A single input gives a single result and calls the _f32 export.
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('dispersion_parameter', lambda, d2n_dlambda2);
end
