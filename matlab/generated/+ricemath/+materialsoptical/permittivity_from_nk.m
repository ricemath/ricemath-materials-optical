function out = permittivity_from_nk(n, k)
% PERMITTIVITY_FROM_NK Permittivity from n and k.
%
%   out = ricemath.materialsoptical.permittivity_from_nk(n, k)
%
% Inputs:
%   n - real array, scalar or the common size; unit: see the summary above
%   k - real array, scalar or the common size; unit: see the summary above
%
% Outputs:
%   out - complex array, in the input shape; a single input gives
%   a single result and calls the _f32 export.
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('permittivity_from_nk', n, k);
end
