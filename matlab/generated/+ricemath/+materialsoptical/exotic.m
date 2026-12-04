function out = exotic(lambda, c)
% EXOTIC Exotic form with six coefficients.
%
%   out = ricemath.materialsoptical.exotic(lambda, c)
%
% Inputs:
%   lambda - real array, scalar or the common size; unit: see the summary above
%   c - real vector of 6 coefficients; unit: see the summary above
%
% Outputs:
%   out - real array, in the input shape; a single input gives
%   a single result and calls the _f32 export.
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('exotic', lambda, c);
end
