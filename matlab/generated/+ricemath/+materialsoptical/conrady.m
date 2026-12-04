function out = conrady(lambda, a, b, c)
% CONRADY Conrady index.
%
%   out = ricemath.materialsoptical.conrady(lambda, a, b, c)
%
% Inputs:
%   lambda - real array, scalar or the common size; unit: see the summary above
%   a - real array, scalar or the common size; unit: see the summary above
%   b - real array, scalar or the common size; unit: see the summary above
%   c - real array, scalar or the common size; unit: see the summary above
%
% Outputs:
%   out - real array, in the input shape; a single input gives
%   a single result and calls the _f32 export.
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('conrady', lambda, a, b, c);
end
