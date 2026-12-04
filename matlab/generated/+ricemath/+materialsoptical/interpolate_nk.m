function [out, err] = interpolate_nk(lambda, table)
% INTERPOLATE_NK Interpolate wavelength, n, k triples.
%
%   out = ricemath.materialsoptical.interpolate_nk(lambda, table)
%   [out, err] = ricemath.materialsoptical.interpolate_nk(lambda, table)
%
% Inputs:
%   lambda - real array, scalar or the common size; unit: see the summary above
%   table - real vector of rows of 3; an empty vector is allowed; unit: see the summary above
%
% Outputs:
%   out - complex array, in the input shape; a single input gives
%   a single result and calls the _f32 export.
%   err - [] on success; on a C status, out is [] and err holds status,
%   kind_name, message and the set fields of the detail.
%
% Errors:
%   One output throws ricemath:materialsoptical:<kind name>.
%   The message uses the Rust display words. Two outputs do not throw.
%
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [out, err] = ricemath_materialsoptical_call('interpolate_nk', lambda, table);
else
    out = ricemath_materialsoptical_call('interpolate_nk', lambda, table);
end
end
