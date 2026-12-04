function out = group_index(lambda, n, dn_dlambda)
% GROUP_INDEX Group index.
%
%   out = ricemath.materialsoptical.group_index(lambda, n, dn_dlambda)
%
% Inputs:
%   lambda - real array, scalar or the common size; unit: see the summary above
%   n - real array, scalar or the common size; unit: see the summary above
%   dn_dlambda - real array, scalar or the common size; unit: see the summary above
%
% Outputs:
%   out - real array, in the input shape; a single input gives
%   a single result and calls the _f32 export.
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('group_index', lambda, n, dn_dlambda);
end
