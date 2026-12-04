function out = formula4_derivatives(lambda, c)
% FORMULA4_DERIVATIVES Formula 4 with 17 coefficients.
%
%   out = ricemath.materialsoptical.formula4_derivatives(lambda, c)
%
% Inputs:
%   lambda - real array, scalar or the common size; unit: see the summary above
%   c - real vector of 17 coefficients; unit: see the summary above
%
% Outputs:
%   out - real array of the input shape with a last dimension of 3: n, dn, d2n
%   A single input gives a single result and calls the _f32 export.
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('formula4_derivatives', lambda, c);
end
