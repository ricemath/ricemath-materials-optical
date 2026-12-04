function out = exotic_derivatives(lambda, c)
% EXOTIC_DERIVATIVES Exotic form and wavelength derivatives `[n, dn, d2n]`.
%
%   out = ricemath.materialsoptical.exotic_derivatives(lambda, c)
%
% Inputs:
%   lambda - real array, scalar or the common size; unit: see the summary above
%   c - real vector of 6 coefficients; unit: see the summary above
%
% Outputs:
%   out - real array of the input shape with a last dimension of 3: n, dn, d2n
%   A single input gives a single result and calls the _f32 export.
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('exotic_derivatives', lambda, c);
end
