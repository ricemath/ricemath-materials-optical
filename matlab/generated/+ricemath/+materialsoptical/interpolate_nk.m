function out = interpolate_nk(lambda, table)
% INTERPOLATE_NK Interpolate wavelength, n, k triples.
%
%   out = ricemath.materialsoptical.interpolate_nk(lambda, table)
%
% Inputs:
%   lambda - real array, scalar or the common size; unit: see the summary above
%   table - real vector of rows of 3; an empty vector is allowed; unit: see the summary above
%
% Outputs:
%   out - complex array, in the input shape; a single input gives
%   a single result and calls the _f32 export.
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('interpolate_nk', lambda, table);
end
